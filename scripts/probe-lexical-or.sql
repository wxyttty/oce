-- OR 词法可行性验证：同一查询下 plainto_tsquery（AND）与显式 OR 的命中数对比。
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-lexical-or.sql

\timing off

SELECT count(*) AS rows, count(DISTINCT blob_name) AS blobs FROM chunk_vectors;

-- 三个英文多词查询：AND 语义会要求文档同时含全部词
DROP TABLE IF EXISTS pg_temp._q;
CREATE TEMP TABLE _q (label text, q text);
INSERT INTO _q VALUES
  ('G2-multipart',   'multipart form and file upload handling'),
  ('G3-json-bind',   'JSON request binding and validation'),
  ('Z2-core-api',    'core public API functions for building schemas');

SELECT q.label,
       q.q,
       (SELECT count(*) FROM chunk_vectors c
        WHERE c.tsv @@ plainto_tsquery('simple', q.q)) AS and_hits,
       (SELECT count(*) FROM chunk_vectors c
        WHERE c.tsv @@ to_tsquery('simple',
              (SELECT string_agg(lexeme, ' | ') FROM unnest(to_tsvector('simple', q.q))))) AS or_hits
FROM _q q;

-- OR 召回的头部候选：看是否引入大量噪声（前 10 名路径）
SELECT q.label,
       sub.rank,
       sub.path,
       sub.start_line,
       round(sub.score::numeric, 4) AS score
FROM _q q
CROSS JOIN LATERAL (
  SELECT row_number() OVER (ORDER BY ts_rank(c.tsv, tq.query) DESC) AS rank,
         c.path, c.start_line,
         ts_rank(c.tsv, tq.query) AS score
  FROM chunk_vectors c,
       to_tsquery('simple',
         (SELECT string_agg(lexeme, ' | ') FROM unnest(to_tsvector('simple', q.q)))) AS tq(query)
  WHERE c.tsv @@ tq.query
  ORDER BY ts_rank(c.tsv, tq.query) DESC
  LIMIT 10
) sub
WHERE q.label = 'G3-json-bind'
ORDER BY sub.rank;
