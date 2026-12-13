#!/usr/bin/env python3
"""离线诊断：为什么某些 chunk 没被 dense 检索召回。

读 .env 里的 EMBED_* 配置，直接调嵌入端点比较查询与候选片段的 cosine。
不经过 OCE 服务、不写索引。一次 11 条请求（1 查询 + 10 文档）。
"""

from __future__ import annotations

import json
import math
import os
import sys
import urllib.request
from pathlib import Path

QUOTES = "\"'"


def load_env(path: Path) -> None:
    if not path.is_file():
        return
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        os.environ.setdefault(key.strip(), value.strip().strip(QUOTES))


def embed(endpoint, api_key, model, texts, dimensions):
    body = json.dumps(
        {"model": model, "input": texts, "dimensions": dimensions}
    ).encode("utf-8")
    req = urllib.request.Request(
        endpoint,
        data=body,
        headers={
            "Authorization": f"Bearer {api_key}",
            "Content-Type": "application/json",
        },
    )
    with urllib.request.urlopen(req, timeout=120) as resp:
        payload = json.loads(resp.read().decode("utf-8"))
    return [item["embedding"] for item in payload["data"]]


def cosine(a, b):
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    return dot / (na * nb) if na and nb else 0.0


def main() -> int:
    repo = Path(__file__).resolve().parent.parent
    load_env(repo / ".env")

    endpoint = os.environ.get("EMBED_ENDPOINT", "")
    api_key = os.environ.get("EMBED_API_KEY", "")
    model = os.environ.get("EMBED_MODEL", "Qwen/Qwen3-Embedding-8B")
    dimensions = int(os.environ.get("EMBED_DIMENSIONS", "1024"))
    instruction = os.environ.get("EMBED_QUERY_INSTRUCTION", "")
    if not endpoint or not api_key:
        print("缺少 EMBED_ENDPOINT / EMBED_API_KEY（找不到 .env 或未配置）", file=sys.stderr)
        return 2
    base = endpoint.rstrip("/")
    if base.endswith("/embeddings"):
        base = base[: -len("/embeddings")]
    url = f"{base}/embeddings"

    snippets = json.loads(
        (repo / "scripts" / "diag-gin-snippets.json").read_text(encoding="utf-8")
    )
    queries = [
        "utility helpers for path detection and content-type formatting",
        "multipart form and file upload handling",
        "JSON request binding and validation",
    ]

    q_texts = [
        f"Instruct: {instruction}\nQuery: {q}" if instruction else q
        for q in queries
    ]
    docs = [f"File: {s['path']}\n\n{s['content']}" for s in snippets]

    q_vecs = embed(url, api_key, model, q_texts, dimensions)
    d_vecs = embed(url, api_key, model, docs, dimensions)

    for query, q_vec in zip(queries, q_vecs):
        print(f"\n=== {query}")
        scored = sorted(
            ((cosine(q_vec, vec), s["label"], s["path"]) for vec, s in zip(d_vecs, snippets)),
            reverse=True,
        )
        for rank, (score, label, path) in enumerate(scored, 1):
            print(f"  {rank:2d}. {score:.4f}  {label:40s} {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
