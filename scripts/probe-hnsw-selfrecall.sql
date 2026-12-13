-- 【无效，保留仅作记录】HNSW 范围过滤自检索探针。
--
-- 教训：这个探针不能支撑「HNSW 没有召回损失」的结论——
--   1. 查询向量本身就是该 blob 内的一个 chunk，scope 只含那一个 blob，必然通过；
--   2. A 段没有证据表明使用了 HNSW 索引；
--   3. SET LOCAL 在显式事务外不生效（psql 会警告），C 段范围与 A/B 不同；
--   4. DROP TABLE IF EXISTS 未限定 schema。
-- 有效做法见 scripts/probe-hnsw-plan.sql（只核对执行计划与规模）。
--
-- 用法（服务器）：
--   sudo docker compose -f docker-compose.service.yml exec -T postgres \
--     psql -U oce -d oce -f - < scripts/probe-hnsw-selfrecall.sql

\timing off

-- 固定样本：取 30 个随机 chunk，连同其 blob 所在仓库的全部 blob 作为 scope
DROP TABLE IF EXISTS _probe_sample;
CREATE TEMP TABLE _probe_sample AS
SELECT chunk_id, blob_name, embedding
FROM chunk_vectors
WHERE blob_name IN (SELECT DISTINCT blob_name FROM chunk_vectors)
ORDER BY md5(chunk_id)
LIMIT 30;

SELECT count(*) AS sample_size FROM _probe_sample;

-- A. 当前生产形态：HNSW + ef_search 按 limit 抬高 + iterative_scan
DO $$
DECLARE
    r record;
    hit boolean;
    hits int := 0;
    total int := 0;
    t0 timestamptz;
    ms numeric := 0;
BEGIN
    FOR r IN SELECT * FROM _probe_sample LOOP
        PERFORM set_config('hnsw.ef_search', '360', false);
        PERFORM set_config('hnsw.iterative_scan', 'relaxed_order', false);
        t0 := clock_timestamp();
        SELECT EXISTS (
            SELECT 1 FROM (
                SELECT chunk_id FROM chunk_vectors
                WHERE blob_name IN (SELECT blob_name FROM chunk_vectors WHERE blob_name = r.blob_name)
                ORDER BY embedding <=> r.embedding
                LIMIT 120
            ) s WHERE s.chunk_id = r.chunk_id
        ) INTO hit;
        ms := ms + extract(epoch FROM clock_timestamp() - t0) * 1000;
        total := total + 1;
        IF hit THEN hits := hits + 1; END IF;
    END LOOP;
    RAISE NOTICE 'A) HNSW+iterative_scan: self_recall@120 = %/% (%), avg % ms',
        hits, total, round(100.0 * hits / total, 1), round(ms / total, 1);
END $$;

-- B. 关闭索引扫描 → 精确距离扫描（上限参照）
DO $$
DECLARE
    r record;
    hit boolean;
    hits int := 0;
    total int := 0;
    t0 timestamptz;
    ms numeric := 0;
BEGIN
    PERFORM set_config('enable_indexscan', 'off', false);
    PERFORM set_config('enable_bitmapscan', 'off', false);
    FOR r IN SELECT * FROM _probe_sample LOOP
        t0 := clock_timestamp();
        SELECT EXISTS (
            SELECT 1 FROM (
                SELECT chunk_id FROM chunk_vectors
                WHERE blob_name IN (SELECT blob_name FROM chunk_vectors WHERE blob_name = r.blob_name)
                ORDER BY embedding <=> r.embedding
                LIMIT 120
            ) s WHERE s.chunk_id = r.chunk_id
        ) INTO hit;
        ms := ms + extract(epoch FROM clock_timestamp() - t0) * 1000;
        total := total + 1;
        IF hit THEN hits := hits + 1; END IF;
    END LOOP;
    PERFORM set_config('enable_indexscan', 'on', false);
    PERFORM set_config('enable_bitmapscan', 'on', false);
    RAISE NOTICE 'B) exact scan: self_recall@120 = %/% (%), avg % ms',
        hits, total, round(100.0 * hits / total, 1), round(ms / total, 1);
END $$;

-- C. 确认 B 段确实是精确扫描（看执行计划里有没有 Index Scan on chunk_vectors_hnsw）
SET LOCAL enable_indexscan = off;
SET LOCAL enable_bitmapscan = off;
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF)
SELECT chunk_id FROM chunk_vectors
WHERE blob_name IN (SELECT blob_name FROM chunk_vectors LIMIT 277)
ORDER BY embedding <=> (SELECT embedding FROM _probe_sample LIMIT 1)
LIMIT 120;
