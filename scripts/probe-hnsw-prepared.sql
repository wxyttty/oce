-- HNSW 是否真正被使用：用 psql 变量注入常量参数，与生产 $1::vector 绑定形态一致。
--
-- 前几次探针无效的原因（逐条记录，避免重犯）：
--   1. 自检索：查询向量来自被检 blob 自身，scope 只有该 blob，必然 100%。
--   2. 子查询当查询向量：(SELECT embedding ...) 是 InitPlan，planner 无法据此选 HNSW。
--   3. EXECUTE 参数用子查询：PG 直接报错 "cannot use subquery in EXECUTE parameter"。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-prepared.sql

\timing off
SELECT set_config('hnsw.ef_search', '360', false);
SELECT set_config('hnsw.iterative_scan', 'relaxed_order', false);

-- 取一个真实向量作为常量（psql 变量）
SELECT embedding::text AS qv FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1 \gset
-- 取 30 个 blob 作为 scope 常量
SELECT array_agg(blob_name)::text AS scope30 FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30
) t \gset
-- 取全部 blob 作为 scope 常量
SELECT array_agg(blob_name)::text AS scopeall FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors
) t \gset

\echo '=== A. 无 scope 参数化 KNN（HNSW 唯一可能的用武之地）'
PREPARE knn_noscope(vector) AS
SELECT content_hash FROM chunk_vectors ORDER BY embedding <=> $1 LIMIT 120;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_noscope(:'qv'::vector);

\echo '=== B1. scope=30 blobs（生产真实形态）'
PREPARE knn_scope(vector, text[]) AS
SELECT content_hash FROM chunk_vectors
WHERE blob_name = ANY ($2)
ORDER BY embedding <=> $1 LIMIT 120;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_scope(:'qv'::vector, :'scope30'::text[]);

\echo '=== B2. scope=全部 blob（单仓库用户整库即工作集的形态）'
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_scope(:'qv'::vector, :'scopeall'::text[]);

\echo '=== C. 强制关闭 seqscan，逼 planner 用 HNSW（看索引自身基线）'
SET enable_seqscan = off;
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE knn_noscope(:'qv'::vector);
SET enable_seqscan = on;

DEALLOCATE ALL;
