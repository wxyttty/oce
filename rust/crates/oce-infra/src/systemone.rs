//! System One 判定客户端（`POST /v1/systemone`）。
//!
//! 为什么不用「一个大 prompt 出编号列表」：那种形态让每个候选与整堆候选
//! 挤在同一段文本里，模型读到的是「对整堆问一个问题」，倾向给出几乎相同的
//! 判断，只回一两个编号。xerj 在 SciFact 上量到两种形态的差距——
//! 共享 state + 泛问 0.3822 nDCG@10，每候选进各自 question 的
//! `instructions` 0.8299（`docs/RERANK.md`，2026-09-20）。
//!
//! 本模块实现后者：一次调用、N 个 question、每 question 独立携带自己的文档，
//! 各返回一个 0–1 的相关概率。排序按概率降序。
//!
//! ## 两件不能做的事
//!
//! 1. **概率不能当阈值**。xerj 实测 BEIR 三语料 ECE 0.10–0.31（FiQA 上被判
//!    ~0.93 置信的文档只有 34% 相关）。只用于排序，不要拿去和
//!    `confidence_floor` 之类的固定阈值比较。
//! 2. **`instructions` 会按文档数复制**。它随每个 question 发送，30 个候选
//!    就是 30 份，所以有字符上限（见 [`MAX_INSTRUCTIONS_CHARS`]）。
//!
//! ## 线上格式（已对部署端点验证）
//!
//! 请求：
//! ```json
//! {"state": "<query>", "model": "jev-latest",
//!  "questions": {"d0": {"type": "noul",
//!    "instructions": {"question": "Does `document` ...", "document": "<正文>"}}}}
//! ```
//! 响应（本模块只消费 `noul`）：
//! ```json
//! {"model": "d3-nano-q8",
//!  "answers": {"d0": {"type": "noul", "noul": 0.894}},
//!  "usage": {"input_tokens": 387}}
//! ```

use oce_core::error::{OceError, OceResult};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

/// `instructions.question` 的字符上限。
///
/// 这份文本按候选数复制后随请求发送：窗口 300 时指令本身就能到 600KB。
/// 与 xerj 的 `MAX_INSTRUCTIONS_CHARS` 同值。
pub const MAX_INSTRUCTIONS_CHARS: usize = 2_000;

/// 默认每候选截断字符数。与 `LlmSettings::snippet_chars` 无关：这里的单位是
/// 送进判定模型的正文长度，过长只增加 token 成本，不改善排序。
pub const DEFAULT_DOC_CHARS: usize = 2_000;

/// 单次请求最多问多少个候选。超过就分批，避免单请求体过大。
pub const MAX_QUESTIONS_PER_CALL: usize = 64;

/// 默认判定问题。占位符 `` `document` `` 由服务端按 System One 约定解析，
/// 指向同一 question 的 `instructions.document` 字段。
pub const DEFAULT_QUESTION: &str = "Does `document` contain information that answers \
     the query in the state? Judge only whether `document` is relevant to the query, \
     not whether it is well written, complete, or a good answer.";

/// 判定客户端配置。
#[derive(Debug, Clone)]
pub struct SystemOneConfig {
    /// 形如 `http://host:8905/v1`；请求发往 `{base_url}/systemone`。
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    /// 覆盖默认判定问题（留空用 [`DEFAULT_QUESTION`]）。
    pub instructions: Option<String>,
    /// 每候选正文截断字符数。
    pub doc_chars: usize,
    pub timeout_seconds: f64,
}

impl SystemOneConfig {
    /// 把 base 规范化成「不含尾斜杠、且以 /v1 结尾」的形式。
    ///
    /// 用户可能填 `http://h:8905`、`http://h:8905/v1` 或 `http://h:8905/v1/systemone`；
    /// 三种都要能用，否则配置错误只会体现成 404。
    pub fn normalize_base(raw: &str) -> String {
        let mut b = raw.trim().trim_end_matches('/').to_string();
        if b.ends_with("/systemone") {
            b.truncate(b.len() - "/systemone".len());
        }
        if !b.ends_with("/v1") {
            b.push_str("/v1");
        }
        b
    }

    fn endpoint(&self) -> String {
        format!("{}/systemone", self.base_url.trim_end_matches('/'))
    }
}

/// 一个待判定的候选。
#[derive(Debug, Clone)]
pub struct JudgeCandidate {
    /// 调用方的序号，用于把响应映射回原候选（服务端可能乱序返回）。
    pub ordinal: usize,
    /// 送进模型的正文（已由调用方截断或由此处截断）。
    pub text: String,
}

