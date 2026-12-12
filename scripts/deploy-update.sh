#!/usr/bin/env bash
# Linux 服务器：更新到最新版代码 + PostgreSQL 19 / pgvector 1.0.0。
#
# PG16 -> PG19 是数据库大版本升级：数据目录不兼容，且 PG18+ 镜像把 PGDATA 改为
# /var/lib/postgresql/19/docker、卷挂到 /var/lib/postgresql。本脚本删除 postgres 数据卷，
# 保留 oce_data（配置/tdb）与 redis_data。本项目索引可从源码重建。
set -euo pipefail

DIR="${OCE_DIR:-/opt/oce}"
PROJECT="${OCE_COMPOSE_PROJECT:-$(basename "$DIR")}"
PG_VOLUME="${PROJECT}_postgres_data"
COMPOSE="docker compose -f docker-compose.service.yml"
PORT="${OCE_PORT:-8986}"
cd "$DIR"

echo '== 1. 记录回滚点并备份配置 =='
git rev-parse HEAD > /tmp/oce-before-update.sha
cp -f .env /tmp/oce-before-update.env 2>/dev/null || true
cp -f docker-compose.service.yml /tmp/oce-before-update.compose.yml
echo "   回滚点: $(cat /tmp/oce-before-update.sha)"

echo '== 2. 拉取最新代码 =='
git pull --ff-only origin master

echo '== 3. 构建应用镜像（失败不影响运行中的容器）=='
$COMPOSE build --pull app
$COMPOSE pull postgres redis

echo '== 4. 重建 postgres 数据卷（PG16 -> PG19 不兼容）=='
echo "   待删除卷: $PG_VOLUME"
$COMPOSE down --remove-orphans
docker volume rm "$PG_VOLUME" 2>/dev/null || echo '   卷不存在，跳过'

echo '== 5. 启动全部服务 =='
$COMPOSE up -d

echo '== 6. 验证 =='
$COMPOSE ps
$COMPOSE exec -T postgres psql -U oce -d oce -c "select version();" -c "select extname, extversion from pg_extension where extname = 'vector';"
curl -fsS "http://127.0.0.1:$PORT/health"
curl -fsS "http://127.0.0.1:$PORT/version"
curl -fsS "http://127.0.0.1:$PORT/admin/ui/" >/dev/null
echo '完成：PostgreSQL 19 + pgvector 1.0.0 已就绪。请重新上传代码库以重建索引。'
