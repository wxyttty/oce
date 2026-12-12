#!/usr/bin/env python3
"""用 oce-benchmark 的口径给 csp 打分（Top-1 + nDCG@10）。

csp 的结果是 chunk 列表，按首次出现顺序去重成文件序列，再复用
run_retrieval_eval.score_query，保证与 OCE 基线同一评分函数。
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument('--benchmark-dir', required=True, help='oce-benchmark 仓库路径')
    parser.add_argument('--repo-root', required=True)
    parser.add_argument('--queries', required=True)
    parser.add_argument('--index', required=True)
    parser.add_argument('--output', required=True)
    parser.add_argument('--json-output', required=True)
    parser.add_argument('--config-label', default='csp')
    parser.add_argument('--top-k', type=int, default=10)
    args = parser.parse_args()

    sys.path.insert(0, str(Path(args.benchmark_dir) / 'scripts'))
    from run_retrieval_eval import load_queries, score_query  # noqa: E402

    version = subprocess.run(['csp', '--version'], capture_output=True, text=True).stdout.strip()
    rows = []
    started = time.perf_counter()
    for query in load_queries(Path(args.queries)):
        qid = query.get('id') or query.get('query_id')
        t0 = time.perf_counter()
        proc = subprocess.run(
            ['csp', 'search', query['query'], '--index', args.index,
             '--top-k', str(args.top_k), '--max-snippet-lines', '0'],
            capture_output=True, text=True, timeout=120,
        )
        elapsed_ms = int((time.perf_counter() - t0) * 1000)
        paths: list[str] = []
        seen: set[str] = set()
        if proc.returncode == 0 and proc.stdout.strip():
            try:
                data = json.loads(proc.stdout)
            except json.JSONDecodeError:
                data = {}
            for item in data.get('results', []):
                path = (item.get('file_path') or '').replace('\\', '/')
                if path and path not in seen:
                    seen.add(path)
                    paths.append(path)
        formatted = '\n'.join(f'Path: {p}' for p in paths)
        top_paths, top1, ndcg = score_query(query, formatted)
        rows.append({
            'id': qid,
            'category': query.get('category', 'unknown'),
            'top1': top1,
            'ndcg': round(ndcg, 6),
            'elapsed_ms': elapsed_ms,
            'top_paths': top_paths,
            'error': None if proc.returncode == 0 else proc.stderr.strip()[:200],
        })
        print(f"  {qid}: top1={top1} ndcg={ndcg:.3f} [{elapsed_ms}ms]")

    total = sum(r['top1'] + r['ndcg'] for r in rows)
    top1_sum = sum(r['top1'] for r in rows)
    ndcg_mean = statistics.mean([r['ndcg'] for r in rows]) if rows else 0.0
    elapsed = [r['elapsed_ms'] for r in rows]
    elapsed_sorted = sorted(elapsed)

    by_cat: dict[str, list[dict]] = {}
    for r in rows:
        by_cat.setdefault(r['category'], []).append(r)

    lines = [
        '# csp Retrieval Evaluation',
        '',
        f'- csp: {version}',
        f'- Index: {args.index}',
        f'- Queries: {len(rows)}',
        f'- Config: {args.config_label}',
        '',
        '## Total',
        '',
        '| Points | Top-1 | Mean nDCG@10 | Score % |',
        '|---:|---:|---:|---:|',
        f'| {total:.2f} / {len(rows)*2} | {top1_sum} / {len(rows)} ({100*top1_sum/len(rows):.1f}%) | {ndcg_mean:.3f} | {100*total/(len(rows)*2):.1f}% |',
        '',
        f'- p50 {elapsed_sorted[len(elapsed_sorted)//2]} ms, p90 {elapsed_sorted[int(len(elapsed_sorted)*0.9)-1]} ms',
        '',
        '## Categories',
        '',
        '| Category | Top-1 | Mean nDCG@10 | Points |',
        '|---|---:|---:|---:|',
    ]
    for cat in sorted(by_cat):
        items = by_cat[cat]
        t1 = sum(i['top1'] for i in items)
        nd = statistics.mean([i['ndcg'] for i in items])
        pts = sum(i['top1'] + i['ndcg'] for i in items)
        lines.append(f'| {cat} | {t1} / {len(items)} | {nd:.3f} | {pts:.2f} / {len(items)*2} |')
    Path(args.output).write_text('\n'.join(lines) + '\n', encoding='utf-8')

    payload = {
        'tool': 'csp',
        'version': version,
        'index': args.index,
        'config': args.config_label,
        'queries': rows,
        'total': total,
        'top1': top1_sum,
        'ndcgMean': ndcg_mean,
        'elapsedMs': {'p50': elapsed_sorted[len(elapsed_sorted)//2], 'p90': elapsed_sorted[int(len(elapsed_sorted)*0.9)-1]},
    }
    Path(args.json_output).write_text(json.dumps(payload, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(f"total={total:.2f}/{len(rows)*2} top1={top1_sum}/{len(rows)} ndcg={ndcg_mean:.3f} wall={time.perf_counter()-started:.1f}s")
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
