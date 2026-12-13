# 服务器部署（Docker）

全新部署：一台装好 Docker 的 Linux 服务器，从零跑起 OpenContextEngine 服务模式。
管理面板已打进同一个镜像，不需要单独部署前端，也不需要服务器装 Node/npm。

## 组成

| 容器 | 镜像 | 作用 |
|---|---|---|
| `app` | 本地构建 `rust/Dockerfile` | Rust 服务 + 管理面板静态文件 |
| `postgres` | `pgvector/pgvector:1.0.0-pg19` | PostgreSQL 19 + pgvector 1.0.0，元数据与向量 |
| `redis` | `redis:7-alpine` | 嵌入任务队列 |

数据卷：`<目录名>_postgres_data`、`<目录名>_redis_data`、`<目录名>_oce_data`。

## 1. 安装 Docker

```bash
curl -fsSL https://get.docker.com | sh
sudo usermod -aG docker "$USER"   # 重新登录后生效
docker version
docker compose version            # 需要 Compose v2 插件
```

## 2. 拉代码

```bash
git clone https://github.com/wxyttty/oce.git /opt/oce
cd /opt/oce
```

## 3. 写配置

仓库根目录的 `.env` 由 compose 注入 app 容器。`POSTGRES_PASSWORD` 与 `REDIS_PASSWORD` 会拼进数据库连接 URL，
请用随机十六进制，避免 `@ : / ? #` 等字符破坏 URL。

```bash
cd /opt/oce
cp .env.example .env
DB_PW=$(openssl rand -hex 24); RD_PW=$(openssl rand -hex 24)
API_KEY=$(openssl rand -hex 24); ADMIN_KEY=$(openssl rand -hex 24)
sed -i "s/^POSTGRES_PASSWORD=.*/POSTGRES_PASSWORD=$DB_PW/" .env
sed -i "s/^REDIS_PASSWORD=.*/REDIS_PASSWORD=$RD_PW/" .env
sed -i "s/^API_KEY=.*/API_KEY=$API_KEY/" .env
sed -i "s/^ADMIN_API_KEY=.*/ADMIN_API_KEY=$ADMIN_KEY/" .env
chmod 600 .env
```

再把 `EMBED_API_KEY` 填进 `.env`（必需，否则无法建立向量索引）：

```bash
vi .env   # 填 EMBED_API_KEY / EMBED_ENDPOINT / EMBED_MODEL，并确认 EMBED_DIMENSIONS == MILVUS_DENSE_DIM
```

## 4. 构建并启动

```bash
cd /opt/oce
docker compose -f docker-compose.service.yml build --pull app
docker compose -f docker-compose.service.yml pull postgres redis
docker compose -f docker-compose.service.yml up -d
```

## 5. 验证

```bash
docker compose -f docker-compose.service.yml ps
docker compose -f docker-compose.service.yml logs --tail=100 app

# PostgreSQL 与扩展版本应为 19 / 1.0.0
docker compose -f docker-compose.service.yml exec -T postgres \
  psql -U oce -d oce -c "select version();" \
  -c "select extname, extversion from pg_extension where extname = 'vector';"

curl -fsS http://127.0.0.1:8986/health
curl -fsS http://127.0.0.1:8986/version
```

端口由 `.env` 的 `OCE_PORT` 决定，默认 8986。远程访问还需在防火墙/安全组放行该端口；公网部署宜用 HTTPS 反向代理，避免明文传输管理密钥。

`up -d` 返回不等于服务已就绪：先看 app 日志，再查 `vector` 扩展版本。

## 6. 管理面板

浏览器打开 `http://<服务器地址>:8986/admin`，用 `.env` 里的 `ADMIN_API_KEY` 连接。
`/admin` 会重定向到 `/admin/ui/`；`/admin/*` 是接口，静态页面不需要鉴权头。

## 7. 建立索引

新库的凭据表与索引都是空的。顺序：

1. 在管理面板的凭据页新增 `kind=embed` 的凭据，或在 `.env` 里配置 `EMBED_*` 后重启 app。
2. 用兼容客户端向 `/batch-upload` 上传代码库完成首次建索引。基准评测另行安排，不是安装步骤。

## 注意事项

- `oce init` 只生成配置模板，不会创建索引；管理面板目前没有源码上传功能，上传走 HTTP 接口。
- PostgreSQL 18+ 镜像的 `PGDATA` 是 `/var/lib/postgresql/19/docker`，卷必须挂在 `/var/lib/postgresql`；compose 已配好，不要改回 `/var/lib/postgresql/data`。
- 备份只需备份 `postgres_data` 卷（元数据与向量）和 `oce_data` 卷（配置、Trivium 文件）。
- 不要用 `docker compose down -v`，它会删掉三个数据卷。
- `scripts/deploy-update.sh` 是删除 PostgreSQL 数据卷后重建的脚本，不是常规更新脚本；全新部署不得运行。

