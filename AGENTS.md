# AGENTS.md

面向 AI 编码代理的项目约束。用户文档见 `README.md` 与 `rust/README.md`。

## 项目

OpenContextEngine（`oce`）是 ACE 兼容的代码检索服务，仓库只保留 Rust 实现，且只支持服务模式。

- Rust workspace：`rust/crates/oce-core`（领域）、`oce-infra`（基础设施）、`oce-app`（应用）、`oce-server`（HTTP + CLI）。
- 元数据存 PostgreSQL 19 + pgvector 1.0.0（sqlx），任务队列用 Redis，向量后端为 `pgvector`（默认）或 TriviumDB 单文件。
- 检索主链路：dense + exact + path → source priority → LLM rerank → coverage select。
- 模型凭据集中在 `model_credentials` 表，按 kind + status=active + 最小 priority 解析；无匹配行时回落环境变量（`EMBED_*` / `RERANK_*` / `LLM_*`）。
- 运维面 `/admin/*` 使用独立 `ADMIN_API_KEY`（空则回落 `API_KEY`）。

已删除且不得重新引入：Python 实现、SQLite 元数据后端、TriviumDB 个人模式推导、静态/本地嵌入提供方、嵌入式 MCP、进程内队列。

依赖方向：`oce-core <- oce-infra <- oce-app <- oce-server`。`oce-infra` 实现 `oce-core` 协议，只能由组合根装配；API router 不编排业务流程。

admin/ 是管理面板源码（Vue 3 + Element Plus + Vite），构建产物由 oce-server 在 /admin/ui/ 同源托管；rust 端通过 OCE_ADMIN_UI_DIR 定位静态目录。改 UI 后执行 npm run build。

## 命令

```bash
cd rust
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

集成测试依赖：`docker compose -f docker-compose.dev.yml up -d`（PostgreSQL 25432 / Redis 26379）。

服务模式：

```bash
docker compose -f docker-compose.service.yml up -d postgres redis
./rust/target/release/oce init --data-dir ~/.oce/data
./rust/target/release/oce serve --data-dir ~/.oce/data
```

`oce serve` 只加载 `.env`；`DB_URL`、`REDIS_URL` 与 `EMBED_API_KEY`（或 `model_credentials`）必须可用。

管理面板：

```bash
cd admin && npm ci && npm run build
```

评测（外部仓 `../oce-benchmark`）：

```bash
cd ../oce-benchmark
uv sync
uv run python scripts/run_retrieval_eval.py --repo-root <repo> --queries benchmarks/<name>.jsonl --output results/<name>.md
```

评测脚本只调用 `/batch-upload`、`/find-missing`、`/agents/blob-status`、`/agents/codebase-retrieval` 等公开 HTTP 接口，不依赖本仓代码。

## 嵌入批量铁律

单次嵌入请求的文本数**必须 ≤ 24**。嵌入按请求量计费，批量越大账单越高，配置写错就是真实账单。

- 默认值 `EMBED_MAX_BATCH_SIZE=24`，构造时超过 `EMBED_HARD_MAX_BATCH`（24）直接拒绝。
- 任何索引、重建、评测流程都不得提高该上限来"加速"。
- 需要更快就提高吞吐到并发（`EMBED_MAX_CONCURRENCY`），不要放宽批量。

## 代码约束

- 依赖管理只用 Cargo；新增依赖先加到 `rust/Cargo.toml` 的 `[workspace.dependencies]`。
- 时间戳使用 `chrono::Utc`。
- 禁止新增 `__all__` 一类的导出清单；直接 `pub use` 具体符号。
- 领域模型使用普通 struct，配置与 HTTP DTO 使用 `serde`。
- Repository、SearchStore、Embedder、Reranker 使用 trait。
- 新业务编排进入 `oce-app/`，axum router 只处理 DTO、鉴权和异常映射。
- 数据面用 `verify_api_key`，运维面用 `verify_admin_key`；凭据明文只经 `model_credentials`，响应与日志只暴露末 4 位。
- 监控与指标为旁路且非阻塞：采集失败或字段缺失只跳过，不得影响检索主链路。
- 不保留未接入生产组合根的占位实现或迁移注释。
- 单文件职责单一；注释解释约束和原因，不复述代码。
- 保持 ACE API 字段与错误语义兼容。
- 临时密钥不得写入仓库、日志或评测报告。

## 运行环境

- Rust 1.85+。
- `docker-compose.service.yml` 提供服务模式依赖：PostgreSQL 19 + pgvector 1.0.0（镜像 `pgvector/pgvector:1.0.0-pg19`）与 Redis。PG19 数据目录与 PG16 不兼容，升级须重建 `postgres_data` 卷。PG18+ 镜像的卷挂载点是 `/var/lib/postgresql`（`PGDATA=/var/lib/postgresql/19/docker`），不是 `/var/lib/postgresql/data`。
- 评测数据集位于 `../oce-benchmark/benchmarks/`，结果写入其 `results/`（Git 忽略）。
