# OCE on semble annotations (csp methodology)

- Engine: oce @ http://192.168.8.180:8986
- Config: semble-ndcg
- Repos: starlette, zod, cobra

| Repo | Queries | nDCG@10 | nDCG@5 | Blobs | p50 ms |
|---|---:|---:|---:|---:|---:|
| starlette | 21 | 0.9257 | 0.9257 | 35 | 691 |
| zod | 20 | 0.7589 | 0.7422 | 277 | 1092 |
| cobra | 20 | 0.9347 | 0.9347 | 65 | 802 |
| **all** | 61 | 0.8740 | 0.8685 | | |
