-- 索引明细 + 小工作集下的计划：确认 HNSW 何时才被启用。
-- 零嵌入成本。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-indexes.sql

\timing off

-- 1) 每个索引的实际占用
SELECT indexrelname AS index,
       pg_size_pretty(pg_relation_size(indexrelid)) AS size,
       idx_scan AS scans,
       idx_tup_read AS tuples_read
FROM pg_stat_user_indexes
WHERE relname IN ('chunk_vectors', 'path_vectors')
ORDER BY pg_relation_size(indexrelid) DESC;

-- 2) 小工作集（1 个 blob，约 10 个 chunk）：planner 会选什么
DROP TABLE IF EXISTS pg_temp._pv;
CREATE TEMP TABLE _pv AS SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1;
DROP TABLE IF EXISTS pg_temp._ps1;
CREATE TEMP TABLE _ps1 AS SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY md5(blob_name) LIMIT 1;

SELECT set_config('hnsw.ef_search', '360', false);
SELECT set_config('hnsw.iterative_scan', 'relaxed_order', false);
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM _ps1))
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;

-- 3) 中等工作集（30 个 blob）
DROP TABLE IF EXISTS pg_temp._ps30;
CREATE TEMP TABLE _ps30 AS SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY md5(blob_name) LIMIT 30;
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM _ps30))
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;

-- 4) 全库（无 scope）：这时 HNSW 才是唯一选择
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;
