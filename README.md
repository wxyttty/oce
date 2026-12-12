# OpenContextEngine（Rust 版）

仓库只保留 Rust 实现，且只有服务模式。Python 实现、个人模式入口与嵌入式 MCP 均已删除。
服务由 axum 提供 ACE 兼容 HTTP 接口；元数据存 PostgreSQL，任务队列用 Redis，
向量后端可选 pgvector 或 TriviumDB 单文件。

## 快速开始

```bash
cd rust
cargo build --release
docker compose -f ../docker-compose.service.yml up -d postgres redis  # 镜像锁定 pgvector/pgvector:1.0.0-pg19
../target/release/oce init --data-dir ~/.oce/data
# 编辑 ~/.oce/data/.env，填入 EMBED_API_KEY 等密钥
../target/release/oce serve --data-dir ~/.oce/data --host 127.0.0.1 --port 8986
```

镜像使用 `pgvector/pgvector:1.0.0-pg19`；PostgreSQL 18+ 起数据卷挂在 `/var/lib/postgresql`（`PGDATA=/var/lib/postgresql/19/docker`），不要再用旧的 `/var/lib/postgresql/data`。

`oce init` 默认生成服务模式 `.env`；`oce serve` 只加载 `.env`，不再推导 SQLite/TriviumDB 路径。

## 代码结构

- `rust/crates/oce-core`：切块、检索编排、查询理解、协议 trait
- `rust/crates/oce-infra`：PostgreSQL/Redis 仓储、pgvector/TriviumDB 向量后端、OpenAI 兼容客户端
- `rust/crates/oce-app`：Container 组合根、索引/检索服务、后台 worker
- `rust/crates/oce-server`：axum 路由、DTO、鉴权、`oce` CLI

依赖方向：`core <- infra <- app <- server`。

## 部署

服务器全新部署见 [`docs/deploy.md`](docs/deploy.md)；部署确认后的基线采集见 [`docs/baseline.md`](docs/baseline.md)。

## 管理面板

管理面板源码在 `admin/`（Vue 3 + Element Plus + Vite），构建产物由 axum 同源托管：

```bash
cd admin
npm ci
npm run build
cd ..
./rust/target/release/oce serve --data-dir ~/.oce/data
# 浏览器打开 http://127.0.0.1:8986/admin
```

开发环境可在 `admin/` 下运行 `npm run dev`，Vite 会把 API 请求代理到 `OCE_BACKEND`（默认 `http://127.0.0.1:8986`）。

## 评测

外部 HTTP 评测工具位于 `../oce-benchmark`。评测脚本只调用 `/batch-upload`、
`/agents/blob-status`、`/agents/codebase-retrieval` 等公开接口，不依赖本仓 Python 实现。
按 `../oce-benchmark/README.md` 启动服务并执行即可。
