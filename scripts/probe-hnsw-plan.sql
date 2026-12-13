-- 生产查询形态的执行计划核对：确认范围过滤下是否真的使用 HNSW。
-- 零嵌入成本（用已存向量代替查询向量），只检查计划与耗时，不做 recall 断言。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-plan.sql

\timing off

DROP TABLE IF EXISTS pg_temp._probe_vec;
CREATE TEMP TABLE _probe_vec AS
SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1;

-- 取一个真实规模的工作集（zod 那轮的 277 个 blob）
DROP TABLE IF EXISTS pg_temp._probe_scope;
CREATE TEMP TABLE _probe_scope AS
SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 277;

-- 1) 生产形态：默认 planner + HNSW GUC（模拟 pgvector.rs::search）
SELECT set_config('hnsw.ef_search', '360', false);
SELECT set_config('hnsw.iterative_scan', 'relaxed_order', false);
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT content_hash, blob_name
FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM _probe_scope))
ORDER BY embedding <=> (SELECT embedding FROM _probe_vec)
LIMIT 360;

-- 2) 同一查询，强制精确扫描
SET enable_indexscan = off;
SET enable_bitmapscan = off;
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT content_hash, blob_name
FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM _probe_scope))
ORDER BY embedding <=> (SELECT embedding FROM _probe_vec)
LIMIT 360;
SET enable_indexscan = on;
SET enable_bitmapscan = on;

-- 3) 表规模与索引占用（判断 HNSW 是否还有存在意义）
SELECT
    (SELECT count(*) FROM chunk_vectors) AS chunk_vectors_rows,
    pg_size_pretty(pg_total_relation_size('chunk_vectors')) AS table_total,
    pg_size_pretty(COALESCE((SELECT sum(pg_relation_size(indexrelid))
                             FROM pg_stat_user_indexes
                             WHERE relname = 'chunk_vectors'), 0)) AS indexes_total;
