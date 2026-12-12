#!/usr/bin/env bash
# Linux 服务器：更新到最新版代码 + PostgreSQL 19 / pgvector 1.0.0。
# 注意：PG19 数据目录与 PG16 不兼容；本项目可重建索引，脚本会重建 postgres_data 卷。
set -euo pipefail

DIR="${OCE_DIR:-/opt/oce}"
PROJECT="${OCE_COMPOSE_PROJECT:-$(basename "$DIR")}"
PG_VOLUME="${PROJECT}_postgres_data"
COMPOSE="docker compose -f docker-compose.service.yml"
cd "$DIR"

echo '== 1. 记录回滚点并备份配置 =='
git rev-parse HEAD > /tmp/oce-before-update.sha
cp -f .env /tmp/oce-before-update.env 2>/dev/null || true
cp -f docker-compose.service.yml /tmp/oce-before-update.compose.yml

echo '== 2. 拉取最新代码 =='
git pull --ff-only origin master

echo '== 3. 构建应用镜像（失败不影响运行中的容器）=='
$COMPOSE build --pull app
$COMPOSE pull postgres redis

echo '== 4. 重建 postgres 数据卷（PG16 -> PG19 不兼容；索引会重建）=='
echo "   待删除卷: $PG_VOLUME（oce_data / redis_data 保留）"
$COMPOSE down --remove-orphans
docker volume rm "$PG_VOLUME" 2>/dev/null || echo "   卷 $PG_VOLUME 不存在，跳过"

echo '== 5. 启动全部服务 =='
$COMPOSE up -d

echo '== 6. 验证 =='
$COMPOSE ps
$COMPOSE logs --tail=100 app
curl -fsS http://127.0.0.1:${OCE_PORT:-8986}/health
curl -fsS http://127.0.0.1:${OCE_PORT:-8986}/version
curl -fsS http://127.0.0.1:${OCE_PORT:-8986}/admin/ui/ >/dev/null
echo '完成。首次使用请重新上传代码库以重建索引。'
