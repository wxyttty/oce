#!/usr/bin/env python3
"""用 csp 的口径评测 OCE：semble 标注 + 固定 commit + NDCG@10。

与 csp-bench 的差异只在检索端：目标是 HTTP 上的 OCE。
指标逐字对齐 csp benchmarks/src/metrics.rs：
- 每个 primary/secondary 目标独立计数，relevance 为 1；
- 返回片段与目标行区间重叠才算命中；
- 同 rank 多个目标只算一次。

语料由 csp 的 bench 缓存提供（~/.csp/bench/repos）或本脚本按 repos.json
的 revision 浅克隆。先抽样几个仓库，确认链路后再扩。
"""

from __future__ import annotations

import argparse
import asyncio
import json
import math
import subprocess
import sys
import time
from pathlib import Path

import httpx

BENCH_SCRIPTS = None


def load_bench_helpers(benchmark_dir: Path):
    sys.path.insert(0, str(benchmark_dir / "scripts"))
    from run_retrieval_eval import (  # noqa: E402
        iter_source_blobs,
        make_batches,
        upload_batch,
        wait_for_embedding_complete,
    )

    return iter_source_blobs, make_batches, upload_batch, wait_for_embedding_complete


def parse_target(raw):
    if isinstance(raw, str):
        return {"path": raw, "start": None, "end": None}
    return {
        "path": raw["path"],
        "start": raw.get("start_line"),
        "end": raw.get("end_line"),
    }


def path_matches(file_path: str, target_path: str) -> bool:
    file = file_path.replace("\\", "/")
    target = target_path.replace("\\", "/")
    return file == target or file.endswith("/" + target) or target.endswith("/" + file)


def parse_hits(formatted: str):
    hits = []
    current = None
    for line in formatted.splitlines():
        if line.startswith("<related_symbols"):
            break
        if line.startswith("Path: "):
            if current and current["start"] is not None:
                hits.append(current)
            current = {"path": line[6:].strip(), "start": None, "end": None}
        elif line.startswith("Lines: ") and current is not None:
            bounds = line[7:].strip().split("-")
            if len(bounds) == 2 and all(b.isdigit() for b in bounds):
                current["start"] = int(bounds[0])
                current["end"] = int(bounds[1])
    if current and current["start"] is not None:
        hits.append(current)
    return hits


def target_rank(hits, target) -> int | None:
    for index, hit in enumerate(hits, 1):
        if not path_matches(hit["path"], target["path"]):
            continue
        if target["start"] is None or target["end"] is None:
            return index
        if not (hit["end"] < target["start"] or hit["start"] > target["end"]):
            return index
    return None


def ndcg_at_k(ranks, n_relevant: int, k: int = 10) -> float:
    if n_relevant == 0:
        return 0.0
    relevances = [0.0] * k
    for rank in ranks:
        if 1 <= rank <= k:
            relevances[rank - 1] = 1.0
    ideal = sum(1.0 / math.log2(i + 2) for i in range(min(k, n_relevant)))
    if ideal <= 0.0:
        return 0.0
    dcg = sum(rel / math.log2(i + 2) for i, rel in enumerate(relevances))
    return dcg / ideal


def ensure_checkout(spec: dict, corpus_root: Path) -> Path:
    checkout = corpus_root / "repos" / spec["name"]
    if (checkout / ".git").exists():
        head = subprocess.run(
            ["git", "-C", str(checkout), "rev-parse", "HEAD"],
            capture_output=True, text=True,
        ).stdout.strip()
        if head == spec["revision"]:
            return checkout
        print(f"  revision mismatch for {spec['name']}: {head[:12]} != {spec['revision'][:12]}")
    if not checkout.exists():
        checkout.mkdir(parents=True)
        subprocess.run(["git", "-C", str(checkout), "init", "-q"], check=True)
        subprocess.run(
            ["git", "-C", str(checkout), "remote", "add", "origin", spec["url"]],
            check=True,
        )
    fetch = subprocess.run(
        ["git", "-C", str(checkout), "fetch", "--depth", "1", "origin", spec["revision"]],
        capture_output=True, text=True,
    )
    if fetch.returncode != 0:
        print(f"  shallow fetch of {spec['revision'][:12]} failed, retrying full fetch")
        subprocess.run(["git", "-C", str(checkout), "fetch", "origin"], check=True)
    subprocess.run(
        ["git", "-C", str(checkout), "checkout", "-q", spec["revision"]],
        check=True,
    )
    return checkout


