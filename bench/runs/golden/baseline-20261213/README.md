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
## csp 对比（同题同仓库，2026-12-13）

csp 0.1.16，本地 `csp index --content all` 预建索引，`--top-k 10`；
文件序列去重后用同一 `score_query` 打分（Top-1 + nDCG@10）。

| 基准 | OCE 总分 | csp 总分 | OCE Top-1 | csp Top-1 | OCE nDCG | csp nDCG | OCE p50 | csp p50 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| flask | 164.78 / 200（82.4%） | 77.96 / 200（39.0%） | 78% | 30% | 0.868 | 0.480 | 0.73s | 59ms |
| cc-switch | 148.92 / 200（74.5%） | 24.46 / 200（12.2%） | 69% | 9% | 0.799 | 0.155 | 1.81s | 131ms |

csp 在 10 个类别上全部低于 OCE。

**口径说明**：这两份基准是中文查询。csp 使用本地静态英文代码模型（blink-code-16M），
中文语义天然弱；其公开 0.85 NDCG 是英文语料（1,251 查询 / 63 仓库）。英文探针
（"Where is the Flask application class defined?"）csp Top-1 命中 `src/flask/app.py`，
说明差距主要来自语言与嵌入能力，不是检索管线故障。

复现：

```bash
csp index <repo> -o /tmp/csp-idx --content all
python3 scripts/bench-csp.py --benchmark-dir ../oce-benchmark \
  --repo-root ../oce-benchmark/repos/flask \
  --queries ../oce-benchmark/benchmarks/flask-retrieval-benchmark.jsonl \
  --index /tmp/csp-idx --output out.md --json-output out.json
```
## 实验记录

| 实验 | 变量 | flask 总分 | Top-1 | nDCG | 结论 |
|---|---|---:|---:|---:|---|
| 基线 | 默认值 | 164.78 | 78% | 0.868 | — |
| 边际覆盖 | `RETRIEVAL_MARGINAL_COVERAGE_ENABLED=true` | 162.92 | 78% | 0.849 | 回退：net -1.86 |
| 文件描述 | `RETRIEVAL_FILE_DESC_ENABLED=true` | 162.95 | 77% | 0.859 | 回退：net -1.83，file_exact 无变化 |
| 图扩展（全局） | `RETRIEVAL_GRAPH_EXPANSION_ENABLED=true` | cc 145.97 | 67% | 0.790 | 回退：call_chain +2.04 但 api_usage -3.17 |
| 图扩展（门控 v2） | 全局开 + `0636a71` 结构门控 | cc 150.95、flask 161.83 | cc 70%、flask 76% | cc 0.809、flask 0.858 | 不采纳：cc +2.03 但 flask -2.95，合计 -0.92 |

边际覆盖单开的分项变化：`architecture_understanding` +1.04、`cross_language` +1.12，
但 `configuration_lookup` -3.03（Top-1 8→6）、`file_exact_match` -0.5，净负。
结论：默认关闭保持；若要利用它对 cross_language 的正收益，需要按意图/类别限定范围，
而不是全局打开。
### 结构性不可达题（flask file_exact_match）

`file_exact_match` 10 题里有 2 题在当前索引规则下不可能命中：

- Q57 `uv.lock`：`source_filter.rs` 把 `.lock` 后缀列为忽略，blob 被标为 ignored，
  不产生 chunk，也不进路径索引。
- Q56 `src/flask/py.typed`：空文件，没有 chunk；路径索引只含路径 token，
  无法把 `py.typed` 关联到「PEP 561 类型标记」。

因此该类别实际可达上限是 8/10，基线 5/10。剩余可改进项是 Q01 `pyproject.toml`、
Q02 `src/flask/__init__.py`、Q52 `LICENSE.txt`。
### 图扩展门控 v2 分析

分类器只要求「符号 + 动词」就把单点定位题判成 `CallChain`，图扩展随即引入
同符号其它定义。加结构门控（`调用链`/`完整流程`/`前后端`/`从 UI 触发`/`调用关系`）
后，cc-switch 的误伤消失，`call_chain` 由 13.26 升到 15.42（Q44 0.11→0.86）。