/// choice 问题的结果：选中项、各选项概率、置信度。
#[derive(Debug, Clone, Default)]
pub struct ChoiceOutcome {
    pub choice: String,
    pub probabilities: HashMap<String, f64>,
    pub confidence: f64,
    pub input_tokens: u64,
}

/// 判定结果。
#[derive(Debug, Clone, Default)]
pub struct JudgeOutcome {
    /// ordinal → 相关概率（0–1）。
    pub probabilities: HashMap<usize, f64>,
    /// 服务端报告的输入 token 数（成本观测用）。
    pub input_tokens: u64,
    /// 未能取得判定的候选（服务端漏答或解析失败）。
    ///
    /// 调用方应把这些候选按原序保留，**不要**给它们编造概率。
    pub missing: Vec<usize>,
}

impl JudgeOutcome {
    /// 是否所有候选都拿到了判定。
    pub fn complete(&self, expected: usize) -> bool {
        self.missing.is_empty() && self.probabilities.len() == expected
    }
}

/// System One 判定客户端。
pub struct SystemOneClient {
    http: reqwest::Client,
    cfg: SystemOneConfig,
}

impl SystemOneClient {
    pub fn new(cfg: SystemOneConfig) -> Result<Self, String> {
        if cfg.api_key.trim().is_empty() {
            return Err("System One: api_key 为空".into());
        }
        let cfg = SystemOneConfig {
            base_url: SystemOneConfig::normalize_base(&cfg.base_url),
            ..cfg
        };
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs_f64(cfg.timeout_seconds.max(1.0)))
            .build()
            .map_err(|e| format!("System One: 构造 http client 失败: {e}"))?;
        Ok(Self { http, cfg })
    }

    pub fn config(&self) -> &SystemOneConfig {
        &self.cfg
    }

    /// 对一批候选求相关概率。
    ///
    /// 超过 [`MAX_QUESTIONS_PER_CALL`] 时自动分批；分批不改变结果语义。
    pub async fn judge(&self, query: &str, candidates: &[JudgeCandidate]) -> OceResult<JudgeOutcome> {
        if candidates.is_empty() {
            return Ok(JudgeOutcome::default());
        }
        let mut out = JudgeOutcome::default();
        for chunk in candidates.chunks(MAX_QUESTIONS_PER_CALL) {
            let part = self.judge_batch(query, chunk).await?;
            out.probabilities.extend(part.probabilities);
            out.input_tokens = out.input_tokens.saturating_add(part.input_tokens);
            out.missing.extend(part.missing);
        }
        out.missing.sort_unstable();
        Ok(out)
    }

    async fn judge_batch(
        &self,
        query: &str,
        batch: &[JudgeCandidate],
    ) -> OceResult<JudgeOutcome> {
        let body = self.build_request(query, batch);
        let text = self.post_raw(body).await?;
        parse_response(&text, batch)
    }

    /// 一次 choice 问题：用于意图分类等固定选项判定。
    ///
    /// 与 judge 的 noul 不同，choice 返回选中项与每个选项的概率；
    /// 概率同样只用于比较，不当阈值用（见模块注释）。
    pub async fn choose(
        &self,
        state: &str,
        instructions: &str,
        criteria: &[(&str, &str)],
    ) -> OceResult<ChoiceOutcome> {
        if criteria.is_empty() {
            return Err(OceError::new("System One choice: criteria 为空", "LlmError"));
        }
        let mut options = serde_json::Map::new();
        for (key, description) in criteria {
            options.insert((*key).to_string(), Value::String((*description).to_string()));
        }
        let body = json!({
            "state": state,
            "model": self.cfg.model,
            "questions": {
                "intent": {
                    "type": "choice",
                    "instructions": clip(instructions, MAX_INSTRUCTIONS_CHARS),
                    "criteria": options,
                }
            },
        });
        let text = self.post_raw(body).await?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| OceError::new(format!("System One 响应不是 JSON: {e}"), "LlmError"))?;
        parse_choice(&value)
    }

    /// 发请求并返回响应体文本；非 2xx 带截断错误体。
    async fn post_raw(&self, body: Value) -> OceResult<String> {
        let resp = self
            .http
            .post(self.cfg.endpoint())
            .header("Authorization", format!("Bearer {}", self.cfg.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| OceError::new(format!("System One 请求失败: {e}"), "LlmError"))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| OceError::new(format!("System One 读取响应失败: {e}"), "LlmError"))?;
        if !status.is_success() {
            // 截断错误体：网关错误页可能很长，但诊断只需要开头。
            let brief: String = text.chars().take(400).collect();
            return Err(OceError::new(
                format!("System One 返回 {status}: {brief}"),
                "LlmError",
            ));
        }
        Ok(text)
    }

    /// 构造请求体。抽成独立方法便于单测比对线上格式。
    fn build_request(&self, query: &str, batch: &[JudgeCandidate]) -> Value {
        let question = self
            .cfg
            .instructions
            .as_deref()
            .map(|s| clip(s, MAX_INSTRUCTIONS_CHARS))
            .unwrap_or_else(|| DEFAULT_QUESTION.to_string());

        let mut questions = serde_json::Map::new();
        for cand in batch {
            questions.insert(
                format!("d{}", cand.ordinal),
                json!({
                    "type": "noul",
                    "instructions": {
                        "question": question,
                        "document": clip(&cand.text, self.cfg.doc_chars),
                    }
                }),
            );
        }
        json!({
            "state": query,
            "model": self.cfg.model,
            "questions": questions,
        })
    }
}

