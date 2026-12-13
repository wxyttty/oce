//! 从 csp（code-search）借鉴的排序增强。
//!
//! 对应 csp `crates/csp/src/ranking/{boosting,penalties}.rs`：
//! - 文件一致性提升：同文件多个片段都高分时，提升该文件最高分片段，
//!   让「答案文件」整体浮上来，而不是被单片段峰值决定。
//! - 路径关键词提升：查询里的 ASCII 词干命中路径片段时加分。中文查询里
//!   夹带的标识符/技术词（Provider、DeepLink、useSettings）常直接对应目录名。
//! - 文件饱和衰减：按文件内已出现次数对后续片段做指数衰减，替代硬性
//!   每文件限席——高分文件仍可多占一席，低分重复自然沉底。
//!
//! 三个开关默认关闭；权重为 0 / 衰减为 1 时逐字等价于旧行为。

use crate::search::SearchHit;
use std::collections::HashMap;

/// 查询词干提取：只取 ASCII 字母数字，按 _ - 与 camelCase 边界切分，丢单字符。
fn query_stems(query: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for raw in query.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-') {
        if raw.is_empty() {
            continue;
        }
        for piece in split_identifier(raw) {
            let piece = piece.to_ascii_lowercase();
            if piece.chars().count() >= 3 && seen.insert(piece.clone()) {
                out.push(piece);
            }
        }
    }
    out
}

/// camelCase / snake_case 拆词，保留原串。
fn split_identifier(raw: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    for part in raw.split(['_', '-']) {
        if part.is_empty() {
            continue;
        }
        let mut start = 0usize;
        let mut prev_lower_digit = false;
        for (i, ch) in part.char_indices() {
            if ch.is_ascii_uppercase() && prev_lower_digit && i > start {
                pieces.push(part[start..i].to_string());
                start = i;
            }
            prev_lower_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        }
        pieces.push(part[start..].to_string());
    }
    pieces
}

/// 路径片段集合：目录、文件名、camelCase 与 _/- 拆词，全部小写。
fn path_parts(path: &str) -> std::collections::HashSet<String> {
    let mut parts = std::collections::HashSet::new();
    for raw in path.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-') {
        if raw.is_empty() {
            continue;
        }
        for piece in split_identifier(raw) {
            let piece = piece.to_ascii_lowercase();
            if !piece.is_empty() {
                parts.insert(piece);
            }
        }
    }
    parts
}

fn max_score(hits: &[SearchHit]) -> Option<f32> {
    hits.iter()
        .map(|hit| hit.score)
        .filter(|score| score.is_finite())
        .fold(None, |acc: Option<f32>, score| {
            Some(acc.map_or(score, |best| best.max(score)))
        })
}

/// 文件一致性提升：每个文件只提升其最高分片段，
/// bonus = max_score * weight * (该文件分数和 / 全文件最大分数和)。
pub fn boost_file_coherence(hits: &mut [SearchHit], weight: f32) {
    if !(weight > 0.0) || !weight.is_finite() || hits.is_empty() {
        return;
    }
    let Some(unit_base) = max_score(hits) else {
        return;
    };
    if unit_base <= 0.0 {
        return;
    }
    let mut sums: HashMap<&str, f32> = HashMap::new();
    for hit in hits.iter() {
        if hit.score.is_finite() {
            *sums.entry(hit.path.as_str()).or_insert(0.0) += hit.score;
        }
    }
    let Some(max_sum) = sums
        .values()
        .copied()
        .filter(|sum| sum.is_finite())
        .fold(None, |acc: Option<f32>, sum| {
            Some(acc.map_or(sum, |best| best.max(sum)))
        })
    else {
        return;
    };
    if max_sum <= 0.0 {
        return;
    }
    let mut best: HashMap<&str, usize> = HashMap::new();
    for (index, hit) in hits.iter().enumerate() {
        match best.get(hit.path.as_str()) {
            Some(&current) if hits[current].score >= hit.score => {}
            _ => {
                best.insert(hit.path.as_str(), index);
            }
        }
    }
    let unit = unit_base * weight;
    let bonuses: Vec<(usize, f32)> = best
        .into_iter()
        .map(|(path, index)| {
            let bonus = unit * sums.get(path).copied().unwrap_or(0.0) / max_sum;
            (index, bonus)
        })
        .collect();
    for (index, bonus) in bonuses {
        if bonus.is_finite() {
            hits[index].score += bonus;
        }
    }
}