但 flask 侧出现对称反例：`call_chain` 19.45→18.11、`configuration_lookup` 16.92→15.55，
损失分散在 Q04/Q27/Q33/Q37/Q38/Q93 六题。

结论：图扩展对多文件调用链题的实际收益不稳定，收益集中在单仓库少数题，
损失分散在两仓库。当前默认保持关闭（`RETRIEVAL_GRAPH_EXPANSION_ENABLED=false`）。
门控代码保留——它修正了分类器过宽导致的误触发，是后续再评估的正确起点。
## 第二轮：符号索引与重排取舍（2026-12-13）

### 最终配置

| 项 | 值 |
|---|---|
| 召回 | `RETRIEVAL_DEFAULT_TOP_K` 默认 120 |
| rerank | 关闭（`RERANK_ENABLED=false`） |
| 意图分类 | 启发式（`RETRIEVAL_INTENT_BACKEND=heuristic`） |
| coherence | `RETRIEVAL_FILE_COHERENCE_WEIGHT=0.3` |
| 嵌入批量 | 24（硬上限，见 AGENTS.md） |

### 结果

| 基准 | 基线 | 本轮 | 变化 |
|---|---:|---:|---:|
| cc-switch | 151.42 | **154.04** | +2.62 |
| flask | 164.78 | 162.16 | −2.62 |
| 合计 | 316.20 | 316.20 | 0 |

cc-switch 分项（相对 control2）：`call_chain` 11.61→16.54（+4.93）、
`file_exact_match` 14.89→16.63（+1.74）、`cross_language` 15.86→17.06（+1.20）；
`architecture` 16.93→14.06（−2.87）、`configuration_lookup` 15.76→14.52（−1.24）。

flask 分项（相对 golden）：`call_chain` 19.45→16.97（−2.48）、
`configuration_lookup` 16.92→15.55（−1.37）、`architecture` 15.69→16.92（+1.23）。

明细：`round2-cc-switch.json`、`round2-flask.json`；
`round2-cc-switch-prekind.json` 是仅修精确合并、未做 kind 区分时的中间态（148.73）。

### 保留的改动

| 改动 | 证据 | 结论 |
|---|---|---|
| `SymbolExtractor` 收录 `invoke("x")` 调用点 | exact recall 从 1 条变 2 条（misc.rs + settings.ts） | 保留 |
| 精确分与语义分重叠取 max（`absorb_exact_hits`） | P1 探针 0→0.631，与裸符号查询一致 | 保留 |
| 定义/调用点按意图加权（`symbol_kind`，0.6） | cc `call_chain` +4.93、`api_usage` 8.47→13.94 | 保留，净零 |
| rerank 输入深度与召回解耦、批量并发、blend | 8B 重排两侧皆未净正 | 保留代码，默认关闭 |

### 未采纳

| 实验 | 结果 |
|---|---|
| 24 召回 + 8B 重排 | cc −12.44、flask −1.20 |
| 重排 blend 1.5 / 路径链路补 boost / 符号题跳过重排 | 138.10 / 137.96 / 136.93，均劣于 151.42 |
| System One（d3-nano-q8）意图分类 | 200 题 invalid=0、p50 273ms，但标签偏差大，用户否决 |
| 全局图扩展 / 边际覆盖 / 文件描述 | 分别 −2.95 / −1.86 / −1.83 |

### 已知上限

- flask `file_exact_match` 实际可达 8/10：`uv.lock` 被 `.lock` 后缀忽略、`py.typed` 为空文件。
- `coherence` 只对语义链路成立；路径增强链路的分数是文件级路径分与 chunk 分的混合，
  加 `boosting` 会把 `architecture` 从 16.93 压到 12.65（已回退）。

### 待办

- `wait_for_embedding_complete` 在“blob 停在 pending 且无 worker”时会空转到 1 小时超时，
  已改为 120 秒无进度即失败并给出原因。
