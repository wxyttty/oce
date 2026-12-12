#!/usr/bin/env bash
# 诊断并修复 PostgreSQL 卷布局（PG16 旧卷 vs PG19 新挂载点）。
#
# 旧 compose 把卷挂在 /var/lib/postgresql/data，卷根就是 PGDATA；
# PG18+ 镜像把 K 挂在 /var/lib/postgresql，PGDATA 是其下的 <major>/docker。
# 若卷根有 PG_VERSION，PG19 entrypoint 会判定为“未升级的旧数据”并拒绝启动。
set -euo pipefail

DIR="${OCE_DIR:-/opt/oce}"
PROJECT="${OCE_COMPOSE_PROJECT:-$(basename "$DIR")}"
VOL="${PROJECT}_postgres_data"
cd "$DIR"

echo "卷: $VOL"
docker volume inspect "$VOL" >/dev/null 2>&1 || { echo '卷不存在，说明是新部署，直接 up -d 即可'; exit 1; }

echo '== 卷根内容 =='
docker run --rm -v "$VOL":/v alpine sh -c 'ls -A /v | head -20; echo ---; cat /v/PG_VERSION 2>/dev/null || echo "(无 PG_VERSION：不是旧 PGDATA 布局)"'

echo
echo '若上面显示 PG_VERSION（且是 16 等旧主版本号），说明是旧版卷，需要重建：'
echo "  docker compose -f docker-compose.service.yml down"
echo "  docker volume rm $VOL"
echo "  docker compose -f docker-compose.service.yml up -d"
