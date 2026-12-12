# 基线 2026-12-13

部署：PostgreSQL 19.0 + pgvector 1.0.0（`pgvector/pgvector:1.0.0-pg19`），
服务镜像基于 commit `f1e7b8b`，索引后端 `VECTOR_BACKEND=pgvector`。

## 配置

| 项 | 值 |
|---|---|
| 嵌入模型 | `qwen3-embedding-8b`，`dimensions=1024` |
| 意图分类 | `RETRIEVAL_INTENT_CLASSIFICATION_ENABLED=false`（启发式） |
| LLM 重排 | `LLM_RERANK_ENABLED=false` |
| API 重排 | `RERANK_ENABLED=false` |
| 词法路 | `PGVECTOR_LEXICAL` 未设置（默认 gated） |
| 其余检索参数 | 服务默认值 |

## 结果

| 基准 | 仓库 commit | Top-1 | Mean nDCG@10 | 总分 | 查询 p50 / p90 |
|---|---|---:|---:|---:|---:|
| flask | `22d92470`（3.1.3） | 78 / 100 | 0.868 | 164.78 / 200（82.4%） | 0.73s / 0.80s |
| cc-switch | `40cac1a6`（v3.19.2-43） | 69 / 100 | 0.799 | 148.92 / 200（74.5%） | 1.81s / 2.00s |

索引规模：flask 230 blobs，cc-switch 1031 blobs；两轮上传均 0 失败。

## 分类明细

| 类别 | flask Top-1 | flask nDCG | cc-switch Top-1 | cc-switch nDCG |
|---|---:|---:|---:|---:|
| api_usage | 8 / 10 | 0.913 | 5 / 10 | 0.756 |
| architecture_understanding | 7 / 10 | 0.869 | 6 / 10 | 0.815 |
| call_chain | 10 / 10 | 0.945 | 7 / 10 | 0.626 |
| component_location | 9 / 10 | 0.918 | 8 / 10 | 0.882 |
| configuration_lookup | 8 / 10 | 0.892 | 6 / 10 | 0.852 |
| cross_language | 4 / 10 | 0.707 | 9 / 10 | 0.751 |
| error_handling | 9 / 10 | 0.922 | 5 / 10 | 0.737 |
| file_exact_match | 5 / 10 | 0.613 | 8 / 10 | 0.863 |
| semantic_feature | 9 / 10 | 0.935 | 6 / 10 | 0.776 |
| symbol_location | 9 / 10 | 0.963 | 9 / 10 | 0.934 |

## 已知短板

- flask `file_exact_match` 5/10、`cross_language` 4/10。
- cc-switch `call_chain` 7/10（nDCG 0.626）、`api_usage` 5/10、`error_handling` 5/10。
- 两份基准都没有无效行号（`invalidLinesTotal=0`）。

## 复现

```bash
cd /Users/wxy/code/codesearch/example/oce-benchmark
API_KEY=... uv run python scripts/run_retrieval_eval.py \
  --base-url http://192.168.8.180:8986 \
  --repo-root repos/flask \
  --queries benchmarks/flask-retrieval-benchmark.jsonl \
  --output out.md --json-output out.json \
  --config-label baseline-pg19-pgvector1.0 --reuse-index
```

首次上传去掉 `--reuse-index`。
