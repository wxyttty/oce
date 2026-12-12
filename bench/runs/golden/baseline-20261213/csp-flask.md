# csp Retrieval Evaluation

- csp: csp 0.1.16
- Index: /tmp/csp-idx-flask
- Queries: 100
- Config: csp

## Total

| Points | Top-1 | Mean nDCG@10 | Score % |
|---:|---:|---:|---:|
| 77.96 / 200 | 30 / 100 (30.0%) | 0.480 | 39.0% |

- p50 59 ms, p90 63 ms

## Categories

| Category | Top-1 | Mean nDCG@10 | Points |
|---|---:|---:|---:|
| api_usage | 3 / 10 | 0.556 | 8.56 / 20 |
| architecture_understanding | 4 / 10 | 0.620 | 10.20 / 20 |
| call_chain | 7 / 10 | 0.689 | 13.89 / 20 |
| component_location | 4 / 10 | 0.628 | 10.28 / 20 |
| configuration_lookup | 2 / 10 | 0.390 | 5.90 / 20 |
| cross_language | 0 / 10 | 0.010 | 0.10 / 20 |
| error_handling | 2 / 10 | 0.543 | 7.43 / 20 |
| file_exact_match | 1 / 10 | 0.237 | 3.37 / 20 |
| semantic_feature | 1 / 10 | 0.407 | 5.07 / 20 |
| symbol_location | 6 / 10 | 0.715 | 13.15 / 20 |
