-- 不同 scope 规模下的执行计划，确认 HNSW 是否有任何被选中的场景。
-- 零嵌入成本。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-scopes.sql

\timing off

DROP TABLE IF EXISTS pg_temp._pv;
CREATE TEMP TABLE _pv AS SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1;

SELECT set_config('hnsw.ef_search', '360', false);
SELECT set_config('hnsw.iterative_scan', 'relaxed_order', false);

-- scope A：1 个 blob（典型单文件工作集，~10 chunk）
SELECT 'scope=1 blob' AS case;
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 1) t))
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;

-- scope B：30 个 blob
SELECT 'scope=30 blobs' AS case;
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT blob_name FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30) t))
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;

-- scope C：全部 blob（单仓库用户的实际形态：整库即工作集）
SELECT 'scope=all blobs' AS case;
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY (ARRAY(SELECT DISTINCT blob_name FROM chunk_vectors))
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;

-- scope D：无 scope（生产不会出现；只用来确认 HNSW 是否还能被选中）
SELECT 'scope=none (not used in production)' AS case;
EXPLAIN (ANALYZE, COSTS OFF)
SELECT content_hash FROM chunk_vectors
ORDER BY embedding <=> (SELECT embedding FROM _pv)
LIMIT 120;
