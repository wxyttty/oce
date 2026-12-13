#!/usr/bin/env python3
"""离线诊断：为什么某些 chunk 没被 dense 检索召回。

对给定查询与一批代码片段，直接用同一嵌入端点算 cosine，
输出每个片段的相似度与名次。不经过服务、不写索引。
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import httpx


def embed(client, base_url, api_key, model, texts, dimensions):
    resp = client.post(
        f"{base_url}/embeddings",
        headers={"Authorization": f"Bearer {api_key}"},
        json={"model": model, "input": texts, "dimensions": dimensions},
    )
    resp.raise_for_status()
    return [item["embedding"] for item in resp.json()["data"]]


def cosine(a, b):
    dot = sum(x * y for x, y in zip(a, b))
    na = sum(x * x for x in a) ** 0.5
    nb = sum(y * y for y in b) ** 0.5
    return dot / (na * nb) if na and nb else 0.0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-url", required=True)
    parser.add_argument("--api-key", required=True)
    parser.add_argument("--model", default="Qwen/Qwen3-Embedding-8B")
    parser.add_argument("--dimensions", type=int, default=1024)
    parser.add_argument("--query", required=True)
    parser.add_argument("--snippets", required=True, help="JSON: [{label, path, content}]")
    parser.add_argument("--instruction", default="")
    args = parser.parse_args()

    snippets = json.loads(Path(args.snippets).read_text(encoding="utf-8"))
    with httpx.Client(timeout=120.0) as client:
        q_text = (
            f"Instruct: {args.instruction}\nQuery: {args.query}"
            if args.instruction
            else args.query
        )
        q_vec = embed(client, args.base_url, args.api_key, args.model, [q_text], args.dimensions)[0]
        # 文档侧与 OCE 一致：embedding_text = "File: {path}\n\n{content}"
        docs = [f"File: {s['path']}\n\n{s['content']}" for s in snippets]
        vecs = embed(client, args.base_url, args.api_key, args.model, docs, args.dimensions)
    scored = [
        (cosine(q_vec, vec), snippet["label"], snippet["path"])
        for vec, snippet in zip(vecs, snippets)
    ]
    scored.sort(reverse=True)
    print(f"query: {args.query}")
    for rank, (score, label, path) in enumerate(scored, 1):
        print(f"  {rank:2d}. {score:.4f}  {label:36s} {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
