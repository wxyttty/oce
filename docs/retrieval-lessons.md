# 检索调优经验记录

记录五轮调优的结论、证据与教训，避免重复踩坑。

## 嵌入模型

- 当前：Qwen3-Embedding-8B，1024 维。
- MTEB-Code 榜单（2026-03）：Qwen3-8B 80.69，榜首 papr-embed-code-1-4b 81.13（开放度 16%），F2LLM-v2-14B 80.75（开放度 58%）。
- 差距 0.06–0.44 分，部署成本翻倍（14B vs 8B），8845HS 核显跑不动。
- 结论：当前保留 Qwen3-8B，未验证存在符合部署约束的更优替代。

## 检索管线

### 已采纳

| 改动 | 证据 | 净效果 |
|---|---|---|
| 符号索引收录 invoke() 调用点 | exact recall 从 1 条变 2 条 | cc +4.93 / flask −2.48 |
| absorb_exact_hits 同 key 取 max | P1 探针 0→0.631 | 保留 |
| kind 加权（definition/call 按意图 ×0.6） | cc call_chain +4.93 | 净零 |
| coherence 0.3 | cc +2.50 | 保留 |

### 未采纳

| 实验 | 结果 |
|---|---|
| 8B 重排（RETRIEVAL_RERANK_INPUT_K） | cc −12.44、flask −1.20，两侧净负 |
| 重排 blend 1.5 | 138.10 vs 138.98，无改善 |
| 路径链路补 boost | architecture 16.93→12.65，已回退 |
| 符号题跳过重排 | 136.93，劣于 151.42 |
| 全局图扩展 | 净负 |
| 边际覆盖 | −1.86 |
| 文件描述 | −1.83 |
| System One（d3-nano-q8）意图分类 | invalid=0、p50 273ms，但标签偏差大，用户否决 |
| pg_trgm 词法 | 中文 +0.12 / gin 无变化（目标 chunk 相似度 0.11-0.15，低于阈值 0.6，命中 0） |
| kind 收紧（CallChain 不压 call） | flask 无变化 |

### 不同批次的观测结果

| 基准 | 基线 | 当前 | 变化 |
|---|---:|---:|---:|
| cc-switch | 151.42 | 154.16 | +2.74 |
| flask | 164.78 | 162.02 | −2.76 |
| 合计 | 316.20 | 316.18 | −0.02 |

对照组不是同一轮冻结配置（cc 来自 control2，flask 来自早期 golden），只能写观测结果，不能写收益归因或证明调优已收敛。

## 与 csp 对比

| 样本 | OCE | csp | 胜者 |
|---|---:|---:|---|
| 第一轮（axum/flask/httpx，62 题） | 0.8901 | 0.8677 | OCE +0.022 |
| 第三轮（fastapi/express/gin，60 题） | 0.8339 | 0.8480 | csp +0.014 |
| 第四轮（gin 专项，quota） | 0.7671→0.8202 | 0.9088 | csp 仍胜 |
| 第五轮（starlette/zod/cobra，61 题） | 0.8731 | 0.8641 | OCE +0.009 |

- 无稳定胜者，优势按语言分布：OCE 在 Python/JS 强，csp 在 Go 强。
- OCE 短板：Go semantic 类 0.713，失败集中在 HTTP 中间件/辅助函数的「功能描述→实现位置」映射。
- csp 的 BM25 对 Go 声明式语法（func/type/包名）匹配更直接。

## 教训

1. **rerank 不能救召回不到的东西**：8B 重排把 120 条全部送去排是浪费；尾部候选重排后仍保留融合分（~0.01），与重排分（0–1）不可比，实际等于被淘汰。
2. **boost 必须在排序之前**：加在 apply_source_priority 之后只改分数不改顺序，测得的 +1.37 是空操作。
3. **路径增强链路曾缺 boosting、blend、exact 召回**：search_with_path_boost 曾不含这些机制，含路径关键词的查询走这条链路，主链路的修复对它们无效。`49af724` 加入 blend，`4aede05` 加入 exact；当前两条链路已统一。
4. **merge_exact_hits 的 filter 是 bug**：同一 chunk 同时被语义低分召回时，精确高分被整个丢弃；改为 absorb 取 max。
5. **定义 vs 调用点**：「X 在哪个组件里被调用」要调用方，「X 在哪里定义」要定义文件；精确索引同时收了两者，需要按意图加权。
6. **嵌入批量铁律**：单次请求 ≤ 24 条，按请求量计费，配置写错就是真实账单。
7. **先确认二进制版本再判读日志**：多次把「没部署」误判成「改错了地方」。
8. **对照组必须同轮冻结**：不同批次的分项差不足以证明归因。
9. **单路召回时 fuse 提前返回**：单句查询只产生一路召回，fuse 直接返回原列表，quota/融合逻辑被完全绕过。gin 三道失败题都是单句英文查询，quota 第一次部署无效果就是这个原因。
10. **配额给席位不给名次**：实现 chunk 进了池（76-117 名）但选择器按池序遍历，前 10 个不同路径占满席位后永远轮不到。需要同时改遍历顺序。
11. **trgm 的阈值是 word_similarity_threshold（默认 0.6）不是 similarity_threshold（0.3）**：<% 用前者。实测目标 chunk 相似度 0.11-0.15 全不过线、命中 0。这只证明「这个查询在默认阈值下零命中」，不能推出「trgm 对英文普遍无效」——未测过降阈值后的行为。
12. **诊断日志要先确认代码路径被执行**：多次把「没部署」「单路绕过」「quota 没生效」误判成「改错了地方」。先加一条本次改动才有的日志行，确认路径执行，再看分数。
13. **不是所有低分都是检索缺陷**：semble 的注解目标是文件或行区间，可能是「该文件整体相关」而非「最佳语义答案」。zod 三题中两题的前排结果是更贴查询的实现（classic/schemas.ts:156 的 ZodType 定义、查询字面含 ZodError 时的 v3/ZodError.ts）。对这类题调排序等于拟合标注偏好。
14. **增量索引的正确性靠位置而非内容级标记**：chunks.embedded 按 content_hash 共享，向量按 blob+行区间存。核对覆盖必须按位置身份（chunk_id）比较集合差，数量相等不能证明覆盖。
15. **GC 必须排除仍被有效工作集引用的 blob**：chain_members.blob_name 没有外键，只按 last_seen 筛会误删仍被未过期链引用的数据。
16. **HNSW 在实测样本中未被选中**（不是「永远不可用」）：OCE 检索都带 `blob_name = ANY(...)`。19373 行规模下，测过的 scope 规模（1/30/全部 blob）planner 均选 Bitmap/Seq Scan + Sort（scope=30 时 0.73ms，全库 66ms）；两个 HNSW 索引 `idx_scan`=0、占 164MB；强制 `enable_seqscan=off` 且无 scope 时才走 HNSW（16.8ms vs 顺序扫描 56ms）。据此删除索引与 `tune_hnsw`/`ef_search`/`iterative_scan`。
    限定：pgvector 支持 ANN 后过滤，走哪条路径取决于 planner 成本估算；本结论只覆盖这些样本，不证明所有生产查询永远如此。若将来出现可复现的范围检索瓶颈，需重新评估（分区、partial index、halfvec），而不是断言 HNSW 无用。
