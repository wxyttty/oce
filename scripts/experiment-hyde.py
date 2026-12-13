#!/usr/bin/env python3
"""HyDE 离线实验：为短查询生成一段「假设的代码/文档描述」，再看它能否召回目标文件。

不修改服务端：只调用 LLM 生成文本 + 调用 embedding 端点算相似度，
与现有 chunk 向量做余弦比较，判断假设文本是否比原查询更接近目标 chunk。

用法（开发机，需 LLM_* 与 EMBED_* 环境变量）：
  python3 scripts/experiment-hyde.py --base-url http://192.168.8.180:8986
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys
import time
from pathlib import Path

import httpx

# 与 capture 阶段相同的 10 题（含标识符，能触发 exact 与 dense 双路）
TARGETS = Path(__file__).resolve().parent / "replay-fusion-targets.json"

HYDE_PROMPT = """You are writing a short hypothetical code snippet that would answer the query below.
Write 3-6 lines of code or comments that would plausibly appear in the file that answers it.
Output code only, no explanation.

Query: {query}

Hypothetical code:"""


def embed_endpoint() -> tuple[str, str, str, int]:
    base = os.environ.get("EMBED_ENDPOINT") or os.environ.get("EMBED_BASE_URL", "")
    key = os.environ.get("EMBED_API_KEY", "")
    model = os.environ.get("EMBED_MODEL", "")
    dims = int(os.environ.get("EMBED_DIMENSIONS", "1024"))
    if not base or not key or not model:
        print("缺少 EMBED_ENDPOINT / EMBED_API_KEY / EMBED_MODEL")
        sys.exit(1)
    if not base.rstrip("/").endswith("/embeddings"):
        base = base.rstrip("/") + "/embeddings"
    return base, key, model, dims


def llm_endpoint() -> tuple[str, str, str]:
    base = os.environ.get("LLM_ENDPOINT") or os.environ.get("LLM_BASE_URL", "")
    key = os.environ.get("LLM_API_KEY", "")
    model = os.environ.get("LLM_MODEL", "")
    if not base or not key or not model:
        print("缺少 LLM_ENDPOINT / LLM_API_KEY / LLM_MODEL")
        sys.exit(1)
    if not base.rstrip("/").endswith("/chat/completions"):
        base = base.rstrip("/") + "/chat/completions"
    return base, key, model


def cosine(a: list[float], b: list[float]) -> float:
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    return dot / (na * nb) if na and nb else 0.0


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://192.168.8.180:8986")
    ap.add_argument("--api-key", default=os.environ.get("OCE_API_KEY", ""))
    ap.add_argument("--targets", default=str(TARGETS))
    ap.add_argument("--out", default="/tmp/hyde-result.json")
    args = ap.parse_args()
    if not args.api_key:
        print("缺少 OCE_API_KEY")
        sys.exit(1)

    ebase, ekey, emodel, edims = embed_endpoint()
    lbase, lkey, lmodel = llm_endpoint()
    specs = json.loads(Path(args.targets).read_text())
    print(f"targets={len(specs)} embed={emodel} llm={lmodel}")

    def embed(text: str) -> list[float]:
        r = httpx.post(
            ebase,
            headers={"Authorization": f"Bearer {ekey}"},
            json={"model": emodel, "input": [text], "dimensions": edims,
                  "encoding_format": "float"},
            timeout=60.0,
        )
        r.raise_for_status()
        return r.json()["data"][0]["embedding"]

    def hyde(query: str) -> tuple[str, float]:
        t0 = time.monotonic()
        r = httpx.post(
            lbase,
            headers={"Authorization": f"Bearer {lkey}"},
            json={
                "model": lmodel,
                "messages": [{"role": "user", "content": HYDE_PROMPT.replace("{query}", query)}],
                "max_tokens": 256,
                "temperature": 0.0,
            },
            timeout=5.0,
        )
        r.raise_for_status()
        text = r.json()["choices"][0]["message"]["content"]
        return text, (time.monotonic() - t0) * 1000

    results = []
    for spec in specs:
        query = spec["query"]
        target_path = spec["target"]
        print(f"\n=== {query[:60]}")
        try:
            text, ms = hyde(query)
        except Exception as exc:  # 失败保留原结果，不重试
            print(f"  HyDE 失败（保留原结果）: {exc}")
            results.append({**spec, "hyde": None, "error": str(exc)})
            continue
        print(f"  hyde ({ms:.0f}ms): {text.strip()[:110].replace(chr(10), ' | ')}")
        # 只用查询向量和一个假设文本向量，共 2 次嵌入
        q_vec = embed(query)
        h_vec = embed(text)
        results.append({**spec, "hyde": text, "hyde_ms": ms,
                        "q_vec": q_vec, "h_vec": h_vec})
        print(f"  已嵌入原查询与假设文本（2 次嵌入请求）")

    Path(args.out).write_text(json.dumps(results, ensure_ascii=False) + "\n")
    print(f"\nwrote {args.out}（向量已保存，可离线与任意 chunk 比较）")


if __name__ == "__main__":
    main()
