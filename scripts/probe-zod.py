#!/usr/bin/env python3
"""zod 弱题探针：只跑 3 道失败题，打印 formatted_retrieval 原文。

用法（开发机，zod 仓库已克隆在 ~/.csp/bench/repos/zod/packages/zod/src）：
  OCE_API_KEY=xxx python3 scripts/probe-zod.py --base-url http://192.168.8.180:8986
"""
from __future__ import annotations

import argparse
import hashlib
import os
import sys

import httpx


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    sys.exit(1)

QUERIES = [
    "how ZodType base class parses and validates input values",
    "core public API functions for building schemas",
    "v3 compatibility error types and ZodError",
]
REPO_ROOT = os.path.expanduser("~/.csp/bench/repos/zod/packages/zod/src")


def blob_name(path: str, content: str) -> str:
    return hashlib.sha256(f"{path}{content}".encode()).hexdigest()


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default=os.environ.get("OCE_BASE_URL", "http://127.0.0.1:8986"))
    ap.add_argument("--api-key", default=os.environ.get("OCE_API_KEY", ""))
    ap.add_argument("--repo-root", default=REPO_ROOT)
    ap.add_argument("--timeout", type=float, default=120.0)
    args = ap.parse_args()
    if not args.api_key:
        fail("OCE_API_KEY 未设置")

    headers = {"Authorization": f"Bearer {args.api_key}", "Content-Type": "application/json"}
    url = args.base_url.rstrip("/")

    blobs = []
    for dirpath, _dirnames, filenames in os.walk(args.repo_root):
        for fn in filenames:
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, os.path.dirname(args.repo_root))
            with open(full, "rb") as f:
                content = f.read().decode("utf-8", "replace")
            blobs.append({"path": rel, "content": content})
    names = [blob_name(b["path"], b["content"]) for b in blobs]
    print(f"repo files={len(blobs)}")

    with httpx.Client(base_url=url, headers=headers, timeout=args.timeout) as client:
        r = client.post("/find-missing", json={"mem_object_names": names})
        missing = r.json()["nonindexed_blob_names"]
        print(f"missing={len(missing)}")
        if missing:
            r = client.post("/batch-upload", json={"blobs": blobs})
            print(f"upload={r.status_code} {r.json()}")

        for q in QUERIES:
            r = client.post(
                "/agents/codebase-retrieval",
                json={"information_request": q, "blobs": {"added_blobs": names, "deleted_blobs": []}},
            )
            body = r.json()
            print(f"\n=== {q}")
            print(body["formatted_retrieval"])


if __name__ == "__main__":
    main()