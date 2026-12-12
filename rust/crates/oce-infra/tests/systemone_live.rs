//! System One 客户端的真机联通验证。
//!
//! 只在显式设置了 `JEV_LIVE_BASE` 时运行；默认跳过，避免 CI/无网络环境失败。

use oce_infra::systemone::{JudgeCandidate, SystemOneClient, SystemOneConfig};

fn live() -> Option<SystemOneClient> {
    let base = std::env::var("JEV_LIVE_BASE").ok()?;
    let key = std::env::var("JEV_LIVE_KEY").ok()?;
    Some(
        SystemOneClient::new(SystemOneConfig {
            base_url: base,
            api_key: key,
            model: "jev-latest".into(),
            instructions: None,
            doc_chars: 2000,
            timeout_seconds: 60.0,
        })
        .expect("client"),
    )
}

#[tokio::test]
async fn live_judge_separates_relevant_from_irrelevant() {
    let Some(client) = live() else {
        eprintln!("跳过：未设置 JEV_LIVE_BASE / JEV_LIVE_KEY");
        return;
    };

    let good = "fn rotate_wal(dir: &Path) { rename_segments(dir); flush_manifest(dir); }";
    let bad = "Banana bread: mash ripe bananas, mix with flour, sugar and walnuts, bake 50 min.";

    let out = client
        .judge(
            "How do I rotate a WAL segment?",
            &[
                JudgeCandidate { ordinal: 0, text: good.into() },
                JudgeCandidate { ordinal: 1, text: bad.into() },
            ],
        )
        .await
        .expect("judge");

    println!("p(good)={:?} p(bad)={:?} tokens={}", out.probabilities.get(&0), out.probabilities.get(&1), out.input_tokens);

    assert!(out.complete(2), "两个候选都应有判定: {:?}", out.missing);
    let p_good = out.probabilities[&0];
    let p_bad = out.probabilities[&1];
    assert!(
        p_good > p_bad,
        "相关文档概率应高于不相关：good={p_good} bad={p_bad}"
    );
    // 实测 good≈0.89 / bad≈0.0003，留足余量
    assert!(p_good > 0.5, "相关文档应被判为高概率: {p_good}");
    assert!(p_bad < 0.1, "无关文档应被判为低概率: {p_bad}");
}
