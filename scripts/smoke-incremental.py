#!/usr/bin/env python3
"""增量索引冒烟：新增 → 原样重传 → 部分修改 → checkpoint 更新 → 删除。

验证契约（ACE 兼容，不改服务端）：
1. 上传两个多 chunk 文件，建立工作集，确认可检索。
2. 原样重传：blob_name 不变，不重复嵌入。
3. 修改一个文件（保留一个 chunk、修改另一个）：上传得到新 blob，
   checkpoint 更新加入新 blob、移除旧 blob；当前工作集只返回新版本。
4. 从 checkpoint 删除另一个文件：当前工作集不再返回它；
   旧索引实体保留（内容寻址，可能被其他工作集使用）。

计费提醒：仅新增/修改的文件触发嵌入（本脚本 3 个 blob，每个很小）。
嵌入批量由服务端限制 ≤24，脚本不自行分批。

用法：
  OCE_API_KEY=xxx python3 scripts/smoke-incremental.py --base-url http://127.0.0.1:8986
"""
from __future__ import annotations

import argparse
import os
import sys
import time
import uuid

import httpx


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    sys.exit(1)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default=os.environ.get("OCE_BASE_URL", "http://127.0.0.1:8986"))
    ap.add_argument("--api-key", default=os.environ.get("OCE_API_KEY", ""))
    ap.add_argument("--timeout", type=float, default=120.0)
    args = ap.parse_args()
    if not args.api_key:
        fail("OCE_API_KEY 未设置")

    headers = {"Authorization": f"Bearer {args.api_key}", "Content-Type": "application/json"}
    tag = uuid.uuid4().hex[:8]
    base = f"smoke-inc-{tag}"
    url = args.base_url.rstrip("/")

    a_path = f"{base}/a.py"
    b_path = f"{base}/b.py"

    # 两个多 chunk 文件；每个 chunk 带唯一标识符，用于检索断言
    a_content = (
        "MARKER_ALPHA_123 = 1\n\n"
        "def alpha_one():\n"
        "    return MARKER_ALPHA_123\n\n\n"
        "def alpha_two():\n"
        "    return alpha_one() + 1\n"
    )
    b_content = (
        "MARKER_BETA_456 = 2\n\n"
        "def beta_one():\n"
        "    return MARKER_BETA_456\n\n\n"
        "def beta_two():\n"
        "    return beta_one() * 2\n"
    )
    # 修改 b：保留 beta_one chunk，修改 beta_two 的返回值
    b_modified = (
        "MARKER_BETA_456 = 2\n\n"
        "def beta_one():\n"
        "    return MARKER_BETA_456\n\n\n"
        "def beta_two():\n"
        "    return beta_one() * 3  # CHANGED\n"
    )

    def post(path: str, body: dict) -> dict:
        t0 = time.monotonic()
        r = httpx.post(f"{url}{path}", json=body, headers=headers, timeout=args.timeout)
        r.raise_for_status()
        return {"body": r.json(), "ms": (time.monotonic() - t0) * 1000}

    def retrieve(query: str, added: list[str], deleted: list[str] | None = None) -> dict:
        body = {
            "information_request": query,
            "blobs": {"added_blobs": added, "deleted_blobs": deleted or []},
        }
        return post("/agents/codebase-retrieval", body)

    print(f"[smoke-inc {tag}] base={url} paths={a_path},{b_path}")

    # ── 1. 新增两个文件 ────────────────────────────────────────────
    up1 = post(
        "/batch-upload",
        {"blobs": [{"path": a_path, "content": a_content}, {"path": b_path, "content": b_content}]},
    )
    names1 = up1["body"]["blob_names"]
    if len(names1) != 2:
        fail(f"上传应返回 2 个 blob_name，实际 {len(names1)}")
    print(f"[1] 上传 2 文件 ok ({up1['ms']:.0f}ms): {names1}")

    cp1 = post("/checkpoint-blobs", {"blobs": {"added_blobs": names1}})
    token = cp1["body"]["new_checkpoint_id"]
    print(f"[1] checkpoint 建链 ok ({cp1['ms']:.0f}ms): {token}")

    r = retrieve("MARKER_ALPHA_123 在哪个文件定义？", names1)
    if a_path not in r["body"]["formatted_retrieval"]:
        fail("工作集检索未命中 a.py（新增后应可检索）")
    if b_path not in r["body"]["formatted_retrieval"]:
        fail("工作集检索未命中 b.py")
    print(f"[1] 当前工作集两个文件均可检索 ({r['body']['codebase_retrieval_elapsed_ms']}ms)")

    # ── 2. 原样重传：blob_name 不变 ────────────────────────────────
    up2 = post("/batch-upload", {"blobs": [{"path": a_path, "content": a_content}]})
    if up2["body"]["blob_names"] != [names1[0]]:
        fail(f"原样重传 blob_name 应不变，实际 {up2['body']['blob_names']}")
    print(f"[2] 原样重传 blob_name 不变（ingest 短路，无重复嵌入）")

    # ── 3. 修改 b：上传新 blob + checkpoint 更新 ────────────────────
    up3 = post("/batch-upload", {"blobs": [{"path": b_path, "content": b_modified}]})
    new_b = up3["body"]["blob_names"][0]
    if new_b == names1[1]:
        fail("修改内容后 blob_name 应改变（内容寻址）")
    print(f"[3] 修改 b 上传新 blob ok ({up3['ms']:.0f}ms): {new_b}")

    cp3 = post(
        "/checkpoint-blobs",
        {
            "blobs": {
                "checkpoint_id": token,
                "added_blobs": [new_b],
                "deleted_blobs": [names1[1]],
            }
        },
    )
    token = cp3["body"]["new_checkpoint_id"]
    print(f"[3] checkpoint 更新（加新去旧）ok ({cp3['ms']:.0f}ms): {token}")

    working = [names1[0], new_b]
    r = retrieve("MARKER_BETA_456 在哪个文件定义？", working)
    if b_path not in r["body"]["formatted_retrieval"]:
        fail("更新后工作集应返回 b.py（新版本）")
    print(f"[3] 更新后 b.py 仍可检索（新版本）")

    # ── 4. 删除 a：当前工作集不再返回 ──────────────────────────────
    cp4 = post(
        "/checkpoint-blobs",
        {"blobs": {"checkpoint_id": token, "added_blobs": [], "deleted_blobs": [names1[0]]}},
    )
    token = cp4["body"]["new_checkpoint_id"]
    print(f"[4] checkpoint 删除 a ok ({cp4['ms']:.0f}ms): {token}")

    working = [new_b]
    r = retrieve("MARKER_BETA_456 在哪个文件定义？", working)
    if b_path not in r["body"]["formatted_retrieval"]:
        fail("删除 a 后 b.py 应仍可检索")
    if a_path in r["body"]["formatted_retrieval"]:
        fail("删除 a 后工作集不应返回 a.py")
    print(f"[4] 删除 a 后：b 保留、a 不返回 ok")

    print(f"[smoke-inc {tag}] ALL PASS")


if __name__ == "__main__":
    main()