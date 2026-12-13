//! 临时诊断捕获：把各召回来源在**融合前**的候选写到 JSONL，供离线回放。
//!
//! 只在设置 `OCE_CAPTURE_DIR` 时生效；未设置时所有函数直接返回，无额外开销。
//! 刻意不做成常驻审计表或运维接口——这是配合实验的一次性诊断，实验结束即删除。

use std::io::Write;

/// 单个候选的来源身份（融合前）。
pub(crate) struct CapturedCandidate {
    pub source: String,
    pub rank: usize,
    pub score: f32,
    pub blob_name: String,
    pub content_hash: String,
    pub path: String,
    pub start_line: u32,
    pub end_line: u32,
}

fn capture_dir() -> Option<std::path::PathBuf> {
    std::env::var("OCE_CAPTURE_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
}

/// 是否开启捕获（调用方据此决定是否构造候选切片，避免无谓分配）。
pub(crate) fn capture_enabled() -> bool {
    capture_dir().is_some()
}

/// 追加一条查询级记录：query + 各来源候选（融合前）。
pub(crate) fn capture_query(query: &str, sources: &[(String, Vec<CapturedCandidate>)]) {
    let Some(dir) = capture_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("candidates.jsonl");
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return;
    };
    let mut line = String::new();
    line.push('{');
    line.push_str(&format!("\"query\":{}", json_str(query)));
    line.push_str(",\"sources\":[");
    for (si, (name, candidates)) in sources.iter().enumerate() {
        if si > 0 {
            line.push(',');
        }
        line.push_str(&format!("{{\"name\":{},\"candidates\":[", json_str(name)));
        for (ci, c) in candidates.iter().enumerate() {
            if ci > 0 {
                line.push(',');
            }
            line.push_str(&format!(
                "{{\"rank\":{},\"score\":{:.6},\"blob\":{},\"hash\":{},\"path\":{},\"start\":{},\"end\":{}}}",
                c.rank,
                c.score,
                json_str(&c.blob_name),
                json_str(&c.content_hash),
                json_str(&c.path),
                c.start_line,
                c.end_line
            ));
        }
        line.push_str("]}");
    }
    line.push_str("]}");
    let _ = writeln!(file, "{line}");
}

fn json_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