## 排障：`there appears to be PostgreSQL data in /var/lib/postgresql`

这个报错说明卷里残留了旧版 PostgreSQL 的数据布局，不是配置写错。

原因：PG18 之前镜像把数据卷挂在 `/var/lib/postgresql/data`，卷根就是 `PGDATA`；
PG18+ 把卷挂在 `/var/lib/postgresql`，`PGDATA` 变成 `/var/lib/postgresql/19/docker`。
所以旧卷根目录里的 `PG_VERSION` 会被新版 entrypoint 判定为“未升级的旧数据”并拒绝启动。

确认：

```bash
./scripts/pg-volume-check.sh
```

若输出显示 `PG_VERSION`（值为 16 等旧主版本），说明是旧卷。本项目索引可从源码重建，直接重建卷：

```bash
cd /opt/oce
docker compose -f docker-compose.service.yml down
docker volume rm <目录名>_postgres_data
docker compose -f docker-compose.service.yml up -d
```

卷名是 `<compose 项目名>_postgres_data`，项目名默认为仓库目录名。用 `docker volume ls | grep postgres` 确认。
删除前确认 `oce_data` 与 `redis_data` 不要动。

如果 `PG_VERSION` 已经是 19 且仍然报错，检查是否有 bind mount 或宿主目录直接挂到了 `/var/lib/postgresql`。
## 
### 移除 HNSW 索引（已有部署需手动执行）

当前代码不再创建 HNSW 索引：OCE 的检索永远带 scope 过滤，planner 对带 scope 的 KNN
一律选 Bitmap/Seq Scan + Sort，HNSW 索引从未被使用却占 164MB 并增加每次 upsert 开销。

新部署无需操作。已有部署执行一次：

```sql
DROP INDEX IF EXISTS idx_chunk_vectors_embedding;
DROP INDEX IF EXISTS idx_path_vectors_embedding;
```

删除后 VACUUM 可回收空间。若将来向量规模增长到带 scope 的精确排序成为瓶颈，
应评估表分区或 halfvec 表达式索引，而不是恢复全局 HNSW（同样不会被 planner 选中）。

### 内容级 embedded 标记与向量不一致（一次性修复）

`chunks.embedded` 是内容级标记（chunks 按 content_hash 唯一），`chunk_vectors` 按出现位置（blob+行区间）存储。
重建索引执行过 `UPDATE chunks SET embedded = false` 后，若某些 blob 已 ready、向量已写回，其 chunks 标记可能仍为 false，
表现为 `/admin/reports/index-inventory` 的 `chunk_pending_embed` 大于 0，但位置级 `missing=0`。

产生原因未确认。一次性修复（只改标记、不动数据、不调 embedding），条件要求「该 content_hash 的所有关联位置都 ready 且都有向量」：

```sql
UPDATE chunks c SET embedded = true
WHERE c.embedded = false
  AND EXISTS (SELECT 1 FROM blob_chunks bc WHERE bc.content_hash = c.content_hash)
  AND NOT EXISTS (
    SELECT 1 FROM blob_chunks bc
    JOIN blobs b ON b.blob_name = bc.blob_name
    WHERE bc.content_hash = c.content_hash
      AND (b.status <> 'ready'
        OR NOT EXISTS (SELECT 1 FROM chunk_vectors cv
          WHERE cv.blob_name = bc.blob_name AND cv.content_hash = bc.content_hash
            AND cv.start_line = bc.start_line AND cv.end_line = bc.end_line)));
```

刻意不采用「该哈希存在任意一条向量就置 true」：一条位置有向量不代表该内容的所有位置都有向量，会掩盖真实缺口。

重建向量索引

改了嵌入模型、维度、`RETRIEVAL_FILE_DESC_ENABLED` 或切块器版本后，模型指纹变化，
app 会以「向量索引模型指纹不匹配」拒绝启动。此时必须让旧向量失效：

```bash
docker compose -f docker-compose.service.yml exec -T postgres \
  psql -U oce -d oce -c \
  "DROP TABLE IF EXISTS chunk_vectors, path_vectors, vector_index_meta;
   UPDATE blobs SET status='pending';"
docker compose -f docker-compose.service.yml up -d --force-recreate app
```

`UPDATE blobs SET status='pending'` 不能省：`ingest` 对已存在的 Ready/Pending blob
只 touch 不置回 pending，只删向量表再重传会导致索引静默为空。
