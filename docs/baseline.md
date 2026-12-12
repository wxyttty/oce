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

## 执行位置

评测脚本需要在**有基准仓库的机器**上跑：它读取本地仓库内容计算 blob，再上传到服务端。
服务器上只有服务本体，没有 `oce-benchmark/repos/{flask,cc-switch}`。

所以从你的开发机发起，指向服务器地址：

```bash
# 1. 冒烟：10 题（每类 1 题），只验证链路，不打分
export API_KEY=<测试 key>
./scripts/smoke-baseline.sh http://192.168.8.180:8986

# 2. 确认无误后跑完整基线（各 100 题，首次全量上传）
./scripts/capture-baseline.sh http://192.168.8.180:8986 <API_KEY> <ADMIN_API_KEY>
```

基准仓库必须固定在 metadata.json 的 commit：
flask `22d92470`、cc-switch `40cac1a6`。脚本会用 `--no-lock-check` 之外的方式校验，
仓库漂移时会报错。

首次运行**不加** `--reuse-index`，让脚本全量上传并等嵌入完成。产物落 `bench/runs/baseline-<时间戳>/`：

- `flask.md` / `flask.json`
- `cc-switch.md` / `cc-switch.json`
- `version.json`、`storage.json`、`index-inventory.json`、`queue.json`
- `service-repo.txt`、`benchmark-repo.txt`

## 记录基线时要一并写下

- `.env` 里 `EMBED_MODEL` / `EMBED_DIMENSIONS` / `PGVECTOR_LEXICAL` / `RERANK_ENABLED` / `LLM_RERANK_ENABLED` 的实际值。
- 嵌入服务是远程 API 还是本地；远程 API 的耗时含网络往返，p95 不能与本地推理直接比。
- 上传阶段耗时与查询阶段耗时分开记录。

## 首次基线结果（2026-12-13）

| 基准 | Top-1 | Mean nDCG@10 | 总分 |
|---|---:|---:|---:|
| flask | 78 / 100 | 0.868 | 164.78 / 200（82.4%） |
| cc-switch | 69 / 100 | 0.799 | 148.92 / 200（74.5%） |

完整报告与分类明细见 [`bench/runs/golden/baseline-20261213/`](../bench/runs/golden/baseline-20261213/README.md)。

采集时关闭了 LLM 意图分类：`RETRIEVAL_INTENT_CLASSIFICATION_ENABLED=false`。开启它会为每条查询增加一次 LLM 往返，供应商抖动时单条请求可能挂到评测超时（实测 Q89 卡住，服务器 CPU 仅 0.6%，日志停在 `LLM request`）。

## 不要做的事

- 不要在同一批里同时改多个参数，否则分差无法归因。
- 不要把 `--reuse-index` 用在首次上传上。
- 不要在基线里混入 `--no-lock-check` 的漂移仓库。
