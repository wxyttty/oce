#!/usr/bin/env python3
"""HyDE 池内重排测试：目标在既有召回池里的名次，用原查询 vs HyDE vs 两者 RRF。

零嵌入成本：候选来自 /tmp/candidates.jsonl 的 recall_0，向量直接从库里取。

用法（服务器）：
  python3 scripts/hyde-rank.py --hyde /tmp/hyde-result.json --capture /tmp/candidates.jsonl \
    --psql "sudo docker compose -f docker-compose.service.yml exec -T postgres psql -U oce -d oce -t -A"
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shlex
import subprocess
from pathlib import Path

RRF_K = 60.0


def vec_literal(values: list[float]) -> str:
    return "[" + ",".join(f"{v:.8g}" for v in values) + "]"


def psql_query(prefix: list[str], sql: str) -> list[str]:
    proc = subprocess.run(prefix + ["-c", sql], capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(f"psql 失败: {proc.stderr[:300]}")
    return [line for line in proc.stdout.splitlines() if line.strip()]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--hyde", default="/tmp/hyde-result.json")
    ap.add_argument("--capture", default="/tmp/candidates.jsonl")
    ap.add_argument("--psql", required=True)
    ap.add_argument("--pool", type=int, default=120)
    args = ap.parse_args()

    prefix = shlex.split(args.psql)
    hyde = {item["query"]: item for item in json.loads(Path(args.hyde).read_text())}
    capture = {}
    for line in Path(args.capture).read_text().splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        capture[row["query"]] = row

    print(f"{'query':42s} {'n':>3s} {'q':>4s} {'hyde':>5s} {'rrf':>4s}")
    for query, spec in hyde.items():
        row = capture.get(query)
        if row is None or not spec.get("q_vec"):
            print(f"{query[:40]:42s}   (无候选或无向量)")
            continue
        pool = next((s["candidates"] for s in row["sources"] if s["name"] == "recall_0"), [])
        if not pool:
            print(f"{query[:40]:42s}   (recall_0 为空)")
            continue
        # chunk_id = sha256(blob_name\ncontent_hash\nstart:end)
        ids = [
            hashlib.sha256(
                f"{c['blob']}\n{c['hash']}\n{c['start']}:{c['end']}".encode()
            ).hexdigest()
            for c in pool
        ]
        id_list = ",".join(f"'{i}'" for i in ids)
        sql = (
            "SELECT chunk_id, "
            f"(1 - (embedding <=> '{vec_literal(spec['q_vec'])}'::vector))::float8, "
            f"(1 - (embedding <=> '{vec_literal(spec['h_vec'])}'::vector))::float8 "
            f"FROM chunk_vectors WHERE chunk_id IN ({id_list})"
        )
        rows = psql_query(prefix, sql)
        scored = {}
        for line in rows:
            parts = line.split("|")
            if len(parts) != 3:
                continue
            scored[parts[0]] = (float(parts[1]), float(parts[2]))
        if not scored:
            print(f"{query[:40]:42s}   (无向量返回)")
            continue

        target = spec["target"]
        path_of = {ids[i]: pool[i]["path"] for i in range(len(pool))}

        def rank_by(key) -> int | None:
            ordered = sorted(scored, key=lambda cid: -key(cid))
            for pos, cid in enumerate(ordered[:10]):
                if path_of.get(cid, "").endswith(target):
                    return pos + 1
            return None

        def rrf_score(cid):
            by_q = sorted(scored, key=lambda c: -scored[c][0])
            by_h = sorted(scored, key=lambda c: -scored[c][1])
            return 1.0 / (RRF_K + by_q.index(cid)) + 1.0 / (RRF_K + by_h.index(cid))

        rq = rank_by(lambda cid: scored[cid][0])
        rh = rank_by(lambda cid: scored[cid][1])
        rr = rank_by(rrf_score)
        fmt = lambda v: "-" if v is None else str(v)
        print(f"{query[:40]:42s} {len(scored):3d} {fmt(rq):>4s} {fmt(rh):>5s} {fmt(rr):>4s}")


if __name__ == "__main__":
    main()
