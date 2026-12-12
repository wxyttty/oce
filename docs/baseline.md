# 基线采集（部署确认后执行）

服务器已确认：PostgreSQL 19.0、pgvector 1.0.0、`/health` OK、管理面板正常。

## 口径

| 项 | 固定值 |
|---|---|
| 数据集 | `flask-retrieval-benchmark.jsonl`、`cc-switch-retrieval-benchmark.jsonl`（各 100 题） |
| 仓库 | flask `22d92470`（3.1.3）、cc-switch `40cac1a6`（metadata.json 锁定） |
| 指标 | Top-1、nDCG@10、总分；每题延迟；上传耗时 |
| 索引 | blob 数、chunk 数、向量表体积、索引体积 |
| 服务身份 | `oce version` + git commit |

`--config-label` 固定为 `baseline-pg19-pgvector1.0`；后续改动沿用同一 label 才能比较。

## 执行

```bash
cd /vol2/1000/oce
./scripts/capture-baseline.sh http://127.0.0.1:8986 <API_KEY> <ADMIN_API_KEY>
```

首次运行**不加** `--reuse-index`，让脚本全量上传并等嵌入完成。产物落 `bench/runs/baseline-<时间戳>/`：

- `flask.md` / `flask.json`
- `cc-switch.md` / `cc-switch.json`
- `version.json`、`storage.json`、`index-inventory.json`、`queue.json`
- `service-repo.txt`、`benchmark-repo.txt`

## 记录基线时要一并写下

- `.env` 里 `EMBED_MODEL` / `EMBED_DIMENSIONS` / `PGVECTOR_LEXICAL` / `RERANK_ENABLED` / `LLM_RERANK_ENABLED` 的实际值。
- 嵌入服务是远程 API 还是本地；远程 API 的耗时含网络往返，p95 不能与本地推理直接比。
- 上传阶段耗时与查询阶段耗时分开记录。

## 不要做的事

- 不要在同一批里同时改多个参数，否则分差无法归因。
- 不要把 `--reuse-index` 用在首次上传上。
- 不要在基线里混入 `--no-lock-check` 的漂移仓库。
