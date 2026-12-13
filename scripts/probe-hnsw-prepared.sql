-- HNSW 是否真正被使用：用 PREPARE 构造参数化查询，与生产代码形态一致
-- （pgvector.rs 用 $1::vector 绑定，不是子查询）。
--
-- 前两次探针都因形态不符而无效：
--   1. 自检索探针：查询向量来自被检 blob 自身，scope 只有该 blob，必然 100%。
--   2. 子查询探针：(SELECT embedding FROM _pv) 是 InitPlan，planner 无法据此选 HNSW。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-prepared.sql

\timing off

DROP TABLE IF EXISTS pg_temp._pv;
CREATE TEMP TABLE _pv AS SELECT embedding::text AS v FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1;

SELECT set_config('hnsw.ef_search', '360', false);
SELECT set_config('hnsw.iterative_scan', 'relaxed_order', false);

-- A. 无 scope 的参数化 KNN（生产不会这样查，但这是 HNSW 唯一可能的用武之地）
PREPARE knn_noscope(vector) AS
SELECT content_hash FROM chunk_vectors ORDER BY embedding <=> $1 LIMIT 120;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_noscope((SELECT v::vector FROM _pv));

-- B. 带 scope 的参数化查询（生产真实形态）
PREPARE knn_scope(vector, text[]) AS
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY ($2)
ORDER BY embedding <=> $1 LIMIT 120;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_scope(
    (SELECT v::vector FROM _pv),
    ARRAY(SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30)
);

-- C. 强制关掉顺序扫描，逼 planner 用 HNSW，看索引自身的性能基线
SET enable_seqscan = off;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_noscope((SELECT v::vector FROM _pv));
SET enable_seqscan = on;

-- D. 索引健康状态（indisvalid=false 表示建索引失败或被中断，永远不会被使用）
SELECT c.relname AS index,
       i.indisvalid,
       i.indisready,
       pg_size_pretty(pg_relation_size(i.indexrelid)) AS size
FROM pg_index i
JOIN pg_class c ON c.oid = i.indexrelid
WHERE i.indrelid IN ('chunk_vectors'::regclass, 'path_vectors'::regclass)
ORDER BY pg_relation_size(i.indexrelid) DESC;

DEALLOCATE ALL;