17. **验证索引是否被用要看 `pg_stat_user_indexes.idx_scan` 加统计窗口**：先查 `pg_stat_database.stats_reset` 判断计数是否可信。注意 `stats_reset IS NULL` 不能保证某个索引从建库至今从未重建或计数未被单独重置，只是弱证据。只看 EXPLAIN 不够——查询形态必须与生产一致（带 scope、参数化 `$1::vector`），用子查询当查询向量时 planner 无法据此选索引，结论可能完全相反。
18. **OR 词法的实验范围有限，归档须区分「决定不做」与「实验否定」**：probe-lexical-or.sql 查的是整个 `chunk_vectors`（未限定工作集），三条查询得到 AND 命中 0/2/0、OR 命中 5332/7165/6971，其中一条的前十主要是 docs/doc.md、CHANGELOG.md、README.md。观察到的是「全库 + 未去常见词 + ts_rank（无 IDF）时会引入大量文档命中」；`simple` 分词不做词干化、保留 and/for 也是因素。**这些不足以证明 OR 在限定工作集内无独立价值**。决定不做是产品取舍（收益上限低、需引入 pg_search 才可能真正解决），不是实验否定。
19. **HyDE 在池内有局部改善，但按生产形态融合后收益不可用**：9 题池内重排，单用 HyDE 4 改善 / 4 持平 / 1 变差；与原查询 RRF 融合后 3 改善 / 4 持平 / 2 变差，其中「前端如何调用 add_provider」从第 4 掉到第 9。原因：RRF 的 k=60 让名次权重几乎扁平，两路一致的候选击败单路很强的候选。成本上每题多 1 次 LLM（实测 1.7–5.2s）+ 1 次嵌入，而当前查询总延迟 0.4–1.1s，等于 2–6 倍。另外生成的假设代码常含虚构路径（src/providers/mod.rs、tests/client_test.py）和错误 API（编造的 before_request_exception）。结论：不采纳，不进入提示词调参。
20. **跨来源分数竞争不是缺陷，条件 exact 优先会更差**：10 题回放（cc-switch/flask 含标识符题）显示，把非符号题的 exact 命中改为「只贡献名次分、不贡献分数」会让 useSettings(api_usage) 从 rank1 掉到 rank2、before_request(call_chain) 从 rank1 掉到 rank4，且不改善任何题。保持 absorb_exact_hits 的 max 合并。
21. **工作集级真 BM25 的融合上限只有 +2~3 题，不值得实现**：离线实验（scripts/exp-offline-bm25*.py，按 BCE lexical.go 实现 k1=1.2/b=0.75、identifier 拆分、≥7 字符词发 6 字符前缀项、真 IDF）。以 Top-10 对 Top-10 比较：cc-switch 仅 dense 命中 47 / 仅 bm25 命中 2 / 都没命中 4，dense 94.0% vs bm25 49.0%，并集 96.0%；flask 仅 dense 28 / 仅 bm25 3，dense 93.0% vs bm25 68.0%，并集 96.0%。BM25 相对 dense 只多带 2~3 题，扣除融合后被选择器挤掉的损失后增量接近零。此前把「dense Top-1 vs bm25 Top-10」比出 23/40 是基准不一致导致的虚高。
22. **EXPLAIN 探针的三种常见失效形态**：自检索（查询向量来自被检行自身，scope 只含该行，必然 100%）、子查询当参数（planner 视为 InitPlan，选不了索引）、`EXECUTE` 传子查询（PG 直接报错）。有效做法是 psql 变量注入常量 + PREPARE。
