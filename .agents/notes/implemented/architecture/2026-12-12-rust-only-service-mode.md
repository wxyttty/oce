# Agent Note: 删除 Python 实现与 Rust 个人模式，只保留 Rust 服务模式

Status: implemented

## Problem

仓库同时维护 Python 与 Rust 两套实现，Rust 又分个人模式（SQLite + TriviumDB + 嵌入式 MCP）
与服务模式（PostgreSQL + Redis）。两套实现与两种模式导致：

- 同一检索行为要在两边同步，prompt、切块、API 契约反复对拍。
- 个人模式与服务模式在组合根、存储、队列、嵌入提供方上分叉，测试与排障覆盖面翻倍。
- 外部评测只走 HTTP，个人模式的嵌入式 MCP 与 SQLite 不参与评测，维护成本没有对应收益。

## Decision

仓库只保留 Rust 实现，并且只保留服务模式。

- `oce-core` / `oce-infra` / `oce-app` / `oce-server` 保留；`oce-bench` 删除（其阶段基准基于 SQLite/本地向量，不属于服务模式）。
- 元数据只走 PostgreSQL（`oce-infra/src/pg/*`）；Redis 队列为唯一队列实现。
- 向量后端保留 `pgvector`（默认推荐）与 TriviumDB 单文件两种，路径通过 `TRIVIUM_PATH` 显式配置。
- 嵌入提供方只保留 OpenAI 兼容 API 通道（凭据表或 `EMBED_*`）；静态查表与本地 candle 后端删除。
- Web 入口只保留 `oce init`、`oce serve`、`oce version`；`oce mcp` 与 `oce doctor` 删除。
- `DB_URL`、`REDIS_URL` 缺失时启动失败，不再回落到 SQLite 或进程内队列。

## Alternatives considered

- **保留个人模式作为默认零依赖入口**：个人模式启动成本低，但需要长期维护 SQLite schema 与 TriviumDB 路径推导，且与评测、部署链路不一致；服务模式已经覆盖全部检索能力。
- **保留 Python 实现作为对照基线**：对拍期有价值，但当前 prompt 与检索逻辑以 Rust 为唯一实现，保留 Python 只会产生第二套事实来源。
- **删除 TriviumDB，只留 pgvector**：pgvector 少一个文件后端，但已有部署与数据依赖 TriviumDB 单文件；保留两个后端不需要业务层分叉。

## Superseded notes

本决定取代个人模式与 Python 对拍相关记录：[嵌入式 MCP 单进程](2026-02-09-embedded-mcp-single-process.md)、
[静态嵌入默认](2026-02-09-static-embed-default.md)、[TriviumDB 存储边界](2026-02-09-triviumdb-store-boundary.md)。
其余检索质量与评测记录仍然适用。

## Consequences

- 部署必须先准备 PostgreSQL 与 Redis；不再支持单机零依赖启动。
- 历史个人模式数据目录（SQLite + `oce.tdb`）不再被读取；迁移需要重新上传建索引。
- 评测链路不变：`../oce-benchmark` 脚本只使用公开 HTTP 接口，删除 Python 后仍可直接运行。
- `oce-bench` 阶段基准随 crate 删除；需要性能剖析时在服务模式上另建基准。
