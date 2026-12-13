#!/usr/bin/env python3
"""从 cc-switch / flask 的 200 题里挑出会触发 exact 召回的题（含反引号或驼峰/蛇形标识符）。

只挑选，不上传、不调服务。

用法：python3 scripts/pick-exact-targets.py --out scripts/replay-fusion-targets.json
"""
from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

BENCH = Path("/Users/wxy/code/codesearch/example/oce-benchmark/benchmarks")

BACKTICKS = re.compile(r"`([^`]+)`")
# 驼峰 / 蛇形 / 带点限定名，与 classifier.rs 的 identifier 模式同源意图
CAMEL = re.compile(r"\b[a-z]+[A-Z][A-Za-z0-9]{2,}\b")
SNAKE = re.compile(r"\b[a-z][a-z0-9]*(?:_[a-z0-9]+){1,}\b")
QUALIFIED = re.compile(r"\b[A-Z][A-Za-z0-9]*(?:\.[a-z][A-Za-z0-9]*)+\b")


def identifiers_in(query: str) -> list[str]:
    found = [m.group(1).strip() for m in BACKTICKS.finditer(query)]
    for pattern in (QUALIFIED, CAMEL, SNAKE):
        found.extend(m.group(0) for m in pattern.finditer(query))
    # 去重保序
    seen = set()
    out = []
    for item in found:
        if item not in seen:
            seen.add(item)
            out.append(item)
    return out


def load_questions(path: Path):
    rows = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if line:
            rows.append(json.loads(line))
    return rows


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="scripts/replay-fusion-targets.json")
    ap.add_argument("--per-repo", type=int, default=5)
    args = ap.parse_args()

    picked = []
    for repo, fname in (
        ("cc-switch", "cc-switch-retrieval-benchmark.jsonl"),
        ("flask", "flask-retrieval-benchmark.jsonl"),
    ):
        rows = load_questions(BENCH / fname)
        with_ids = []
        for row in rows:
            ids = identifiers_in(row.get("question") or row.get("query") or "")
            if not ids:
                continue
            expected = row.get("expected_files") or row.get("relevant") or []
            target = expected[0] if expected else None
            if not target:
                continue
            with_ids.append(
                {
                    "repo": repo,
                    "query": row.get("question") or row.get("query"),
                    "target": target,
                    "category": "exact",
                    "identifiers": ids,
                    "category_name": row.get("category", ""),
                }
            )
        # 每种 category 各取前几道，保证覆盖而不是全选同一类
        by_cat = {}
        for item in with_ids:
            by_cat.setdefault(item["category_name"], []).append(item)
        chosen = []
        cats = sorted(by_cat, key=lambda c: -len(by_cat[c]))
        while len(chosen) < args.per_repo and any(by_cat[c] for c in cats):
            for cat in cats:
                if by_cat[cat] and len(chosen) < args.per_repo:
                    chosen.append(by_cat[cat].pop(0))
        picked.extend(chosen)
        print(f"{repo}: {len(with_ids)} queries with identifiers, picked {len(chosen)}")

    Path(args.out).write_text(json.dumps(picked, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {len(picked)} targets to {args.out}")
    for p in picked:
        print(f"  [{p['category_name']:22s}] {p['query'][:50]:52s} ids={p['identifiers'][:2]} -> {p['target']}")


if __name__ == "__main__":
    main()