async def evaluate_repo(
    spec, tasks, corpus_root, base_url, headers, benchmark_dir, top_k=10
):
    iter_source_blobs, make_batches, upload_batch, wait_for_embedding_complete = (
        load_bench_helpers(benchmark_dir)
    )
    checkout = ensure_checkout(spec, corpus_root)
    root = checkout / spec["benchmark_root"] if spec.get("benchmark_root") else checkout
    print(f"  indexing {spec['name']} from {root}")

    names: list[str] = []
    skipped: list[str] = []
    async with httpx.AsyncClient(base_url=base_url, timeout=600.0) as client:
        batches = list(make_batches(iter_source_blobs(root)))
        for batch in batches:
            names.extend(await upload_batch(client, headers, batch, skipped))
        await wait_for_embedding_complete(client, headers, names, timeout=3600)
        print(f"  indexed blobs={len(names)} skipped={len(skipped)}")

        ranks_by_task = []
        latencies = []
        for task in tasks:
            started = time.perf_counter()
            response = await client.post(
                "/agents/codebase-retrieval",
                headers=headers,
                json={
                    "information_request": task["query"],
                    "blobs": {"added_blobs": names, "deleted_blobs": []},
                },
            )
            response.raise_for_status()
            formatted = response.json()["formatted_retrieval"]
            latencies.append((time.perf_counter() - started) * 1000)
            hits = parse_hits(formatted)[:top_k]
            targets = [parse_target(t) for t in task["relevant"] + task["secondary"]]
            ranks = []
            for target in targets:
                rank = target_rank(hits, target)
                if rank is not None:
                    ranks.append(rank)
            ranks_by_task.append(
                {
                    "query": task["query"],
                    "category": task.get("category", "unknown"),
                    "ranks": ranks,
                    "n_relevant": len(targets),
                    "ndcg10": ndcg_at_k(ranks, len(targets), 10),
                    "ndcg5": ndcg_at_k(ranks, len(targets), 5),
                }
            )
    return ranks_by_task, latencies, len(names), skipped


def summarize(rows):
    total = len(rows)
    ndcg10 = sum(r["ndcg10"] for r in rows) / total if total else 0.0
    ndcg5 = sum(r["ndcg5"] for r in rows) / total if total else 0.0
    by_category = {}
    for row in rows:
        by_category.setdefault(row["category"], []).append(row["ndcg10"])
    return {
        "queries": total,
        "ndcg10": round(ndcg10, 4),
        "ndcg5": round(ndcg5, 4),
        "byCategory": {
            key: round(sum(values) / len(values), 4)
            for key, values in sorted(by_category.items())
        },
    }


async def run(args):
    corpus_root = Path(args.corpus_root).expanduser()
    annotations = Path(args.annotations)
    specs = {spec["name"]: spec for spec in json.loads(Path(args.repos_json).read_text())}
    bench_dir = Path(args.benchmark_dir)
    headers = {"Authorization": f"Bearer {args.api_key}"}

    results = {}
    started = time.perf_counter()
    for name in args.repos:
        spec = specs[name]
        tasks = json.loads((annotations / f"{name}.json").read_text())
        print(f"[{name}] tasks={len(tasks)}")
        rows, latencies, blobs, skipped = await evaluate_repo(
            spec,
            tasks,
            corpus_root,
            args.base_url,
            headers,
            bench_dir,
            top_k=args.top_k,
        )
        summary = summarize(rows)
        summary["blobs"] = blobs
        summary["p50Ms"] = int(sorted(latencies)[len(latencies) // 2]) if latencies else 0
        summary["skipped"] = skipped[:5]
        results[name] = {
        "summary": summary,
        "rows": rows,
        "queries": len(rows),
    }
        print(
            f"[{name}] ndcg@10={summary['ndcg10']:.4f} "
            f"ndcg@5={summary['ndcg5']:.4f} blobs={blobs} p50={summary['p50Ms']}ms"
        )

    overall_rows = [row for repo in results.values() for row in repo["queries"]]
    overall = summarize(overall_rows)
    payload = {
        "engine": "oce",
        "datasetId": "semble@22a6c4c",
        "baseUrl": args.base_url,
        "config": args.config_label,
        "elapsedSeconds": round(time.perf_counter() - started, 1),
        "overall": overall,
        "repos": {name: data["summary"] for name, data in results.items()},
        "detail": results,
    }
    Path(args.json_output).write_text(
        json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8"
    )

    lines = [
        "# OCE on semble annotations (csp methodology)",
        "",
        f"- Engine: oce @ {args.base_url}",
        f"- Config: {args.config_label}",
        f"- Repos: {', '.join(args.repos)}",
        "",
        "| Repo | Queries | nDCG@10 | nDCG@5 | Blobs | p50 ms |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for name, data in results.items():
        s = data["summary"]
        lines.append(
            f"| {name} | {s['queries']} | {s['ndcg10']:.4f} | {s['ndcg5']:.4f} | "
            f"{s['blobs']} | {s['p50Ms']} |"
        )
    lines.append(
        f"| **all** | {overall['queries']} | {overall['ndcg10']:.4f} | "
        f"{overall['ndcg5']:.4f} | | |"
    )
    Path(args.output).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"overall ndcg@10={overall['ndcg10']:.4f} over {overall['queries']} queries")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--corpus-root", default="~/.csp/bench")
    parser.add_argument(
        "--annotations",
        default="../code-search/benchmarks/annotations",
    )
    parser.add_argument(
        "--repos-json", default="../code-search/benchmarks/repos.json"
    )
    parser.add_argument(
        "--benchmark-dir", default="../oce-benchmark"
    )
    parser.add_argument("--repos", nargs="+", default=["axum", "flask", "httpx"])
    parser.add_argument("--base-url", default="http://127.0.0.1:8986")
    parser.add_argument("--api-key", required=True)
    parser.add_argument("--top-k", type=int, default=10)
    parser.add_argument("--config-label", default="semble-ndcg")
    parser.add_argument("--output", required=True)
    parser.add_argument("--json-output", required=True)
    args = parser.parse_args()
    asyncio.run(run(args))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
