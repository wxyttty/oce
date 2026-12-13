# 增量索引契约

## 内容寻址

`blob_name = sha256(path + content)`。同路径改内容得到新 blob_name；
未修改的内容保留旧 content_hash（chunks 按内容共享），新 blob 的每个
出现位置都由 `find_pending_chunks_for_blobs`（按 blob 状态 pending 过滤）
返回并补写向量——新 blob 的全部位置都有向量，不依赖内容级 embedded 标记。

## 工作集（checkpoint）语义

- checkpoint 不是不可变快照：带 `checkpoint_id` 的 `/checkpoint-blobs`
  更新同一条链，返回新 token（`chain_id:version`）。
- **更新文件**：上传新内容 → 新 blob → checkpoint `added_blobs=[新]` +
  `deleted_blobs=[旧]`。当前工作集只返回新版本；旧 blob 实体保留
  （内容寻址，可能被其他工作集使用）。
- **删除文件**：checkpoint `deleted_blobs=[...]` 只解除链归属，
  不删索引实体。删除实体只由 GC（TTL）或显式删除完成。
- **检索必须声明工作集**（`added_blobs` 或 `checkpoint_id`），
  空集被拒绝，防止范围泄漏到全库。
- deleted 引用不在工作集的 blob 时按退化语义处理：只推进版本，不报错。
- 无效 checkpoint token 返回 4xx，不静默建链。

## GC 语义

- 候选 = `blobs.last_seen < now - ttl_days`，**排除仍被未过期链
  （`chains.updated_at >= 阈值`）引用的 blob**——`chain_members.blob_name`
  没有到 blobs 的外键，仅按 last_seen 挑会误删仍被工作集引用的 blob。
- 过期链整体删除（成员级联）；在飞项（队列）跳过。
- dry-run 只统计不删除。实测（冒烟链）：链内成员即使 last_seen 回拨
  2 天也不入选，链外成员入选（expired_blobs=2）。

## 验证工具

- `scripts/smoke-incremental.py`：新增 → 原样重传（blob_name 不变）→
  部分修改 → checkpoint 更新 → 删除，验证工作集检索契约。
- `/admin/reports/index-inventory`：位置级向量覆盖
  （expected/covered/missing/orphan），增量后验收用。
- 陈旧 embedded 标记的一次性修复 SQL 见 `docs/deploy.md`。
## 批处理脚本用的是按行号分块的接口，换仓库时必须改测试文件

`scripts/smoke-incremental.py` 的断言依赖固定路径与唯一标识符。换仓库复用时，
把 `a_path`/`b_path`/`MARKER_*` 改成目标仓库里真实存在的两个多 chunk 文件即可；
计费规模是 3 个 blob 的嵌入，前提是两文件足够小。
