-- 候选阶段取 content 的代价：只输出汇总数字，不打印执行计划。
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-content-io.sql

\timing off
SELECT set_config('hnsw.ef_search', '360', false) \g /dev/null

SELECT embedding::text AS qv FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1 \gset
SELECT array_agg(blob_name)::text AS scope FROM (
    SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30
) t \gset
SELECT array_agg(chunk_id)::text AS ids FROM (
    SELECT chunk_id FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 120
) t \gset

DROP TABLE IF EXISTS pg_temp._t;
CREATE TEMP TABLE _t (variant text, run int, ms numeric);

-- 带 content 跑 5 次
DO $$
DECLARE i int; t0 timestamptz;
BEGIN
  FOR i IN 1..5 LOOP
    t0 := clock_timestamp();
    PERFORM count(*) FROM (
      SELECT content_hash, blob_name, path, content, start_line, end_line,
             (1 - (embedding <=> (SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1)))::float4 AS score
      FROM chunk_vectors
      WHERE blob_name = ANY (ARRAY(SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30))
      ORDER BY embedding <=> (SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1)
      LIMIT 360) s;
    INSERT INTO _t VALUES ('with_content', i, extract(epoch FROM clock_timestamp()-t0)*1000);
  END LOOP;
END $$;

-- 不带 content 跑 5 次
DO $$
DECLARE i int; t0 timestamptz;
BEGIN
  FOR i IN 1..5 LOOP
    t0 := clock_timestamp();
    PERFORM count(*) FROM (
      SELECT content_hash, blob_name, path, start_line, end_line, chunk_id,
             (1 - (embedding <=> (SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1)))::float4 AS score
      FROM chunk_vectors
      WHERE blob_name = ANY (ARRAY(SELECT DISTINCT blob_name FROM chunk_vectors ORDER BY blob_name LIMIT 30))
      ORDER BY embedding <=> (SELECT embedding FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 1)
      LIMIT 360) s;
    INSERT INTO _t VALUES ('no_content', i, extract(epoch FROM clock_timestamp()-t0)*1000);
  END LOOP;
END $$;

-- 回取 120 行 content 跑 5 次
DO $$
DECLARE i int; t0 timestamptz;
BEGIN
  FOR i IN 1..5 LOOP
    t0 := clock_timestamp();
    PERFORM count(*) FROM chunk_vectors
      WHERE chunk_id IN (SELECT chunk_id FROM chunk_vectors ORDER BY md5(chunk_id) LIMIT 120);
    INSERT INTO _t VALUES ('refetch_120', i, extract(epoch FROM clock_timestamp()-t0)*1000);
  END LOOP;
END $$;

SELECT variant,
       round(avg(ms)::numeric, 2) AS avg_ms,
       round(min(ms)::numeric, 2) AS min_ms,
       round(max(ms)::numeric, 2) AS max_ms
FROM _t GROUP BY variant ORDER BY avg_ms DESC;

SELECT round(avg(length(content))) AS avg_content_chars,
       pg_size_pretty(sum(length(content))::bigint) AS content_total
FROM chunk_vectors;