/// 路径关键词提升：命中路径片段的比例越高，加分越多。
pub fn boost_path_keywords(hits: &mut [SearchHit], query: &str, weight: f32) {
    if !(weight > 0.0) || !weight.is_finite() || hits.is_empty() {
        return;
    }
    let stems = query_stems(query);
    if stems.is_empty() {
        return;
    }
    let Some(unit_base) = max_score(hits) else {
        return;
    };
    if unit_base <= 0.0 {
        return;
    }
    let unit = unit_base * weight;
    let mut cache: HashMap<String, f32> = HashMap::new();
    for hit in hits.iter_mut() {
        let ratio = *cache.entry(hit.path.clone()).or_insert_with_key(|path| {
            let parts = path_parts(path);
            let matched = stems
                .iter()
                .filter(|stem| {
                    parts.contains(stem.as_str())
                        || parts.iter().any(|part| {
                            part.len() >= 3
                                && (part.starts_with(stem.as_str())
                                    || stem.starts_with(part.as_str()))
                        })
                })
                .count();
            matched as f32 / stems.len() as f32
        });
        if ratio > 0.0 {
            let bonus = unit * ratio;
            if bonus.is_finite() {
                hit.score += bonus;
            }
        }
    }
}

/// 文件饱和衰减：文件内第 n 个片段（按传入顺序）分数乘 decay^n。
/// 返回按衰减后分数降序的新列表；decay 不在 (0,1) 区间时原样返回。
pub fn decay_file_saturation(hits: Vec<SearchHit>, decay: f32) -> Vec<SearchHit> {
    if !(decay > 0.0 && decay < 1.0) || hits.is_empty() {
        return hits;
    }
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut order: Vec<(usize, f32)> = hits
        .iter()
        .enumerate()
        .map(|(index, hit)| {
            let count = seen.entry(hit.path.clone()).or_insert(0);
            let adjusted = hit.score * decay.powi(*count as i32);
            *count += 1;
            (index, adjusted)
        })
        .collect();
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    order.into_iter().map(|(index, _)| hits[index].clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(path: &str, content: &str, score: f32) -> SearchHit {
        SearchHit {
            blob_name: path.to_string(),
            path: path.to_string(),
            content: content.to_string(),
            score,
            content_hash: String::new(),
            start_line: 1,
            end_line: 1,
            symbol_kind: String::new(),
        }
    }

    #[test]
    fn coherence_lifts_best_chunk_of_multi_hit_file() {
        let mut hits = vec![
            hit("src/a.rs", "a", 1.0),
            hit("src/b.rs", "b", 0.9),
            hit("src/b.rs", "b2", 0.8),
        ];
        boost_file_coherence(&mut hits, 0.3);
        assert!(hits[1].score > hits[0].score);
        assert!((hits[2].score - 0.8).abs() < 1e-6);
    }

    #[test]
    fn zero_weight_is_noop() {
        let mut hits = vec![hit("src/a.rs", "a", 1.0), hit("src/a.rs", "b", 0.5)];
        let before: Vec<f32> = hits.iter().map(|h| h.score).collect();
        boost_file_coherence(&mut hits, 0.0);
        assert_eq!(before, hits.iter().map(|h| h.score).collect::<Vec<_>>());
    }

    #[test]
    fn path_keywords_match_camel_and_snake_parts() {
        let mut hits = vec![hit("src/api/providers.ts", "x", 1.0), hit("src/util.ts", "y", 1.0)];
        boost_path_keywords(&mut hits, "Provider 切换命令", 1.0);
        assert!(hits[0].score > hits[1].score);
    }

    #[test]
    fn path_keywords_split_query_identifier() {
        let mut hits = vec![
            hit("src/components/sessions/SessionManagerPage.tsx", "x", 1.0),
            hit("src/App.tsx", "y", 1.0),
        ];
        boost_path_keywords(&mut hits, "`useSessionSearch` 在哪个组件里被调用？", 1.0);
        assert!(hits[0].score > hits[1].score);
    }

    #[test]
    fn saturation_demotes_extra_chunks_of_same_file() {
        let hits = vec![
            hit("src/a.rs", "a", 1.0),
            hit("src/a.rs", "b", 0.9),
            hit("src/b.rs", "c", 0.5),
        ];
        let out = decay_file_saturation(hits, 0.3);
        assert_eq!(out[0].content, "a");
        assert_eq!(out[1].content, "c");
        assert_eq!(out[2].content, "b");
    }

    #[test]
    fn saturation_off_keeps_order() {
        let hits = vec![hit("src/a.rs", "a", 1.0), hit("src/a.rs", "b", 0.9)];
        let out = decay_file_saturation(hits, 1.0);
        assert_eq!(out[0].content, "a");
        assert_eq!(out[1].content, "b");
    }
}
