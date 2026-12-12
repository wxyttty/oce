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
