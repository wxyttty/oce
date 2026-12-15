"""离线工作集 BM25 实验：不做全库查询，只在给定工作集内算真 BM25。

目的：检验「workspace BM25 能否独立召回 dense 漏掉的目标」。
不建表、不加扩展、不调服务；只读本地仓库 + 评测集 + 已有 Top-10 结果。

BM25 细节对齐 BCE lexical.go：
- k1=1.2, b=0.75
- 标识符按 camel/snake/digit 边界拆分
- 长度 >=7 的词额外发 6 字符前缀项 + "*"
- idf = ln(1 + (n - df + 0.5) / (df + 0.5))
"""
from __future__ import annotations

import json
import math
import re
from collections import Counter, defaultdict
from pathlib import Path

K1 = 1.2
B = 0.75
PREFIX_MIN = 7
PREFIX_CHARS = 6
BENCH = Path("/Users/wxy/code/codesearch/example/oce-benchmark/benchmarks")
REPOS = Path("/Users/wxy/code/codesearch/example/oce-benchmark/repos")

STOP = {
    "the", "a", "an", "of", "in", "on", "to", "for", "and", "or", "is", "are",
    "how", "what", "where", "which", "does", "do", "it", "this", "that", "be",
    "with", "as", "by", "at", "from", "into", "via", "when", "used", "use",
}


def split_identifier(word: str) -> list[str]:
    """camelCase / snake_case / digit 边界拆分。"""
    parts: list[str] = []
    for chunk in re.split(r"[_\W]+", word):
        if not chunk:
            continue
        start = 0
        for i in range(1, len(chunk) + 1):
            boundary = (
                i == len(chunk)
                or (chunk[i].isupper() and not chunk[i - 1].isupper())
                or (chunk[i].isdigit() != chunk[i - 1].isdigit())
            )
            if boundary:
                parts.append(chunk[start:i])
                start = i
    return [p for p in parts if p]


def tokenize(text: str) -> list[str]:
    out: list[str] = []
    for raw in re.findall(r"[A-Za-z_][A-Za-z0-9_]*|\d+", text):
        for piece in [raw, *split_identifier(raw)]:
            low = piece.lower()
            if not low or low in STOP:
                continue
            out.append(low)
            if len(low) >= PREFIX_MIN:
                out.append(low[:PREFIX_CHARS] + "*")
    return out


def load_docs(repo_root: Path) -> dict[str, list[str]]:
    docs: dict[str, list[str]] = {}
    for path in repo_root.rglob("*"):
        if not path.is_file():
            continue
        try:
            if path.stat().st_size > 512_000:
                continue
            text = path.read_text(errors="ignore")
        except OSError:
            continue
        rel = path.relative_to(repo_root).as_posix()
        # 文件名权重：路径 token 也进文档（BCE 有独立 structural 路，这里合并计数）
        docs[rel] = tokenize(text) + tokenize(rel) * 3
    return docs


def bm25_rank(docs: dict[str, list[str]], query: str, top: int = 10) -> list[str]:
    n = len(docs)
    tf_by_doc = {p: Counter(toks) for p, toks in docs.items()}
    lengths = {p: len(toks) for p, toks in docs.items()}
    avgdl = sum(lengths.values()) / n if n else 0.0
    terms = set(tokenize(query))
    df = sum(1 for tf in tf_by_doc.values() if any(t in tf for t in terms))
    scored = []
    for p, tf in tf_by_doc.items():
        score = 0.0
        for t in terms:
            f = tf.get(t, 0)
            if not f:
                continue
            idf = math.log(1 + (n - df + 0.5) / (df + 0.5))
            score += idf * f * (K1 + 1) / (f + K1 * (1 - B + B * lengths[p] / avgdl))
        if score > 0:
            scored.append((p, score))
    scored.sort(key=lambda x: -x[1])
    return [p for p, _ in scored[:top]]


def parse_top10(md_path: Path) -> dict[str, list[str]]:
    text = md_path.read_text(errors="ignore")
    blocks = re.split(r"\n### (Q\d+)", text)
    out = {}
    for i in range(1, len(blocks) - 1, 2):
        m = re.search(r"- Top-10: (.+)", blocks[i + 1])
        if m:
            out[blocks[i]] = [f.strip() for f in m.group(1).split(",") if f.strip()]
    return out


def main() -> None:
    for repo, md in (("cc-switch", "/tmp/new-cc.md"), ("flask", "/tmp/new-flask.md")):
        root = REPOS / repo
        if not root.exists():
            print(f"{repo}: 仓库缺失")
            continue
        rows = [json.loads(l) for l in (BENCH / f"{repo}-retrieval-benchmark.jsonl").read_text().splitlines() if l.strip()]
        top10 = parse_top10(Path(md)) if Path(md).exists() else {}
        docs = load_docs(root)
        print(f"\n=== {repo}: {len(rows)} 题, {len(docs)} 文件")

        dense_miss = bm25_rescue = 0
        dense_hit_bm25_miss = 0
        for row in rows:
            target = row["expected_files"][0]
            qid = row["id"]
            dense_top = top10.get(qid, [])
            dense_ok = any(p.endswith(target) or target.endswith(p) for p in dense_top[:1])
            ranked = bm25_rank(docs, row["query"], 10)
            bm25_ok = any(p.endswith(target) or target.endswith(p) for p in ranked)
            if not dense_ok:
                dense_miss += 1
                if bm25_ok:
                    bm25_rescue += 1
                    rank = next(i + 1 for i, p in enumerate(ranked) if p.endswith(target) or target.endswith(p))
                    print(f"  可救回 {qid}: bm25 rank={rank}  {row['query'][:44]}")
            elif not bm25_ok:
                dense_hit_bm25_miss += 1

        print(f"  dense Top-1 未命中: {dense_miss}/100")
        print(f"  其中 bm25 top-10 能命中: {bm25_rescue}")
        print(f"  dense Top-1 命中但 bm25 top-10 未命中: {dense_hit_bm25_miss}")


if __name__ == "__main__":
    main()
