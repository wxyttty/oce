#!/usr/bin/env bash
# 基线采集：固定口径跑 flask / cc-switch 各 100 题，并记录服务端版本与索引规模。
#
# 用法：
#   ./scripts/capture-baseline.sh <base-url> <api-key> [admin-key]
# 产物：bench/runs/baseline-<时间戳>/（md + json + 环境快照）
set -euo pipefail

BASE_URL="${1:?usage: capture-baseline.sh <base-url> <api-key> [admin-key]}"
API_KEY_ARG="${2:?missing api key}"
ADMIN_KEY_ARG="${3:-$2}"

BENCH_DIR="${OCE_BENCHMARK_DIR:-../oce-benchmark}"
OUT_DIR="bench/runs/baseline-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT_DIR"

echo '== 记录服务身份与索引规模 =='
curl -fsS "$BASE_URL/version" | tee "$OUT_DIR/version.json"; echo
curl -fsS -H "Authorization: Bearer $ADMIN_KEY_ARG" \
  "$BASE_URL/admin/reports/storage" > "$OUT_DIR/storage.json" 2>/dev/null || echo '  (storage 报表不可用)'
curl -fsS -H "Authorization: Bearer $ADMIN_KEY_ARG" \
  "$BASE_URL/admin/reports/index-inventory" > "$OUT_DIR/index-inventory.json" 2>/dev/null || true
curl -fsS -H "Authorization: Bearer $ADMIN_KEY_ARG" \
  "$BASE_URL/admin/queue" > "$OUT_DIR/queue.json" 2>/dev/null || true

git -C "$BENCH_DIR" rev-parse --short HEAD > "$OUT_DIR/benchmark-repo.txt" 2>/dev/null || true
git -C . rev-parse --short HEAD > "$OUT_DIR/service-repo.txt" 2>/dev/null || true

run_case () {
  local repo="$1" queries="$2" label="$3"
  echo "== 评测 $label =="
  ( cd "$BENCH_DIR" && \
    API_KEY="$API_KEY_ARG" uv run python scripts/run_retrieval_eval.py \
      --base-url "$BASE_URL" \
      --repo-root "repos/$repo" \
      --queries "benchmarks/$queries" \
      --output "$OLDPWD/$OUT_DIR/$label.md" \
      --json-output "$OLDPWD/$OUT_DIR/$label.json" \
      --config-label "baseline-pg19-pgvector1.0" \
      --service-build "$(cat "$OLDPWD/$OUT_DIR/service-repo.txt")" )
}

# 首次运行必须全量上传，不要加 --reuse-index
run_case flask flask-retrieval-benchmark.jsonl flask
run_case cc-switch cc-switch-retrieval-benchmark.jsonl cc-switch

echo '== 完成 =='
echo "产物: $OUT_DIR"
ls -la "$OUT_DIR"

echo
echo '关键口径（写入基线时同时记录）：'
echo '  - PostgreSQL 19 + pgvector 1.0.0'
echo '  - VECTOR_BACKEND=pgvector，PGVECTOR_LEXICAL 取 .env 实际值'
echo '  - EMBED_MODEL / EMBED_DIMENSIONS 取 .env 实际值'
echo '  - 两个基准仓库固定 commit（metadata.json 锁定）'
