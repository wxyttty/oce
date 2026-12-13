-- 候选阶段取 content 的代价：对比带/不带 content 列的查询耗时。
-- 零嵌入成本。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-content-io.sql

\timing off
SELECT set_config('hnsw.ef_search', '360', false);

SELECT embedding::text AS qv FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1 \gset
SELECT array_agg(blob_name)::text AS scope FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30
) t \gset

\echo '=== 当前形态：候选 360 行，带 content'
PREPARE with_content(vector, text[]) AS
SELECT content_hash, blob_name, path, content, start_line, end_line,
       (1 - (embedding <=> $1::vector))::float4 AS score
FROM chunk_vectors
WHERE blob_name = ANY ($2)
ORDER BY embedding <=> $1::vector
LIMIT 360;

\echo '=== 候选阶段不取 content'
PREPARE no_content(vector, text[]) AS
SELECT content_hash, blob_name, path, start_line, end_line, chunk_id,
       (1 - (embedding <=> $1::vector))::float4 AS score
FROM chunk_vectors
WHERE blob_name = ANY ($2)
ORDER BY embedding <=> $1::vector
LIMIT 360;

\echo '--- 带 content（跑 3 次取中位）'
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF) EXECUTE with_content(:'qv'::vector, :'scope'::text[]);
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE with_content(:'qv'::vector, :'scope'::text[]);
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE with_content(:'qv'::vector, :'scope'::text[]);

\echo '--- 不带 content（跑 3 次）'
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF) EXECUTE no_content(:'qv'::vector, :'scope'::text[]);
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE no_content(:'qv'::vector, :'scope'::text[]);
EXPLAIN (ANALYZE, COSTS OFF) EXECUTE no_content(:'qv'::vector, :'scope'::text[]);

\echo '=== 回取保留项 content 的代价（120 行按 chunk_id）'
PREPARE refetch(text[]) AS
SELECT chunk_id, content FROM chunk_vectors WHERE chunk_id = ANY ($1);
SELECT array_agg(chunk_id)::text AS ids FROM (
    SELECT chunk_id FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 120
) t \gset
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF) EXECUTE refetch(:'ids'::text[]);

\echo '=== content 平均长度'
SELECT round(avg(length(content))) AS avg_chars,
       pg_size_pretty(sum(length(content))::bigint) AS total
FROM chunk_vectors;

DEALLOCATE ALL;
