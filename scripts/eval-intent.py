#!/usr/bin/env python3
"""离线评测意图分类模型：同一提示词、200 条真实查询、只看标签与延迟。

用途：在把 `RETRIEVAL_INTENT_CLASSIFICATION_ENABLED` 打开之前，先确认
本地模型（OpenAI 兼容端点）能稳定返回 S/C/R/P/F/O/M 且延迟可接受。
不调用 OCE 服务，不写索引。
"""

from __future__ import annotations

import argparse
import json
import statistics
import time
from pathlib import Path

import httpx

# 与 oce-app/src/container.rs 的 INTENT_SYSTEM_PROMPT 保持一致（小模型对提示词结构敏感）
SYSTEM_PROMPT = "You are an expert at classifying the intent of code-search queries. Task: label the query and return only a single letter (S/C/R/P/F/O/M).\n\nClassification rules (in priority order):\n\n1. A concrete code symbol is present (backticked `func`, snake_case, CamelCase, :: paths):\n   - Asks \"where is it defined\" / \"implementation location\" / \"source\" / \"which file defines it\" / \"where is the function\" → S\n   - Asks \"what does it register\" / \"what does it contain\" (querying the symbol's contents) → S\n   - Asks \"in which files is it used\" / \"usage locations\" (static reference lookup) → S\n   - Asks \"full call chain\" / \"from X to Y\" / \"call path\" / \"how is it triggered\" / \"how is it used\" / \"front-to-back-end\" → C\n   - Asks \"how to call it\" / \"how to use it\" / \"API usage\" (single-point lookup, no flow words) → R\n\n2. No concrete symbol, but a filename/extension is present:\n   - An explicit filename (.toml/.json/.rs) or \"where is the config file\" → P\n\n3. No concrete symbol and no filename:\n   - Asks about \"architecture\" / \"mechanism\" / \"scheduling\" / \"event handling\" / \"state management\" / \"front-back-end interaction\" → O\n   - Asks \"how is it handled\" / \"where is the logic\" / \"where is it implemented\" (functional description) → F\n   - Asks about \"the definition of X\" but X is not a concrete symbol (e.g. \"error types\") → F\n   - Asks about \"front-back-end\" / cross-language types or data flow (no concrete symbol) → O\n   - Multiple \"and\" / \"as well as\" / \"plus\" conditions → M\n\nImportant:\n- Symbols take priority! \"`func` in file.rs\" is still S, not P.\n- R vs C is about scope: single-point API usage = R, multi-step flow = C.\n- For \"definition\", check whether a concrete symbol is present: with a symbol = S, without = F."

USER_TEMPLATE = "\nQuery: {query}\nLabel:"

VALID = set("SCRPFOM")


def load_queries(path: Path):
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        if line.strip():
            yield json.loads(line)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--queries", nargs="+", required=True)
    parser.add_argument("--base-url", required=True, help="OpenAI 兼容端点，如 http://host:8000/v1")
    parser.add_argument("--model", required=True)
    parser.add_argument("--api-key", default="EMPTY")
    parser.add_argument("--timeout", type=float, default=10.0)
    parser.add_argument("--json-output", required=True)
    args = parser.parse_args()

    rows = []
    labels: dict[str, int] = {}
    invalid = 0
    started = time.perf_counter()
    with httpx.Client(base_url=args.base_url, timeout=args.timeout) as client:
        for path in args.queries:
            for query in load_queries(Path(path)):
                t0 = time.perf_counter()
                response = client.post(
                    "/chat/completions",
                    headers={"Authorization": f"Bearer {args.api_key}"},
                    json={
                        "model": args.model,
                        "messages": [
                            {"role": "system", "content": SYSTEM_PROMPT},
                            {"role": "user", "content": USER_TEMPLATE.replace("{query}", query["query"])},
                        ],
                        "temperature": 0,
                        "max_tokens": 2,
                    },
                )
                elapsed = int((time.perf_counter() - t0) * 1000)
                label = ""
                if response.status_code == 200:
                    label = (response.json()["choices"][0]["message"]["content"] or "").strip()[:1].upper()
                if label not in VALID:
                    invalid += 1
                else:
                    labels[label] = labels.get(label, 0) + 1
                rows.append(
                    {
                        "id": query.get("id") or query.get("query_id"),
                        "category": query.get("category", "unknown"),
                        "query": query["query"],
                        "label": label,
                        "elapsedMs": elapsed,
                        "status": response.status_code,
                    }
                )
                print(f"  {rows[-1]['id']}: {label or '?'} [{elapsed}ms] {query['query'][:40]}")

    elapsed_all = sorted(row["elapsedMs"] for row in rows)
    p50 = statistics.median(elapsed_all) if elapsed_all else 0
    p95 = elapsed_all[int(len(elapsed_all) * 0.95) - 1] if elapsed_all else 0
    by_category: dict[str, dict[str, int]] = {}
    for row in rows:
        bucket = by_category.setdefault(row["category"], {})
        bucket[row["label"] or "?"] = bucket.get(row["label"] or "?", 0) + 1

    payload = {
        "model": args.model,
        "queries": len(rows),
        "invalid": invalid,
        "labels": labels,
        "p50Ms": p50,
        "p95Ms": p95,
        "wallSeconds": round(time.perf_counter() - started, 1),
        "byCategory": by_category,
        "rows": rows,
    }
    Path(args.json_output).write_text(
        json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    print(
        f"queries={len(rows)} invalid={invalid} p50={p50}ms p95={p95}ms "
        f"labels={labels}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
