#!/usr/bin/env python3
"""用已保存的 HyDE 向量与目标 chunk 向量比较：假设文本是否比原查询更接近目标。

需要从服务器导出目标 chunk 的向量。用法（服务器）：
  python3 scripts/compare-hyde.py --hyde /tmp/hyde-result.json --dsn <pg> 
"""
from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path


def cosine(a, b):
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    return dot / (na * nb) if na and nb else 0.0


def parse_vec(raw: str) -> list[float]:
    return [float(x) for x in raw.strip().strip("[]").split(",")]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--hyde", default="/tmp/hyde-result.json")
    ap.add_argument("--psql", nargs="+", required=True,
                    help="前缀命令，例如: sudo docker compose -f docker-compose.service.yml exec -T postgres psql -U oce -d oce -t -A")
    args = ap.parse_args()

    results = json.loads(Path(args.hyde).read_text())
    base = args.psql + ["-c"]
    print(f"{'query':44s} {'target':34s} {'q→t':>7s} {'hyde→t':>8s} {'最好':>6s}")

    for item in results:
        if not item.get("q_vec"):
            print(f"{item['query'][:42]:44s} {'(hyde 失败)':34s}")
            continue
        target = item["target"]
        sql = (
            "SELECT embedding::text FROM chunk_vectors "
            f"WHERE path = '{target}' ORDER BY start_line LIMIT 1"
        )
        proc = subprocess.run(base + [sql], capture_output=True, text=True)
        raw = proc.stdout.strip().splitlines()
        if not raw or not raw[0].strip():
            print(f"{item['query'][:42]:44s} {target[:32]:34s}  目标无向量")
            continue
        vec = parse_vec(raw[0])
        q_sim = cosine(item["q_vec"], vec)
        h_sim = cosine(item["h_vec"], vec)
        better = "hyde" if h_sim > q_sim else "query"
        print(f"{item['query'][:42]:44s} {target[-32:]:34s} {q_sim:7.4f} {h_sim:8.4f} {better:>6s}")


if __name__ == "__main__":
    main()
