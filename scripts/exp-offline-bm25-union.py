"""修正对比基准：dense Top-10 vs bm25 Top-10 vs 并集。

融合只能利用「至少一路召回到」的候选，所以正确的问题是：
- dense Top-10 命中率
- bm25 Top-10 命中率
- 并集命中率（融合的理论上限）
- 只有 bm25 能命中的题（真正的新增召回）
"""
from __future__ import annotations

import importlib.util
import json
import re
from pathlib import Path

spec = importlib.util.spec_from_file_location("bm", "/tmp/offline-bm25.py")
bm = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bm)

BENCH = Path("/Users/wxy/code/codesearch/example/oce-benchmark/benchmarks")
REPOS = Path("/Users/wxy/code/codesearch/example/oce-benchmark/repos")


def hit(files: list[str], target: str) -> bool:
    return any(p.endswith(target) or target.endswith(p) for p in files)


for repo, md in (("cc-switch", "/tmp/new-cc.md"), ("flask", "/tmp/new-flask.md")):
    rows = [
        json.loads(l)
        for l in (BENCH / f"{repo}-retrieval-benchmark.jsonl").read_text().splitlines()
        if l.strip()
    ]
    top10 = bm.parse_top10(Path(md))
    docs = bm.load_docs(REPOS / repo)

    only_bm25 = []
    only_dense = []
    both = neither = 0
    for row in rows:
        target = row["expected_files"][0]
        qid = row["id"]
        dense_files = top10.get(qid, [])
        bm25_files = bm.bm25_rank(docs, row["query"], 10)
        d, b = hit(dense_files, target), hit(bm25_files, target)
        if d and b:
            both += 1
        elif b:
            only_bm25.append(qid)
        elif d:
            only_dense.append(qid)
        else:
            neither += 1

    n = len(rows)
    print(f"\n=== {repo} ({n} 题)")
    print(f"  两者都命中: {both}")
    print(f"  仅 bm25:    {len(only_bm25)}  {only_bm25[:12]}")
    print(f"  仅 dense:   {len(only_dense)}")
    print(f"  都没命中:   {neither}")
    print(f"  dense Top-10 命中率: {(both + len(only_dense)) / n:.1%}")
    print(f"  bm25  Top-10 命中率: {(both + len(only_bm25)) / n:.1%}")
    print(f"  并集(融合上限):      {(both + len(only_dense) + len(only_bm25)) / n:.1%}")
