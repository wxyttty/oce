#!/usr/bin/env bash
# 基线采集：固定口径跑 flask / cc-switch 各 100 题。
#
# 在有基准仓库和 oce-benchmark 的机器上运行，指向远端服务：
#   ./scripts/capture-baseline.sh <base-url> <api-key> [admin-key]
#
# 环境变量：
#   OCE_BENCHMARK_DIR   oce-benchmark 仓库路径（默认 ../oce-benchmark）
#   产物落在本仓库 bench/runs/baseline-<时间戳>/
set -euo pipefail

BASE_URL="${1:?usage: capture-baseline.sh <base-url> <api-key> [admin-key]}"
API_KEY_ARG="${2:?missing api key}"
ADMIN_KEY_ARG="${3:-$2}"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BENCH_DIR="${OCE_BENCHMARK_DIR:-$REPO_ROOT/../oce-benchmark}"
BENCH_DIR="$(cd "$BENCH_DIR" 2>/dev/null && pwd)" || { echo "找不到 oce-benchmark: $BENCH_DIR"; exit 1; }
OUT_DIR="$REPO_ROOT/bench/runs/baseline-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT_DIR"

command -v uv >/dev/null || { echo '需要 uv（brew install uv 或见 docs）'; exit 1; }

echo '== 服务身份 =='
curl -fsS --max-time 10 "$BASE_URL/version" | tee "$OUT_DIR/version.json"; echo
git -C "$REPO_ROOT" rev-parse --short HEAD > "$OUT_DIR/service-repo.txt" 2>/dev/null || true
git -C "$BENCH_DIR" rev-parse --short HEAD > "$OUT_DIR/benchmark-repo.txt" 2>/dev/null || true

fetch_admin () {
  local path="$1" file="$2"
  curl -fsS --max-time 15 -H "Authorization: Bearer $ADMIN_KEY_ARG" "$BASE_URL$path" \
    > "$OUT_DIR/$file" 2>/dev/null || { echo "  (跳过 $path)"; rm -f "$OUT_DIR/$file"; }
}
echo '== 索引规模 =='
fetch_admin /admin/reports/storage storage.json
fetch_admin /admin/reports/index-inventory index-inventory.json
fetch_admin /admin/queue queue.json
fetch_admin /admin/credentials/runtime embedding-runtime.json

run_case () {
  local repo="$1" queries="$2" label="$3"
  echo
  echo "== 评测 ${label}（首次全量上传）=="
  ( cd "$BENCH_DIR" && \
    API_KEY="$API_KEY_ARG" uv run python scripts/run_retrieval_eval.py \
      --base-url "$BASE_URL" \
      --repo-root "$BENCH_DIR/repos/$repo" \
      --queries "$BENCH_DIR/benchmarks/$queries" \
      --output "$OUT_DIR/$label.md" \
      --json-output "$OUT_DIR/$label.json" \
      --config-label "baseline-pg19-pgvector1.0" \
      --service-build "$(cat "$OUT_DIR/service-repo.txt" 2>/dev/null || echo unknown)" )
}

run_case flask flask-retrieval-benchmark.jsonl flask
run_case cc-switch cc-switch-retrieval-benchmark.jsonl cc-switch

echo
echo "== 完成: $OUT_DIR =="
ls -la "$OUT_DIR"
