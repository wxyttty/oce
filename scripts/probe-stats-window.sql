-- 统计窗口核对：idx_scan=0 是否可信。
-- 若 stats_reset 很近，0 次也可能只是「还没跑过」。
SELECT d.datname,
       pg_size_pretty(pg_database_size(d.datname)) AS db_size,
       s.stats_reset,
       now() - s.stats_reset AS stats_window,
       s.numbackends AS backends,
       s.xact_commit AS commits
FROM pg_stat_database d
JOIN pg_stat_database s ON s.datname = d.datname
WHERE d.datname = current_database();

-- 表级访问统计（与索引统计同一窗口）
SELECT relname,
       seq_scan,
       idx_scan,
       n_live_tup,
       last_seq_scan,
       last_idx_scan
FROM pg_stat_user_tables
WHERE relname IN ('chunk_vectors', 'path_vectors')
ORDER BY relname;