/// 解析 choice 响应：`answers.intent.choice` 与各选项概率。
fn parse_choice(value: &Value) -> OceResult<ChoiceOutcome> {
    let answer = value
        .pointer("/answers/intent")
        .ok_or_else(|| OceError::new("System One choice: 响应缺少 answers.intent", "LlmError"))?;
    let choice = answer
        .get("choice")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if choice.is_empty() {
        return Err(OceError::new("System One choice: 响应缺少 choice", "LlmError"));
    }
    let probabilities = answer
        .get("probabilities")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(key, value)| value.as_f64().map(|p| (key.clone(), p)))
                .collect()
        })
        .unwrap_or_default();
    Ok(ChoiceOutcome {
        choice,
        probabilities,
        confidence: answer
            .get("confidence")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        input_tokens: value
            .pointer("/usage/input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

/// 解析 `answers[].noul`。
///
/// 容忍三种情况：缺 `answers`、个别 key 缺失、`noul` 非数字。这些都不算错误，
/// 只记进 `missing`——让调用方决定怎么处理未判定的候选。
fn parse_response(text: &str, batch: &[JudgeCandidate]) -> OceResult<JudgeOutcome> {
    let value: Value = serde_json::from_str(text)
        .map_err(|e| OceError::new(format!("System One 响应不是 JSON: {e}"), "LlmError"))?;

    let answers = value.get("answers").and_then(Value::as_object);
    let mut out = JudgeOutcome {
        input_tokens: value
            .pointer("/usage/input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        ..Default::default()
    };

    for cand in batch {
        let key = format!("d{}", cand.ordinal);
        let p = answers
            .and_then(|a| a.get(&key))
            .and_then(|a| a.get("noul"))
            .and_then(Value::as_f64)
            // 越界或 NaN 一律视为未判定：概率必须落在 [0,1]，
            // 否则下游排序会把它当成合法信号用。
            .filter(|p| p.is_finite() && (0.0..=1.0).contains(p));
        match p {
            Some(p) => {
                out.probabilities.insert(cand.ordinal, p);
            }
            None => out.missing.push(cand.ordinal),
        }
    }
    Ok(out)
}

/// 按**字符**（非字节）截断，避免切坏多字节字符。
fn clip(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    s.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client(base: &str) -> SystemOneClient {
        SystemOneClient::new(SystemOneConfig {
            base_url: base.into(),
            api_key: "k".into(),
            model: "jev-latest".into(),
            instructions: None,
            doc_chars: 50,
            timeout_seconds: 5.0,
        })
        .expect("client")
    }

    #[test]
    fn base_url_normalization() {
        // 三种常见写法都必须落到同一个端点
        for raw in [
            "http://h:8905",
            "http://h:8905/",
            "http://h:8905/v1",
            "http://h:8905/v1/",
            "http://h:8905/v1/systemone",
        ] {
            assert_eq!(
                SystemOneConfig::normalize_base(raw),
                "http://h:8905/v1",
                "raw={raw}"
            );
        }
    }

    #[test]
    fn request_shape_matches_wire_format() {
        let c = client("http://h:8905");
        let batch = vec![
            JudgeCandidate {
                ordinal: 0,
                text: "fn rotate_wal() {}".into(),
            },
            JudgeCandidate {
                ordinal: 7,
                text: "banana bread".into(),
            },
        ];
        let body = c.build_request("how to rotate wal", &batch);

        assert_eq!(body["state"], "how to rotate wal");
        assert_eq!(body["model"], "jev-latest");
        // 每候选一个 question，键名沿用 ordinal
        let q = body["questions"].as_object().unwrap();
        assert_eq!(q.len(), 2);
        assert!(q.contains_key("d0") && q.contains_key("d7"));
        // 关键：文档在各自的 instructions 里，不在共享 state 里
        assert_eq!(q["d0"]["type"], "noul");
        assert_eq!(q["d0"]["instructions"]["document"], "fn rotate_wal() {}");
        assert_eq!(q["d7"]["instructions"]["document"], "banana bread");
        // question 文本指向 `document`
        assert!(
            q["d0"]["instructions"]["question"]
                .as_str()
                .unwrap()
                .contains("`document`")
        );
        // state 里不得混入候选正文
        assert!(!body["state"].as_str().unwrap().contains("banana"));
    }

    #[test]
    fn custom_instructions_are_used_and_clipped() {
        let mut c = client("http://h:8905");
        c.cfg.instructions = Some("x".repeat(MAX_INSTRUCTIONS_CHARS + 500));
        let body = c.build_request("q", &[JudgeCandidate { ordinal: 0, text: "d".into() }]);
        let instr = body["questions"]["d0"]["instructions"]["question"]
            .as_str()
            .unwrap();
        assert_eq!(instr.chars().count(), MAX_INSTRUCTIONS_CHARS);
    }

    #[test]
    fn doc_text_is_clipped_by_chars_not_bytes() {
        let c = client("http://h:8905"); // doc_chars = 50
        let body = c.build_request(
            "q",
            &[JudgeCandidate {
                ordinal: 0,
                text: "中".repeat(200),
            }],
        );
        let doc = body["questions"]["d0"]["instructions"]["document"]
            .as_str()
            .unwrap();
        assert_eq!(doc.chars().count(), 50);
        // 没切坏多字节字符
        assert!(doc.chars().all(|ch| ch == '中'));
    }

    #[test]
    fn parses_probabilities_and_missing() {
        let batch = vec![
            JudgeCandidate { ordinal: 0, text: "a".into() },
            JudgeCandidate { ordinal: 1, text: "b".into() },
            JudgeCandidate { ordinal: 2, text: "c".into() },
        ];
        let body = r#"{"model":"d3-nano-q8",
            "answers":{"d0":{"type":"noul","noul":0.894},
                       "d1":{"type":"noul","noul":0.0003}},
            "usage":{"input_tokens":387}}"#;
        let out = parse_response(body, &batch).unwrap();
        assert_eq!(out.probabilities.get(&0), Some(&0.894));
        assert_eq!(out.probabilities.get(&1), Some(&0.0003));
        // d2 服务端没答 → 记 missing，不编造概率
        assert_eq!(out.missing, vec![2]);
        assert_eq!(out.input_tokens, 387);
        assert!(!out.complete(3));
    }

    #[test]
    fn rejects_out_of_range_and_non_numeric() {
        let batch = vec![
            JudgeCandidate { ordinal: 0, text: "a".into() },
            JudgeCandidate { ordinal: 1, text: "b".into() },
            JudgeCandidate { ordinal: 2, text: "c".into() },
        ];
        let body = r#"{"answers":{
            "d0":{"noul":1.7},
            "d1":{"noul":"high"},
            "d2":{"noul":0.5}}}"#;
        let out = parse_response(body, &batch).unwrap();
        // 越界与非数字都不能当成合法信号
        assert_eq!(out.missing, vec![0, 1]);
        assert_eq!(out.probabilities.get(&2), Some(&0.5));
    }

    #[test]
    fn missing_answers_key_is_not_an_error() {
        let batch = vec![JudgeCandidate { ordinal: 0, text: "a".into() }];
        let out = parse_response(r#"{"model":"m"}"#, &batch).unwrap();
        assert_eq!(out.missing, vec![0]);
        assert!(out.probabilities.is_empty());
    }

    #[test]
    fn invalid_json_is_an_error() {
        let batch = vec![JudgeCandidate { ordinal: 0, text: "a".into() }];
        assert!(parse_response("<html>502</html>", &batch).is_err());
    }

    #[test]
    fn order_mapping_survives_reordered_response() {
        // 服务端乱序返回也不能错配：按 ordinal 建键
        let batch = vec![
            JudgeCandidate { ordinal: 3, text: "a".into() },
            JudgeCandidate { ordinal: 9, text: "b".into() },
        ];
        let body = r#"{"answers":{"d9":{"noul":0.1},"d3":{"noul":0.9}}}"#;
        let out = parse_response(body, &batch).unwrap();
        assert_eq!(out.probabilities.get(&3), Some(&0.9));
        assert_eq!(out.probabilities.get(&9), Some(&0.1));
    }
}
