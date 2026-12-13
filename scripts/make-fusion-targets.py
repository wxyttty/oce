#!/usr/bin/env python3
"""从 semble 注解里挑出融合回放用的 10 题：6 道已知弱题 + 4 道正常题。

用法：
  python3 scripts/make-fusion-targets.py --out scripts/replay-fusion-targets.json
"""
import argparse
import json
from pathlib import Path

ANN = Path("/Users/wxy/code/codesearch/example/code-search/benchmarks/annotations")

# 已知失败或接近失败的具体查询（来自 gin/zod 的探针与 round5 rows）
WEAK = [
    ("gin", "utility helpers for path detection and content-type formatting"),
    ("gin", "JSON request binding and validation"),
    ("gin", "multipart form and file upload handling"),
    ("zod", "core public API functions for building schemas"),
    ("zod", "how ZodType base class parses and validates input values"),
    ("zod", "v3 compatibility error types and ZodError"),
]


def load(repo):
    return json.loads((ANN / f"{repo}.json").read_text())


def find(repo, query):
    for item in load(repo):
        if item["query"].strip().lower() == query.strip().lower():
            rel = item["relevant"][0]
            return rel["path"] if isinstance(rel, dict) else rel
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="scripts/replay-fusion-targets.json")
    ap.add_argument("--normal", type=int, default=4)
    args = ap.parse_args()

    picked = []
    for repo, query in WEAK:
        target = find(repo, query)
        if target is None:
            print(f"SKIP (not found): {repo} / {query[:50]}")
            continue
        picked.append({"repo": repo, "query": query, "target": target, "category": "weak"})

    # 正常题：取每个仓库里 rank 1 的题（round5 已知全部命中）
    for repo in ("gin", "zod"):
        for item in load(repo):
            if len([p for p in picked if p["repo"] == repo]) >= 2 + args.normal // 2:
                break
            rel = item["relevant"][0]
            target = rel["path"] if isinstance(rel, dict) else rel
            if any(p["query"] == item["query"] for p in picked):
                continue
            picked.append(
                {"repo": repo, "query": item["query"], "target": target, "category": "normal"}
            )

    Path(args.out).write_text(json.dumps(picked, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(picked)} targets to {args.out}")
    for p in picked:
        print(f"  [{p['category']:6s}] {p['repo']:10s} {p['query'][:55]} -> {p['target']}")


if __name__ == "__main__":
    main()
