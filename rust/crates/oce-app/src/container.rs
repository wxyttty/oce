//! 进程级 composition root：装配 PostgreSQL 元数据、Redis 队列、向量后端、
//! 嵌入器（凭据解析）、切块器、检索管线与监控。
//! API router 不编排业务流程，只消费本层暴露的 `RetrievalApplication`。

use oce_core::chunk::Chunker;
use oce_core::indexing::{EmbeddingGate, IndexingPipeline};
use oce_core::retrieval::RetrievalPipeline;
use oce_core::retrieval_settings::{IntentBackend, RetrievalSettings};
use oce_core::search::{
    IntentClassifier, LlmReranker, QueryRewriter, Reranker, SearchHit, SearchStore,
};
use oce_infra::credentials::CredentialConfiguredReranker;
use oce_infra::settings::Settings;
use std::sync::Arc;

/// 嵌入开关（EMBED_ENABLED 的运行时快照）。
struct EmbeddingGateImpl {
    enabled: std::sync::atomic::AtomicBool,
}

impl EmbeddingGate for EmbeddingGateImpl {
    fn enabled(&self) -> bool {
        self.enabled.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// API rerank 适配器：把 Cohere 风格 /v1/rerank 端点接到 Reranker 协议。
///
/// 文档文本沿用 Python `OpenAIReranker._document_text` 的 "File/Lines/正文" 格式；
/// 端点失败时上抛错误，由检索管线保序回退（不丢召回）。
struct ApiRerankAdapter {
    runtime: Arc<CredentialConfiguredReranker>,
    top_n: usize,
    max_doc_chars: usize,
    /// 单次 rerank 请求文档数硬上限（RERANK_MAX_DOCS）：窗口取 min(top_n, max_docs)，
    /// 超出部分留在未打分尾部——不拆多批，不超请求额度
    max_docs: usize,
    /// 规则层文件描述注入 rerank 文档（与 embedding_text 同源，RETRIEVAL_FILE_DESC_ENABLED）
    file_desc_enabled: bool,
}

#[async_trait::async_trait]
impl Reranker for ApiRerankAdapter {
    async fn rerank(
        &self,
        query: &str,
        hits: Vec<SearchHit>,
    ) -> oce_core::error::OceResult<oce_core::search::RerankOutcome> {
        if hits.is_empty() {
            return Ok(oce_core::search::RerankOutcome {
                ranked: vec![],
                unscored: hits,
            });
        }
        // 候选窗口与 LLM 重排对齐：rerank 是逐篇精排，窗口过浅会截断融合结果。
        // 上限同时受 max_docs 约束：单次 rerank 请求文档数不得超过它
        // （RERANK_MAX_DOCS，用户付费额度约束，不允许超）——超出部分留在
        // 未打分尾部，不拆多批请求。
        let window = hits.len().min(self.top_n.max(1)).min(self.max_docs.max(1));
        let candidates: Vec<SearchHit> = hits.into_iter().take(window).collect();
        let documents: Vec<String> = candidates
            .iter()
            .map(|hit| {
                let body: String = hit.content.chars().take(self.max_doc_chars).collect();
                // 描述注入与索引侧 embedding_text 同源：reranker 与嵌入器看到同一
                // 份桥接句，清单/配置文件才能在「配置文件在哪里」类查询上得分
                let desc = if self.file_desc_enabled {
                    oce_core::file_desc::file_description(&hit.path, "")
                } else {
                    String::new()
                };
                if desc.is_empty() {
                    format!(
                        "File: {}\nLines: {}-{}\n\n{}",
                        hit.path, hit.start_line, hit.end_line, body
                    )
                } else {
                    format!(
                        "File: {}\n{}\nLines: {}-{}\n\n{}",
                        hit.path, desc, hit.start_line, hit.end_line, body
                    )
                }
            })
            .collect();
        let results = self.runtime.rerank(query, &documents, None).await?;
        let mut ranked: Vec<SearchHit> = Vec::with_capacity(results.len());
        let mut leftover: Vec<SearchHit> = candidates;
        for (index, score) in results {
            if let Some(mut hit) = leftover.get(index).cloned() {
                hit.score = score;
                ranked.push(hit);
            }
        }
        // 未被端点返回的候选按原序补齐，保证 rerank 不减少结果数（select 层依赖完整候选）。
        // 打分/未打分分离（RerankOutcome）：悬崖截断只对端点校准分生效，
        // 未打分候选的融合分不参与判定
        let ranked_keys: std::collections::HashSet<_> = ranked
            .iter()
            .map(oce_core::search::search_hit_key)
            .collect();
        let mut unscored: Vec<SearchHit> = Vec::new();
        for hit in leftover.drain(..) {
            let key = oce_core::search::search_hit_key(&hit);
            if !ranked_keys.contains(&key) {
                unscored.push(hit);
            }
        }
        Ok(oce_core::search::RerankOutcome { ranked, unscored })
    }
}

/// LLM 语义重排器（llm_rerank kind）。
pub struct LlmRerankerImpl {
    client: Arc<oce_infra::credentials::CredentialConfiguredLlmClient>,
    model: String,
    max_candidates: usize,
    output_top_k: usize,
    snippet_chars: usize,
    /// 规则层文件描述注入候选描述行（与 embedding_text 同源）
    file_desc_enabled: bool,
    /// System One 判定后端（`LLM_RERANK_BACKEND_SYSTEMONE=true` 时启用）。
    ///
    /// 启用后 `rerank` 走 per-candidate 概率判定而不是 chat 编号列表——
    /// 前者每候选独立判定，后者让模型对整堆候选一次性排序（实测会
    /// 只回一两个编号，见 `systemone.rs` 模块注释）。
    systemone: Option<Arc<oce_infra::systemone::SystemOneClient>>,
}


/// LLM rerank / rewrite / intent 的 prompt —— 从 Python prompts.py 逐字移植（AST 提取），
/// 含 few-shot 示例与决策树；小参数模型对 prompt 结构高度敏感，禁止意译压缩。
/// 公开供对齐测试读取：Rust 与 Python（`prompts.py`）必须逐字一致。
pub const RERANK_SYSTEM_PROMPT: &str = r##"You are a code search reranker. Your only job is to order the candidate code snippets by how well they answer the query.

Ranking priorities (highest first):
1. Whether the snippet body actually implements or defines what the query asks about — this outweighs how closely the path matches.
2. If the query names a symbol (function, class, type, constant), prefer the snippet holding its definition over one that merely re-exports or calls it.
3. Rely on the path as the main signal only when the query is about a config file or a file location.
4. The query may be in any language (often Chinese) while the identifiers are English — match on meaning, not on literal characters.
5. When the query asks where a specific feature or module is implemented, the dedicated file that actually contains that logic outranks an aggregation entry point that only registers, re-exports, or forwards it (lib.rs / mod.rs / index.ts / an App or store barrel). An aggregation entry only wires the feature up; it is not the feature itself.

Reject these false signals — they look relevant but are not evidence:
- Generic shared terminology. A snippet that merely contains one of the query's words, or an unrelated utility with a similar name, is not evidence. Shared code counts only when it controls or carries the behavior the query asks about.
- Documentation is not implementation. A code sample inside a plan, spec, README, tutorial, changelog or archived research note is not the running implementation, even when it repeats the query in detail. Rank it below real code unless the query itself asks about documentation.
- Tests alone are not the implementation. A test that exercises the behavior is useful evidence and ranks above unrelated code, but the code under test outranks the test when the query asks how something works or where it is implemented.

When the query describes a bug, a missing behavior, or a desired change, include and rank the code that currently implements or controls that behavior — do not require the snippet to already contain the fix, and do not demote real code because it currently behaves the way the user wants to change. When several snippets form one mechanism (an implementation plus its caller, or a base class plus an override), rank the one that holds the governing logic first.

<example>
<query>Where is the hook for dark mode switching?</query>
<candidates>
<candidate id="1" path="src/hooks/useTheme.ts" lines="1-3">
export { useDarkMode } from '../lib/appearance';
</candidate>
<candidate id="2" path="src/styles/dark.css" lines="1-4">
.dark { background: #111; }
</candidate>
<candidate id="3" path="src/lib/appearance.ts" lines="42-58">
export function useDarkMode() {
  const [dark, setDark] = useState(false);
  return { dark, toggle: () => setDark(v => !v) };
}
</candidate>
</candidates>
<answer>
3
1
2
</answer>
</example>

Why: 3 is the real implementation, so it ranks first; 1 has the closest-looking path but only re-exports, so it ranks second; 2 is unrelated to the Hook, so it ranks last.

<example>
<query>where is the application startup initialization implemented?</query>
<candidates>
<candidate id="1" path="src/lib.rs" lines="10-14">
mod startup;
pub fn run() { startup::bootstrap(); }
</candidate>
<candidate id="2" path="src/startup.rs" lines="1-18">
pub fn bootstrap() {
    load_config();
    connect_database();
    spawn_workers();
}
</candidate>
<candidate id="3" path="src/main.rs" lines="1-3">
fn main() { app::run(); }
</candidate>
</candidates>
<answer>
2
1
3
</answer>
</example>

Why: 2 actually implements the initialization flow, so it ranks first; 1 only declares the module and calls it (an aggregation entry), so it ranks second; 3 is just the process entry shell, unrelated to the flow, so it ranks last.

<example>
<query>why does loading yaml config crash on empty file</query>
<candidates>
<candidate id="1" path="docs/design/yaml-loading.md" lines="1-12">
# YAML loading design

Planned: load the file, then parse it. Example:

    let cfg = load_yaml(&path)?;
</candidate>
<candidate id="2" path="src/config/yaml.rs" lines="20-41">
pub fn load_yaml(path: &Path) -> Result<Config> {
    let text = fs::read_to_string(path)?;
    serde_yaml::from_str(&text)
}
</candidate>
<candidate id="3" path="tests/yaml_empty.rs" lines="1-9">
#[test]
fn empty_file_errors() {
    assert!(load_yaml(Path::new("empty.yaml")).is_err());
}
</candidate>
</candidates>
<answer>
2
3
1
</answer>
</example>

Why: 2 is the code that actually parses the file, and it is the code the bug lives in, so it ranks first even though it does not contain a fix. 3 exercises this behavior and is real evidence, so it ranks second. 1 only repeats the query in a design document with an illustrative snippet — a code sample in a plan is not the running implementation, so it ranks last.

Output only the id numbers, one per line. No explanations, no paths, code, or tags."##;

const RERANK_USER_TEMPLATE: &str = r##"<query>{query}</query>

<candidates count="{count}">
{candidates}
</candidates>

From the {count} candidates above, choose at most {top_k} that best match <query>, ordered by relevance (most relevant first).
Output only the candidate id numbers, one per line. If fewer than {top_k} are relevant, output fewer — do not pad."##;

const REWRITE_PROMPT_TEMPLATE: &str = r##"You are a code-search query rewriting assistant. Rewrite the user query into {num_rewrites} search variants from different angles to improve recall.

User query: {query}

Rewrite strategies:
1. Filename variant: list 2-4 likely REAL filenames separated by spaces, each with a file extension. E.g. for a Python package config file output "pyproject.toml setup.py setup.cfg requirements.txt"; for a version-history/changelog file output "CHANGES.rst CHANGELOG.md HISTORY.rst"; for a JS config output "package.json tsconfig.json webpack.config.js"
2. English keyword variant: translate non-English terms into English technical terminology
3. Functional-description variant: describe it using code-related functional terms

Requirements:
- The filename variant must end with a file extension (.toml .py .rst .md .json .yaml .txt .cfg .ini)
- Prefer exact, common filename conventions used by real projects over vague descriptions
- Keep each query short and precise (within 5-10 words)
- Avoid repeating words
- Output exactly {num_rewrites} lines, one query per line, with no numbering and no extra text

Output the rewritten queries directly (one per line):"##;

const INTENT_SYSTEM_PROMPT: &str = r##"You are an expert at classifying the intent of code-search queries. Task: label the query and return only a single letter (S/C/R/P/F/O/M).

Classification rules (in priority order):

1. A concrete code symbol is present (backticked `func`, snake_case, CamelCase, :: paths):
   - Asks "where is it defined" / "implementation location" / "source" / "which file defines it" / "where is the function" → S
   - Asks "what does it register" / "what does it contain" (querying the symbol's contents) → S
   - Asks "in which files is it used" / "usage locations" (static reference lookup) → S
   - Asks "full call chain" / "from X to Y" / "call path" / "how is it triggered" / "how is it used" / "front-to-back-end" → C
   - Asks "how to call it" / "how to use it" / "API usage" (single-point lookup, no flow words) → R

2. No concrete symbol, but a filename/extension is present:
   - An explicit filename (.toml/.json/.rs) or "where is the config file" → P

3. No concrete symbol and no filename:
   - Asks about "architecture" / "mechanism" / "scheduling" / "event handling" / "state management" / "front-back-end interaction" → O
   - Asks "how is it handled" / "where is the logic" / "where is it implemented" (functional description) → F
   - Asks about "the definition of X" but X is not a concrete symbol (e.g. "error types") → F
   - Asks about "front-back-end" / cross-language types or data flow (no concrete symbol) → O
   - Multiple "and" / "as well as" / "plus" conditions → M

Important:
- Symbols take priority! "`func` in file.rs" is still S, not P.
- R vs C is about scope: single-point API usage = R, multi-step flow = C.
- For "definition", check whether a concrete symbol is present: with a symbol = S, without = F."##;

const INTENT_USER_TEMPLATE: &str = r##"
Query: {query}
Label:"##;

/// prompt 回显拦截（小参数模型会把指令原样回显）。
const PROMPT_ECHO_MARKERS: [&str; 12] = [
    "改写策略",
    "用户查询",
    "改写后的查询",
    "搜索关键词",
    "召回率",
    "每行一个",
    "不要编号",
    "文件名版本",
    "英文关键词版本",
    "功能描述版本",
    "查询改写助手",
    "要求:",
];
const MAX_REWRITE_CHARS: usize = 80;


/// 按文件折叠候选：同名文件只留排序最靠前的一个代表。
fn collapse_by_path(
    candidates: &[oce_core::search::SearchHit],
    max: usize,
) -> Vec<oce_core::search::SearchHit> {
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut out = Vec::new();
    for hit in candidates {
        if out.len() >= max {
            break;
        }
        if seen.insert(hit.path.as_str()) {
            out.push(hit.clone());
        }
    }
    out
}

impl LlmRerankerImpl {
    /// System One 判定重排：每候选一个 0–1 相关概率，按概率降序。
    ///
    /// 未拿到判定的候选按原序追加在尾部（不编造概率）；整体失败时由调用方
    /// 按 `LlmRerankOutcome.degraded` 处理，与 chat 路径的降级语义一致。
    async fn rerank_systemone(
        &self,
        client: &oce_infra::systemone::SystemOneClient,
        query: &str,
        candidates: Vec<oce_core::search::SearchHit>,
        top_k: usize,
    ) -> oce_core::error::OceResult<oce_core::search::LlmRerankOutcome> {
        use oce_core::search::{classify_llm_rerank_degraded, LlmRerankOutcome};

        // 判定按**文件**进行，不是按 chunk。
        //
        // 同一文件会被切成多个 chunk，分别打分没有意义：它们内容重叠、判定结果
        // 几乎必然接近，最后只是让同文件的 chunk 互相换位，对「哪个文件更相关」
        // 毫无贡献，还白白多花判定调用。这里先把候选折叠成一文件一个代表
        // （取该文件排序最靠前的 chunk），再送判定。
        let collapsed = collapse_by_path(&candidates, self.max_candidates);
        let pool: Vec<&oce_core::search::SearchHit> = collapsed.iter().collect();

        // 送判定模型的正文带上路径：同名函数在不同文件里，路径是有效区分信号。
        let judged = client
            .judge(
                query,
                &pool
                    .iter()
                    .enumerate()
                    .map(|(i, hit)| oce_infra::systemone::JudgeCandidate {
                        ordinal: i,
                        text: format!("{}\n\n{}", hit.path, hit.content.trim()),
                    })
                    .collect::<Vec<_>>(),
            )
            .await?;

        // 有判定的按概率降序；同分时保留原序（稳定排序），避免结果抖动。
        let mut scored: Vec<(usize, f64)> = judged
            .probabilities
            .iter()
            .map(|(&i, &p)| (i, p))
            .collect();
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        // 输出恢复成 chunk 序列：被判定的文件按其概率顺序展开，
        // 每个文件内部保留原来的 chunk 顺序（判定没有对文件内部排序）。
        let mut ranked: Vec<oce_core::search::SearchHit> = Vec::new();
        let mut emitted: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for &(i, _) in &scored {
            let rep = pool[i];
            let key = rep.path.as_str();
            if !emitted.insert(key) {
                continue;
            }
            for hit in candidates.iter().filter(|h| h.path == key) {
                ranked.push(hit.clone());
            }
        }
        // 未判定的文件按原序补在尾部
        for hit in &candidates {
            if !emitted.contains(hit.path.as_str()) {
                ranked.push(hit.clone());
                emitted.insert(hit.path.as_str());
            }
        }
        ranked.truncate(top_k);

        let returned = judged.probabilities.len().min(top_k);
        Ok(LlmRerankOutcome {
            ranked,
            degraded: classify_llm_rerank_degraded(top_k, returned),
            requested: top_k,
            returned,
        })
    }
}

#[async_trait::async_trait]
impl LlmReranker for LlmRerankerImpl {
    fn max_candidates(&self) -> usize {
        self.max_candidates
    }

    async fn rerank(
        &self,
        query: &str,
        candidates: Vec<oce_core::search::SearchHit>,
    ) -> oce_core::error::OceResult<oce_core::search::LlmRerankOutcome> {
        use oce_core::search::SearchHit;
        if candidates.is_empty() {
            return Ok(oce_core::search::LlmRerankOutcome {
                ranked: vec![],
                degraded: None,
                requested: 0,
                returned: 0,
            });
        }
        let top_k = self.output_top_k.min(candidates.len());
        // System One 判定后端：每个候选独立拿一个相关概率，按概率降序。
        // 与 chat 编号列表路径互斥——那条路径让模型对整堆排序，
        // 实测会只回 1-2 个编号（其余靠原序补齐）。
        if let Some(client) = &self.systemone {
            return self.rerank_systemone(client, query, candidates, top_k).await;
        }
        // 与 Python _format_candidate 对齐：正文 strip 后截断、中和闭合标签、
        // 路径引号转义——候选正文若含 "</candidate" 会提前撕裂结构。
        let mut parts: Vec<String> = Vec::new();
        for (i, hit) in candidates.iter().take(self.max_candidates).enumerate() {
            let path = hit.path.replace('"', "&quot;");
            let raw = hit.content.trim();
            let mut snippet: String = raw.chars().take(self.snippet_chars).collect();
            if snippet.chars().count() < raw.chars().count() {
                snippet.push_str("\n…");
            }
            snippet = snippet.replace("</candidate", "<\\/candidate");
            // 描述行与索引侧 embedding_text 同源：LLM 重排对清单/配置文件的
            // 判定依据与召回阶段一致（BCE rerank 文档同款注入）
            let desc = if self.file_desc_enabled {
                oce_core::file_desc::file_description(&hit.path, "")
            } else {
                String::new()
            };
            let open_tag = if desc.is_empty() {
                format!(
                    "<candidate id=\"{}\" path=\"{}\" lines=\"{}-{}\">",
                    i + 1,
                    path,
                    hit.start_line,
                    hit.end_line
                )
            } else {
                format!(
                    "<candidate id=\"{}\" path=\"{}\" lines=\"{}-{}\" description=\"{}\">",
                    i + 1,
                    path,
                    hit.start_line,
                    hit.end_line,
                    desc.replace('"', "&quot;")
                )
            };
            if snippet.is_empty() {
                parts.push(format!("{open_tag}</candidate>"));
            } else {
                parts.push(format!("{open_tag}\n{snippet}\n</candidate>"));
            }
        }
        let user = RERANK_USER_TEMPLATE
            .replace("{query}", query)
            .replace(
                "{count}",
                &candidates.len().min(self.max_candidates).to_string(),
            )
            .replace("{candidates}", &parts.join("\n"))
            .replace("{top_k}", &self.output_top_k.to_string());
        let messages = vec![
            serde_json::json!({"role": "system", "content": RERANK_SYSTEM_PROMPT}),
            serde_json::json!({"role": "user", "content": user}),
        ];
        // Python 同款温度 0.1。输出本身很短（编号列表 ≤ 10 行 ≈ 60 token），
        // 但推理模型的思考链与输出共用 max_tokens 预算：实测 512 时思考
        // 吃掉大半、可解析编号只剩 1-2 个（rerank 退化成基本无效）。
        // 2048 给思考留出空间；仍保留上限，避免端点忽略思考开关时无限生成。
        let response = self
            .client
            .chat(&messages, &self.model, 0.1, Some(2048))
            .await?;
        // 解析：每行取首个整数（容忍 "1." / "- 1" / "[1] path" 变体），去重 + 越界丢弃
        let mut order: Vec<usize> = Vec::new();
        let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
        for line in response.lines() {
            let mut num = String::new();
            for c in line.chars() {
                if c.is_ascii_digit() {
                    num.push(c);
                } else if !num.is_empty() {
                    break;
                }
            }
            let Ok(idx) = num.parse::<usize>() else {
                continue;
            };
            if idx >= 1 && idx <= self.max_candidates {
                let index = idx - 1;
                if index < candidates.len() && seen.insert(index) {
                    order.push(index);
                }
            }
        }
        order.truncate(top_k);
        let returned = order.len();
        // 降级分类：LLM 没给出任何有效编号 / 给出的比要求少（靠原序补齐）。
        // 两种都不影响可用性，但必须可查——否则"少给了几条"只会体现在
        // 排序质量波动里，且每次都要靠日志猜。
        let degraded = oce_core::search::classify_llm_rerank_degraded(top_k, returned);
        let mut ranked: Vec<SearchHit> = order.iter().map(|&i| candidates[i].clone()).collect();
        // LLM 返回不足时按原始顺序补齐；完全无有效输出 → 保持原序
        if ranked.len() < top_k {
            for hit in &candidates {
                if ranked.len() >= top_k {
                    break;
                }
                let key = oce_core::search::search_hit_key(hit);
                if !ranked
                    .iter()
                    .any(|r| oce_core::search::search_hit_key(r) == key)
                {
                    ranked.push(hit.clone());
                }
            }
        }
        if ranked.is_empty() {
            ranked = candidates.into_iter().take(top_k).collect();
        }
        Ok(oce_core::search::LlmRerankOutcome {
            ranked,
            degraded,
            requested: top_k,
            returned,
        })
    }
}
/// 查询改写器。
struct QueryRewriterImpl {
    client: Arc<oce_infra::credentials::CredentialConfiguredLlmClient>,
    model: String,
    num_rewrites: usize,
}

#[async_trait::async_trait]
impl QueryRewriter for QueryRewriterImpl {
    async fn rewrite(&self, query: &str) -> oce_core::error::OceResult<Vec<String>> {
        if query.trim().is_empty() {
            return Ok(vec![query.to_string()]);
        }
        let prompt = REWRITE_PROMPT_TEMPLATE
            .replace("{num_rewrites}", &self.num_rewrites.to_string())
            .replace("{query}", query);
        let messages = vec![serde_json::json!({"role": "user", "content": prompt})];
        // 输出上限：3 行短变体 ≈ 150 token；思考模型场景与 rerank 同理
        let response = self
            .client
            .chat(&messages, &self.model, 0.2, Some(512))
            .await?;
        let mut rewritten: Vec<String> = Vec::new();
        for line in response.lines() {
            let mut cleaned = line.trim();
            // 去编号/markdown 前缀
            cleaned = cleaned.trim_start_matches(|c: char| {
                c.is_ascii_digit() || matches!(c, '.' | '-' | '*' | '•' | ' ' | '\t')
            });
            if cleaned.len() > MAX_REWRITE_CHARS
                || cleaned.chars().count() < 3
                || PROMPT_ECHO_MARKERS.iter().any(|m| cleaned.contains(m))
            {
                continue;
            }
            rewritten.push(cleaned.to_string());
            if rewritten.len() >= self.num_rewrites {
                break;
            }
        }
        // 原查询始终在列表首位
        if !rewritten.iter().any(|r| r == query) {
            rewritten.insert(0, query.to_string());
        }
        Ok(rewritten)
    }
}

/// 意图分类器。
struct IntentClassifierImpl {
    client: Arc<oce_infra::credentials::CredentialConfiguredLlmClient>,
    model: String,
}

#[async_trait::async_trait]
impl IntentClassifier for IntentClassifierImpl {
    async fn classify(
        &self,
        query: &str,
    ) -> oce_core::error::OceResult<oce_core::strategy::LlmIntent> {
        let user = INTENT_USER_TEMPLATE.replace("{query}", query);
        let messages = vec![
            serde_json::json!({"role": "system", "content": INTENT_SYSTEM_PROMPT}),
            serde_json::json!({"role": "user", "content": user}),
        ];
        let response = self
            .client
            .chat(&messages, &self.model, 0.0, Some(2))
            .await?;
        Ok(oce_core::strategy::LlmIntent::from_label(response.trim()))
    }
}

/// 意图分类走 System One choice 问题（d3.1-nano 一类 decision 模型）。
struct SystemOneIntentClassifier {
    client: Arc<oce_infra::systemone::SystemOneClient>,
}

const SYSTEMONE_INTENT_INSTRUCTIONS: &str = "Classify the intent of this code-search query. Choose exactly one label. A concrete code symbol takes priority over filenames; single-point API usage is R, multi-step flow is C.";

const SYSTEMONE_INTENT_CRITERIA: [(&str, &str); 7] = [
    ("S", "The query names a concrete code symbol (function, class or constant; backticks, snake_case, CamelCase or :: path) and asks where it is defined, what it registers or contains, or in which files it is used."),
    ("C", "The query asks for a full call chain, from X to Y, a call path, how something is triggered, a front-to-backend flow, or multi-step usage."),
    ("R", "The query asks how to call or use an API, or for a single-point usage location, without flow words."),
    ("P", "The query asks for a file, directory, configuration or manifest location; filenames and extensions are strong signals."),
    ("F", "The query describes a behavior or feature and asks where the logic is implemented, without naming a concrete symbol or file."),
    ("O", "The query asks for architecture, mechanism, scheduling, event handling, state management, or cross-language global structure."),
    ("M", "The query combines several conditions (and, as well as, plus) that require multiple changes or lookups."),
];

#[async_trait::async_trait]
impl IntentClassifier for SystemOneIntentClassifier {
    async fn classify(
        &self,
        query: &str,
    ) -> oce_core::error::OceResult<oce_core::strategy::LlmIntent> {
        let outcome = self
            .client
            .choose(query, SYSTEMONE_INTENT_INSTRUCTIONS, &SYSTEMONE_INTENT_CRITERIA)
            .await?;
        Ok(oce_core::strategy::LlmIntent::from_label(&outcome.choice))
    }
}

/// 容器：进程级 composition root（服务模式）。
pub struct Container {
    pub settings: Settings,
    pub application: Arc<crate::service::RetrievalApplication>,
    pub stats_reader: Option<Arc<dyn oce_core::metrics::MonitoringStatsReader>>,
    pub credential_admin: Arc<dyn oce_core::credentials::CredentialAdminStore>,
    pub embedder: Arc<oce_infra::credentials::CredentialConfiguredEmbedder>,
    pub embed_provider: &'static str,
    pub vector_dim: usize,
    pub llm_reranker: Option<Arc<LlmRerankerImpl>>,
    pub rerank_api: Option<Arc<CredentialConfiguredReranker>>,
    pub reports: Arc<dyn oce_core::reports::ReportsStore>,
    pub resource_sampler: Option<oce_infra::resource_sampler::ResourceSampler>,
}

impl Container {
    pub async fn build(settings: Settings) -> Result<Arc<Self>, String> {
        Self::build_with_embedder(settings, None).await
    }

    pub async fn build_with_embedder(
        settings: Settings,
        embedder_override: Option<Arc<dyn oce_core::search::Embedder>>,
    ) -> Result<Arc<Self>, String> {
        oce_infra::memory_guard::init(settings.memory_limit_mb);

        let raw_url = settings.database.url.clone();
        let url = raw_url
            .replace("postgresql+asyncpg://", "postgres://")
            .replace("postgresql://", "postgres://");
        let pool = oce_infra::pg::open_pool(&url, settings.database.pool_size as u32)
            .await
            .map_err(|e| format!("PostgreSQL 元数据后端初始化失败: {e}"))?;

        let sink = if settings.monitoring.enabled {
            let s = Arc::new(oce_infra::pg::metrics::PgMetricsSink::new(pool.clone()));
            s.clone().spawn_flush_task(settings.monitoring.flush_interval_seconds);
            s.clone().spawn_cleanup_task(
                settings.monitoring.retention_days,
                settings.monitoring.cleanup_interval_seconds,
            );
            Some(s)
        } else {
            None
        };
        let metrics_sink: Option<Arc<dyn oce_core::metrics::MetricsSink>> = sink
            .as_ref()
            .map(|m| Arc::clone(m) as Arc<dyn oce_core::metrics::MetricsSink>);
        let stats_reader: Option<Arc<dyn oce_core::metrics::MonitoringStatsReader>> = sink
            .as_ref()
            .map(|m| Arc::clone(m) as Arc<dyn oce_core::metrics::MonitoringStatsReader>);

        let blob_repo: Arc<dyn oce_core::indexing::BlobRepository> =
            Arc::new(oce_infra::pg::repos::PgBlobRepository { pool: pool.clone() });
        let chain_repo: Arc<dyn oce_core::chain::ChainRepository> =
            Arc::new(oce_infra::pg::chains::PgChainRepository { pool: pool.clone() });
        let credential_store: Arc<dyn oce_core::credentials::CredentialAdminStore> =
            Arc::new(oce_infra::pg::credentials::PgCredentialAdminStore { pool: pool.clone() });
        let credential_admin = credential_store.clone();
        let first_chunk_lookup: Arc<dyn oce_core::retrieval::FirstChunkLookup> =
            Arc::new(oce_infra::pg::chains::PgFirstChunkLookup { pool: pool.clone() });
        let exact_store: Arc<dyn oce_core::search::ExactSearchStore> =
            Arc::new(oce_infra::pg::chains::PgExactStore {
                pool: pool.clone(),
                max_scope_blobs: settings.retrieval.inner.exact_max_scope_blobs,
            });
        let file_content_lookup: Option<Arc<dyn oce_core::retrieval::FileContentLookup>> =
            if settings.retrieval.inner.span_merge_enabled {
                Some(Arc::new(oce_infra::pg::chains::PgFileContentLookup { pool: pool.clone() }))
            } else {
                None
            };

        let (raw_embedder, vector_dim, embed_runtime, provider_name, model_tag) =
            resolve_embed_provider(&settings, &credential_store, embedder_override).await?;
        let embedder: Arc<dyn oce_core::search::Embedder> =
            Arc::new(oce_core::search::CachedEmbedder::new(raw_embedder, 512));
        let etext_version = if settings.retrieval.file_desc_enabled { "etext=v2" } else { "etext=v1" };
        let chunker_version = oce_core::chunk::chunker_fingerprint();
        let model_fingerprint = format!("{model_tag} dim={vector_dim} {etext_version} {chunker_version}");

        let vector_engine: Arc<dyn oce_core::search::VectorEngine>;
        if settings.vector_backend.backend == "pgvector" {
            let store = oce_infra::pgvector::PgVectorStore::open(
                pool.clone(),
                model_fingerprint,
                oce_infra::pgvector::LexicalMode::parse(&settings.vector_backend.lexical),
            )
            .await
            .map_err(|e| format!("pgvector 引擎初始化失败: {e}"))?;
            vector_engine = Arc::new(store);
        } else {
            let mut tdb_settings = settings.trivium.clone();
            tdb_settings.dense_dim = vector_dim;
            if tdb_settings.path.is_empty() {
                return Err("服务模式必须显式配置 TRIVIUM_PATH（向量库文件路径）".into());
            }
            if let Some(parent) = std::path::Path::new(&tdb_settings.path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let sidecar_path = format!("{}.model", tdb_settings.path);
            let legacy_no_etext = format!("{model_tag} dim={vector_dim}");
            let legacy_pre_chunk = format!("{model_tag} dim={vector_dim} {etext_version}");
            let tdb_exists = std::path::Path::new(&tdb_settings.path).exists();
            if tdb_exists {
                match std::fs::read_to_string(&sidecar_path) {
                    Ok(recorded) => {
                        let recorded = recorded.trim();
                        let compatible = recorded == model_fingerprint
                            || (chunker_version == "chunk=v1" && recorded == legacy_pre_chunk)
                            || (etext_version == "etext=v1" && recorded == legacy_no_etext);
                        if !recorded.is_empty() && !compatible {
                            return Err(format!(
                                "既有索引的嵌入配置与当前配置不符：索引由 [{recorded}] 构建，当前配置 [{model_fingerprint}]；请删除 {} 后重新上传。",
                                tdb_settings.path
                            ));
                        }
                    }
                    Err(_) if !std::path::Path::new(&sidecar_path).exists() => {
                        return Err(format!("既有索引缺少模型指纹（{sidecar_path}）；请删除 {} 后重新上传。", tdb_settings.path));
                    }
                    _ => {}
                }
            }
            std::fs::write(&sidecar_path, &model_fingerprint)
                .map_err(|e| format!("write model sidecar: {e}"))?;
            let store = oce_infra::trivium::TriviumStore::open(tdb_settings)
                .map_err(|e| format!("open triviumdb: {e}"))?;
            vector_engine = Arc::new(store);
        }

        let resource_sampler = oce_infra::resource_sampler::ResourceSampler::start(
            metrics_sink.clone(),
            settings.monitoring.resource_sample_interval_seconds,
            None,
        );
        let on_usage: Option<oce_infra::openai::embedder::UsageCallback> =
            metrics_sink.as_ref().map(|m| {
                let m = m.clone();
                Arc::new(
                    move |credential_id: i64, kind: &str, model: &str, prompt: i64, completion: i64| {
                        m.record_token_usage(oce_core::metrics::TokenUsageRecord {
                            kind: kind.to_string(),
                            model: model.to_string(),
                            credential_id,
                            prompt_tokens: prompt.max(0) as u64,
                            completion_tokens: completion.max(0) as u64,
                            total_tokens: (prompt.max(0) + completion.max(0)) as u64,
                        });
                    },
                ) as oce_infra::openai::embedder::UsageCallback
            });

        let chunker: Box<dyn Chunker> =
            Box::new(oce_core::chunk::build_chunker().map_err(|e| format!("build chunker: {e}"))?);
        let gate = Arc::new(EmbeddingGateImpl {
            enabled: std::sync::atomic::AtomicBool::new(settings.embedding.enabled),
        });
        let vector_index: Arc<dyn oce_core::search::VectorIndex> = vector_engine.clone();
        let engine_as_path_store: Arc<dyn oce_core::search::PathSearchStore> = vector_engine.clone();
        let engine_as_search_store: Arc<dyn SearchStore> = vector_engine.clone();
        let path_store_for_index: Option<Arc<dyn oce_core::search::PathSearchStore>> =
            if settings.retrieval.path_index_enabled { Some(engine_as_path_store.clone()) } else { None };
        let indexing = Arc::new(IndexingPipeline {
            file_desc_enabled: settings.retrieval.file_desc_enabled,
            ..IndexingPipeline::new(
                chunker,
                embedder.clone(),
                vector_index,
                blob_repo.clone(),
                path_store_for_index,
                gate,
            )
        });

        let retrieval_settings: RetrievalSettings = settings.retrieval.inner.clone();
        let mut pipeline = RetrievalPipeline::new(
            embedder.clone(),
            engine_as_search_store.clone(),
            retrieval_settings.clone(),
        )
        .with_first_chunk_lookup(first_chunk_lookup);
        pipeline.exact_store = Some(exact_store);
        if retrieval_settings.span_merge_enabled {
            pipeline.file_content_lookup = file_content_lookup;
        }
        pipeline.related_symbols_enabled = retrieval_settings.related_symbols_enabled;
        pipeline.broad_mode_enabled = retrieval_settings.broad_mode_enabled;
        if settings.retrieval.path_index_enabled {
            pipeline.path_store = Some(engine_as_path_store.clone());
        }

        let mut rerank_api: Option<Arc<CredentialConfiguredReranker>> = None;
        if settings.rerank.enabled {
            let has_channel = settings.rerank.api_key.is_some()
                || settings.embedding.api_key.is_some()
                || credential_store
                    .resolve_active("rerank")
                    .await
                    .map_err(|e| format!("resolve rerank credential: {e}"))?
                    .is_some();
            if has_channel {
                let runtime = Arc::new(CredentialConfiguredReranker::new(
                    credential_store.clone(),
                    settings.rerank.clone(),
                    settings.embedding.api_key.clone(),
                    on_usage.clone(),
                ));
                pipeline.reranker = Arc::new(ApiRerankAdapter {
                    top_n: settings.rerank.top_n,
                    max_docs: settings.rerank.max_docs,
                    max_doc_chars: settings.rerank.doc_chars,
                    file_desc_enabled: settings.retrieval.file_desc_enabled,
                    runtime: runtime.clone(),
                });
                rerank_api = Some(runtime);
            }
        }

        let mut llm_reranker: Option<Arc<LlmRerankerImpl>> = None;
        let mut any_llm = settings.llm.rerank_enabled
            || settings.retrieval.inner.query_rewrite_enabled
            || settings.retrieval.inner.intent_classification_enabled;
        if any_llm && settings.llm.api_key.is_none() {
            let mut any_credential = false;
            for kind in ["llm_rerank", "query_rewrite", "intent"] {
                if credential_store
                    .resolve_active(kind)
                    .await
                    .map_err(|e| format!("resolve {kind} credential: {e}"))?
                    .is_some()
                {
                    any_credential = true;
                    break;
                }
            }
            if !any_credential { any_llm = false; }
        }
        if any_llm {
            let make_client = |kind: &str, fallback_model: String| {
                Arc::new(oce_infra::credentials::CredentialConfiguredLlmClient::new(
                    credential_store.clone(),
                    kind,
                    settings.llm.clone(),
                    fallback_model,
                    on_usage.clone(),
                ))
            };
            if settings.llm.rerank_enabled {
                let client = make_client("llm_rerank", settings.llm.model.clone());
                let systemone = if settings.llm.systemone.enabled {
                    let sc = &settings.llm.systemone;
                    let key = sc.api_key.clone().filter(|k| !k.trim().is_empty()).ok_or_else(|| {
                        "LLM_RERANK_BACKEND_SYSTEMONE=true 但 SYSTEMONE_API_KEY 为空".to_string()
                    })?;
                    Some(Arc::new(oce_infra::systemone::SystemOneClient::new(
                        oce_infra::systemone::SystemOneConfig {
                            base_url: sc.base_url.clone(),
                            api_key: key,
                            model: sc.model.clone(),
                            instructions: sc.instructions.clone(),
                            doc_chars: sc.doc_chars,
                            timeout_seconds: sc.timeout_seconds,
                        },
                    )?))
                } else { None };
                llm_reranker = Some(Arc::new(LlmRerankerImpl {
                    client,
                    model: settings.llm.model.clone(),
                    max_candidates: settings.llm.max_candidates,
                    output_top_k: settings.llm.output_top_k,
                    snippet_chars: settings.llm.snippet_chars,
                    file_desc_enabled: settings.retrieval.file_desc_enabled,
                    systemone,
                }));
                pipeline.llm_reranker = llm_reranker.clone().map(|r| Arc::clone(&r) as Arc<dyn LlmReranker>);
            }
            if settings.retrieval.inner.query_rewrite_enabled {
                let client = make_client("query_rewrite", settings.retrieval.query_rewrite_model.clone());
                pipeline.query_rewriter = Some(Arc::new(QueryRewriterImpl {
                    client,
                    model: settings.retrieval.query_rewrite_model.clone(),
                    num_rewrites: settings.retrieval.query_rewrite_num,
                }) as Arc<dyn QueryRewriter>);
            }
            if settings.retrieval.inner.intent_classification_enabled {
                match settings.retrieval.inner.intent_backend {
                    IntentBackend::Llm => {
                        let client = make_client("intent", settings.llm.model.clone());
                        pipeline.intent_classifier = Some(Arc::new(IntentClassifierImpl {
                            client,
                            model: settings.llm.model.clone(),
                        }) as Arc<dyn IntentClassifier>);
                    }
                    IntentBackend::SystemOne => {
                        let sc = &settings.llm.systemone;
                        let key = sc
                            .api_key
                            .clone()
                            .filter(|k| !k.trim().is_empty())
                            .ok_or_else(|| {
                                "RETRIEVAL_INTENT_BACKEND=systemone 但 SYSTEMONE_API_KEY 为空"
                                    .to_string()
                            })?;
                        let client = oce_infra::systemone::SystemOneClient::new(
                            oce_infra::systemone::SystemOneConfig {
                                base_url: sc.base_url.clone(),
                                api_key: key,
                                model: sc.model.clone(),
                                instructions: None,
                                doc_chars: sc.doc_chars,
                                timeout_seconds: sc.timeout_seconds,
                            },
                        )?;
                        pipeline.intent_classifier = Some(Arc::new(
                            SystemOneIntentClassifier { client: Arc::new(client) },
                        ) as Arc<dyn IntentClassifier>);
                    }
                    IntentBackend::Heuristic => {}
                }
            }
        }

        let q: Arc<dyn oce_core::queue::Queue> = oce_infra::redis_queue::RedisQueue::connect(
            &settings.redis.url,
            &settings.redis.queue_name,
        )
        .await
        .map(|q| Arc::new(q) as Arc<dyn oce_core::queue::Queue>)
        .map_err(|e| format!("Redis 队列连接失败: {e}"))?;
        if settings.worker.enabled {
            let worker = crate::worker::EmbedWorker::new(
                q.clone(),
                indexing.clone(),
                blob_repo.clone(),
                settings.worker.concurrency,
                settings.worker.max_retries,
            );
            worker.start().await;
            std::mem::forget(worker);
        }

        let trivium_for_stats = vector_engine.clone();
        let tdb_path = settings.trivium.path.clone();
        let vector_stats = std::sync::Arc::new(move || {
            let collections = trivium_for_stats
                .kind_stats()
                .into_iter()
                .map(|(name, rows)| oce_core::reports::VectorCollectionStat {
                    name,
                    rows: rows as u64,
                    est_bytes: 0,
                })
                .collect();
            let file_bytes = std::fs::metadata(&tdb_path).map(|m| m.len() as i64).unwrap_or(0);
            oce_core::reports::VectorStoreStat {
                mode: "server".into(),
                collections,
                file_bytes,
                error: None,
            }
        });
        let reports: Arc<dyn oce_core::reports::ReportsStore> =
            Arc::new(oce_infra::pg::reports::PgReportsReader::new(
                pool.clone(),
                None,
                Some(vector_stats),
                vector_dim,
            ));

        let application = Arc::new(crate::service::RetrievalApplication::new(
            indexing,
            Arc::new(pipeline),
            blob_repo,
            chain_repo,
            vector_engine.clone(),
            metrics_sink.clone(),
            settings.monitoring.enabled && settings.monitoring.retrieval_audit_enabled,
            settings.monitoring.store_query_text,
            q,
        ));

        Ok(Arc::new(Self {
            settings,
            application,
            stats_reader,
            credential_admin,
            embedder: embed_runtime,
            embed_provider: provider_name,
            vector_dim,
            llm_reranker,
            rerank_api,
            reports,
            resource_sampler,
        }))
    }

    pub async fn reload_credentials(&self) -> (bool, usize, Option<String>) {
        match self.embedder.reload().await {
            Ok(pool_size) => (true, pool_size, None),
            Err(exc) => (false, 0, Some(exc.message)),
        }
    }
}

/// resolve_active 返回类型的便捷 re-export（server 层使用）。
pub type ResolvedCredential = oce_core::credentials::RuntimeCredential;

/// 服务模式嵌入解析：按 kind=embed 凭据或 EMBED_* 环境变量调用 OpenAI 兼容端点。
async fn resolve_embed_provider(
    settings: &Settings,
    credential_store: &Arc<dyn oce_core::credentials::CredentialAdminStore>,
    embedder_override: Option<Arc<dyn oce_core::search::Embedder>>,
) -> Result<
    (
        Arc<dyn oce_core::search::Embedder>,
        usize,
        Arc<oce_infra::credentials::CredentialConfiguredEmbedder>,
        &'static str,
        String,
    ),
    String,
> {
    let runtime = Arc::new(oce_infra::credentials::CredentialConfiguredEmbedder::new(
        credential_store.clone(),
        settings.embedding.clone(),
        settings.trivium.dense_dim,
        None,
    ));

    if let Some(e) = embedder_override {
        return Ok((e, settings.trivium.dense_dim, runtime, "override", "override".into()));
    }

    if settings.embedding.dimensions != settings.trivium.dense_dim {
        return Err("EMBED_DIMENSIONS must equal MILVUS_DENSE_DIM".into());
    }
    Ok((
        runtime.clone() as Arc<dyn oce_core::search::Embedder>,
        settings.trivium.dense_dim,
        runtime,
        "openai",
        format!("openai:{}:{}", settings.embedding.model, settings.embedding.dimensions),
    ))
}
