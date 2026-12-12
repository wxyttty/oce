# OCE on semble annotations (csp methodology)

- Engine: oce @ http://192.168.8.180:8986
- Config: semble-ndcg
- Repos: axum, flask, httpx

| Repo | Queries | nDCG@10 | nDCG@5 | Blobs | p50 ms |
|---|---:|---:|---:|---:|---:|
| axum | 20 | 0.8280 | 0.7946 | 79 | 677 |
| flask | 21 | 0.8891 | 0.8718 | 26 | 685 |
| httpx | 21 | 0.9531 | 0.9531 | 24 | 678 |
| **all** | 62 | 0.8910 | 0.8744 | | |
