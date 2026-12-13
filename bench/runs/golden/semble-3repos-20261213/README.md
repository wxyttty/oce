# OCE vs csp on semble annotated queries (3-repo sample)

口径：csp-bench 原样（semble@22a6c4c 标注、pinned commit、primary+secondary、行区间重叠、NDCG@10）。
OCE 侧由 `scripts/bench-semble.py` 产生，指标逐字对齐 `csp-bench/src/metrics.rs`。

| Repo | Queries | OCE NDCG@10 | csp NDCG@10 |
|---|---:|---:|---:|
| axum | 20 | 0.8280 | 0.826 |
| flask | 21 | 0.8891 | 0.890 |
| httpx | 21 | 0.9531 | 0.887 |
| **mean over repos** | 62 | **0.8901** | **0.8677** |

- OCE 配置：`qwen3-embedding-8b` 1024 维，启发式意图，两个 reranker 关闭。
- csp：0.1.16，`variant=default`（blink-code-16M-int8 + BM25 + Shimmer）。
- 查询延迟：OCE p50 ≈ 680ms；csp 索引 18–58ms，查询未在 csp-bench 报告里计时。
- 这 62 题只是 3 个仓库的样本，不能外推成 csp 全量 0.8500 的对比；
  全量需要 63 个 pinned 仓库。
## 第三轮：独立样本（fastapi / express / gin，60 题）

未参与中文基准调参的三个仓库，csp-bench 原口径（primary+secondary、行区间、NDCG@10）。

| Repo | 语言 | OCE | csp |
|---|---|---:|---:|
| fastapi | Python | 0.8264 | 0.7484 |
| express | JavaScript | 0.9083 | 0.8869 |
| gin | Go | 0.7671 | 0.9088 |
| **mean over repos** | | **0.8339** | **0.8480** |

按类别：architecture 0.783 / 0.806、semantic 0.821 / 0.811、symbol 0.962 / **1.000**。

结论：优势按语言分布——OCE 在 Python +0.078、JS +0.021；csp 在 Go +0.142。
无稳定胜者。OCE 的短板是 Go 的 semantic 类（0.713），失败题集中在 HTTP 中间件/
辅助函数的「功能描述→实现位置」映射；csp 的 BM25 对 Go 声明式语法匹配更直接。
## 第四轮：gin 专项（quota + 选择器顺序）

改动：RETRIEVAL_SOURCE_QUOTA=60（融合池为测试/文档预留席位），以及配额开启时选择器覆盖 pass 优先实现文件。

| Repo | 改动前 | 改动后 | csp |
|---|---:|---:|---:|
| gin | 0.7671 | 0.8202 | 0.9088 |
| fastapi | 0.8264 | 0.8264 | 0.7484 |
| express | 0.9083 | 0.9083 | 0.8869 |

gin 的提升来自三处修复的叠加：quota 分配（池内测试文件占 50-76%，实现文件被 fuse 截断挤出）、单路召回时 quota 也生效（单句查询只产生一路召回）、选择器覆盖 pass 优先实现文件（实现 chunk 排 76-117 名，按池序遍历被前 10 个不同路径占满席位）。

以下为观测，未做归因：

- 离线 cosine：joinPaths 0.4163 已是 10 候选里最高，全库排 110。
- trgm 词法路：目标 chunk word_similarity 0.11-0.15，阈值 0.3 不过线，命中数为 0——trgm 是为中文设计的，对英文 semantic 查询无效。
- 池内名次（一次查询）：主目标 json.go:24 排第 3，次目标 default_validator.go 排 95/96——只覆盖一次查询。

观测（未做归因）：离线 cosine 只覆盖 10 个片段，joinPaths 0.4163 是其中最高但推不出全库名次；diag-embed.py 默认
EMBED_QUERY_INSTRUCTION 为空，而服务端对 Qwen3 有非空默认指令，诊断与生产输入可能不同。
trgm 的 <% 用的是 word_similarity_threshold（默认 0.6），只证明一个查询返回零条。
这些都不足以宣称「剩余 0.089 全是 embedding 能力差距」。
## 第五轮：starlette / zod / cobra（61 查询，OCE vs csp 同轮）

| Repo | 语言 | OCE | csp | 差 |
|---|---|---:|---:|---:|
| starlette | python | 0.9257 | 0.9222 | +0.004 |
| zod | typescript | 0.7589 | 0.7296 | +0.029 |
| cobra | go | 0.9347 | 0.9406 | -0.006 |

repo-mean：OCE 0.8731 vs csp 0.8641（+0.009）。

观测（未归因）：OCE 的优势集中在 zod——最大仓库（277 blobs / 3576 chunks）
且是 TypeScript；cobra（go）基本打平略低，与前几轮「csp 强在 Go」一致。
zod 的 OCE 优势是否来自大仓库稀释了测试文件占比（quota 受益），未验证。
### zod 弱题性质（探针原文核对）

3 道失败门的实际返回（scripts/probe-zod.py）：

| 查询 | 注解目标 | 实际名次 | nDCG |
|---|---|---:|---:|
| how ZodType base class parses and validates input values | v4/core/schemas.ts（bare path） | 4 | 0.43 |
| core public API functions for building schemas | v4/core/api.ts | 未进前 10 | 0.00 |
| v3 compatibility error types and ZodError | v3/errors.ts（13 行） | 7 | 0.33 |

观测：

- 第 1 题前三位含 v4/classic/schemas.ts:156，内容正是 `export const ZodType = core.$constructor(...)`
  及其 parse/safeParse 实现——比注解的整文件更直接回答「ZodType 如何解析校验」。
- 第 2 题返回全是 JSON Schema 相关文件（json-schema-processors / to-json-schema / json-schema-generator），
  「building schemas」被语义匹配为 JSON Schema 生成。
- 第 3 题前几位是 v3/ZodError.ts，而查询字面就含 ZodError；注解目标 v3/errors.ts 只有 13 行。

未做归因：这与 gin 的 file 级注解 vs chunk 级检索粒度差同源，但只有 3 题，且注解目标本身是否
「最佳语义答案」属于标注判断而非检索缺陷。三题全对的上限约 +0.062。
