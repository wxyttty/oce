#!/usr/bin/env python3
"""zod 弱题探针：复用 bench-semble 的路径/上传逻辑（blob 命名一致、已索引自动跳过），
只跑 3 道失败题并打印 formatted_retrieval 原文。

用法（开发机，zod 已克隆在 ~/.csp/bench/repos/zod）：
  OCE_API_KEY=xxx python3 scripts/probe-zod.py --base-url http://192.168.8.180:8986
"""
from __future__ import annotations

import argparse
import asyncio
import json
import os
import sys
from pathlib import Path

import httpx

sys.path.insert(0, str(Path(__file__).resolve().parent))
import importlib.util

_spec = importlib.util.spec_from_file_location("bench_semble", Path(__file__).resolve().parent / "bench-semble.py")
bench = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(bench)

QUERIES = [
    "how ZodType base class parses and validates input values",
    "core public API functions for building schemas",
    "v3 compatibility error types and ZodError",
]


async def run(args) -> None:
    headers = {"Authorization": f"Bearer {args.api_key}"}
    corpus_root = Path(args.corpus_root).expanduser()
    bench_dir = Path(args.benchmark_dir)
    specs = {s["name"]: s for s in json.loads(Path(args.repos_json).read_text())}
    iter_source_blobs, make_batches, upload_batch, wait_for_embedding_complete = (
        bench.load_bench_helpers(bench_dir)
    )
    spec = specs["zod"]
    checkout = bench.ensure_checkout(spec, corpus_root)
    root = checkout / spec["benchmark_root"] if spec.get("benchmark_root") else checkout

    names: list[str] = []
    skipped: list[str] = []
    async with httpx.AsyncClient(base_url=args.base_url, timeout=600.0) as client:
        for batch in make_batches(iter_source_blobs(root)):
            names.extend(await upload_batch(client, headers, batch, skipped))
        await wait_for_embedding_complete(client, headers, names, timeout=3600)
        print(f"indexed={len(names)} skipped_existing={len(skipped)}")

        for q in QUERIES:
            r = await client.post(
                "/agents/codebase-retrieval",
                headers=headers,
                json={"information_request": q, "blobs": {"added_blobs": names, "deleted_blobs": []}},
            )
            r.raise_for_status()
            print(f"\n=== {q}\n{r.json()['formatted_retrieval']}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default=os.environ.get("OCE_BASE_URL", "http://127.0.0.1:8986"))
    ap.add_argument("--api-key", default=os.environ.get("OCE_API_KEY", ""))
    ap.add_argument("--corpus-root", default="~/.csp/bench")
    ap.add_argument("--benchmark-dir", default="../oce-benchmark")
    ap.add_argument("--repos-json", default="../code-search/benchmarks/repos.json")
    ap.add_argument("--timeout", type=float, default=120.0)
    args = ap.parse_args()
    if not args.api_key:
        print("FAIL: OCE_API_KEY 未设置")
        sys.exit(1)
    asyncio.run(run(args))


if __name__ == "__main__":
    main()