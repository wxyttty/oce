---
name: release-ops
description: OpenContextEngine（oce）Rust 服务模式的发版技能。读取 rust/Cargo.toml 的版本号，校验 git tag，生成 CHANGELOG，执行 cargo build 和 Docker 镜像构建准备。当用户要求“更新/提升版本号”“生成 CHANGELOG / 变更日志”“发版 / 发布 / release”“打 tag”“准备发布”“bump version”时使用。执行写操作前必须先 dry-run 预览并展示给用户，禁止自动 push。
---

# Release Ops

版本事实来源：`rust/Cargo.toml` 的 `[workspace.package].version`。子 crate 使用 `version.workspace = true`。

## 命令速查

| 需求 | 动作 |
|---|---|
| 查版本 | `cargo metadata --manifest-path rust/Cargo.toml --no-deps --format-version 1` |
| 改版本 | 编辑 `rust/Cargo.toml`，确认 `rust/Cargo.lock` 同步 |
| 构建验证 | `cd rust && cargo build --release --workspace` |
| 构建镜像 | `docker build -f rust/Dockerfile -t oce:<version> .` |
| 推荐 tag | `v<workspace.package.version>` |

## 约束

- 写操作前展示改动预览；不改与版本无关的文件。
- 不自动 push、不自动打 tag、不自动上传镜像。
- CHANGELOG 按 `git log` 生成，跳过 `chore / ci / test / revert` 类提交。
