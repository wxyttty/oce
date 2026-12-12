#!/usr/bin/env bash
# 冒烟：抽 10 题（每类 1 题）验证评测链路，不用于打分基线。
# 用法：API_KEY=<key> ./scripts/smoke-baseline.sh http://192.168.8.180:8986
set -euo pipefail
BASE_URL="${1:?usage: API_KEY=... smoke-baseline.sh <base-url>}"
: "${API_KEY:?请先 export API_KEY=<测试 key>}"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BENCH_DIR="$(cd "${OCE_BENCHMARK_DIR:-$REPO_ROOT/../oce-benchmark}" && pwd)"
OUT_DIR="$REPO_ROOT/bench/runs/smoke-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT_DIR"

python3 - "$BENCH_DIR" "$OUT_DIR" <<'PY'
import collections, json, sys
bench, out = sys.argv[1], sys.argv[2]
rows=[json.loads(l) for l in open(f"{bench}/benchmarks/flask-retrieval-benchmark.jsonl",encoding="utf-8-sig") if l.strip()]
by=collections.defaultdict(list)
for r in rows: by[r["category"]].append(r)
sample=[by[c][0] for c in sorted(by)]
path=f"{out}/flask-sample10.jsonl"
with open(path,"w",encoding="utf-8") as f:
    for r in sample: f.write(json.dumps(r,ensure_ascii=False)+"\n")
print(f"sample: {len(sample)} 题 -> {path}")
PY

cd "$BENCH_DIR"
uv run python scripts/run_retrieval_eval.py \
  --base-url "$BASE_URL" \
  --repo-root "$BENCH_DIR/repos/flask" \
  --queries "$OUT_DIR/flask-sample10.jsonl" \
  --output "$OUT_DIR/flask-sample10.md" \
  --json-output "$OUT_DIR/flask-sample10.json" \
  --config-label smoke

echo "完成: $OUT_DIR"
