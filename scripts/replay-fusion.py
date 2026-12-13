#!/usr/bin/env python3
"""融合回放：比较「当前 max 合并」与「条件 exact 优先」两种方案。

输入：OCE_CAPTURE_DIR/candidates.jsonl（由服务端 capture 模块写出，含各来源融合前候选）。
输出：每题在两种方案下的 top-10 与目标命中差异摘要。

用法（开发机）：
  python3 scripts/replay-fusion.py --capture /tmp/oce-capture/candidates.jsonl \
      --targets scripts/replay-fusion-targets.json
"""
from __future__ import annotations

import argparse
import json
import sys

RRF_K = 60.0


def load_capture(path):
    rows = []
    with open(path) as fh:
        for line in fh:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def key(c):
    return (c["hash"], c["blob"], c["start"], c["end"])


def rank_fuse(sources):
    """纯名次 RRF 融合（不做原始分数比较）。"""
    fused = {}
    for name, cands in sources.items():
        for c in cands:
            fused.setdefault(key(c), []).append((name, c["rank"], c["score"], c))
    scored = []
    for k, entries in fused.items():
        best_rank = min(e[1] for e in entries)
        rrf = sum(1.0 / (RRF_K + e[1]) for e in entries)
        max_score = max(e[2] for e in entries)
        scored.append((k, rrf, max_score, entries))
    scored.sort(key=lambda x: (-x[1], -x[2]))
    return scored


def merge_max(sources):
    """当前实现：exact 与 semantic 同 key 取分数 max，其余按名次 RRF。"""
    semantic = {n: c for n, c in sources.items() if n.startswith("recall")}
    exact = sources.get("exact", [])
    base = rank_fuse(semantic)
    best = {k: (rrf, score) for k, rrf, score, _ in base}
    for c in exact:
        k = key(c)
        if k in best:
            rrf, score = best[k]
            if c["score"] > score:
                best[k] = (rrf, c["score"])
        else:
            # 仅 exact 命中：按 exact 自身名次给 RRF
            best[k] = (1.0 / (RRF_K + c["rank"]), c["score"])
    return sorted(best.items(), key=lambda kv: (-kv[1][0], -kv[1][1]))


def merge_conditional_exact(sources, symbol_like):
    """条件 exact 优先：符号定位题精确分照用，其余查询不让硬编码 exact 分与语义分直接竞争。"""
    semantic = {n: c for n, c in sources.items() if n.startswith("recall")}
    exact = sources.get("exact", [])
    base = rank_fuse(semantic)
    best = {k: (rrf, score) for k, rrf, score, _ in base}
    for c in exact:
        k = key(c)
        if symbol_like:
            if k in best:
                rrf, score = best[k]
                if c["score"] > score:
                    best[k] = (rrf, c["score"])
            else:
                best[k] = (1.0 / (RRF_K + c["rank"]), c["score"])
        else:
            # 非符号题：exact 命中只贡献名次分，分数压到语义最高分之下
            rrf = 1.0 / (RRF_K + c["rank"])
            if k in best:
                prev_rrf, prev_score = best[k]
                best[k] = (prev_rrf + rrf, prev_score)
            else:
                best[k] = (rrf, 0.0)
    return sorted(best.items(), key=lambda kv: (-kv[1][0], -kv[1][1]))


def hit_rank(ordered, targets):
    for index, (k, _) in enumerate(ordered[:10]):
        path = k[1] and None
        # key 是 (hash, blob, start, end)；用捕获里的 path 需要反查
        del path
    return None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--capture", required=True)
    ap.add_argument("--targets", required=True)
    args = ap.parse_args()

    rows = load_capture(args.capture)
    targets = json.load(open(args.targets))
    print(f"captured queries={len(rows)} targets={len(targets)}")

    by_query = {}
    for row in rows:
        by_query.setdefault(row["query"], []).append(row)

    for query, entries in by_query.items():
        spec = next((t for t in targets if t["query"].lower() == query.lower()), None)
        if spec is None:
            continue
        # 同一 query 可能被捕获多次（多路召回各一行），合并所有来源
        sources = {}
        path_of = {}
        for entry in entries:
            for src in entry["sources"]:
                bucket = sources.setdefault(src["name"], [])
                seen = {(c["hash"], c["blob"], c["start"], c["end"]) for c in bucket}
                for c in src["candidates"]:
                    k = (c["hash"], c["blob"], c["start"], c["end"])
                    path_of[k] = c["path"]
                    if k not in seen:
                        bucket.append(c)
                        seen.add(k)
        # 符号定位题（symbol_location / component_location）才允许 exact 分直接参与竞争；
        # 其余类别走条件路径。
        cat = (spec.get("category_name") or "").lower()
        symbol_like = "symbol" in cat or "component_location" in cat
        a = merge_max(sources)
        b = merge_conditional_exact(sources, symbol_like)
        ta = [path_of.get(k, "?") for k, _ in a[:10]]
        tb = [path_of.get(k, "?") for k, _ in b[:10]]
        want = spec["target"]
        print(f"\n=== {query[:60]}")
        print(f"  target={want} symbol_like={symbol_like}")
        print(f"  max:  rank={next((i+1 for i,p in enumerate(ta) if p.endswith(want)), None)}")
        print(f"  cond: rank={next((i+1 for i,p in enumerate(tb) if p.endswith(want)), None)}")
        if ta != tb:
            print(f"  top10 differs: {[p.split('/')[-1] for p in ta[:5]]} -> {[p.split('/')[-1] for p in tb[:5]]}")


if __name__ == "__main__":
    main()
