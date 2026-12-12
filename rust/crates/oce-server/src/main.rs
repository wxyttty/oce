//! OpenContextEngine（Rust 版）HTTP 服务入口。
//!
//! 服务模式：PostgreSQL 元数据 + Redis 队列 + pgvector/TriviumDB。

use oce_server::routes;

use clap::{Parser, Subcommand};
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "oce", version, about = "OpenContextEngine (Rust edition, server mode)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 在服务模式数据目录生成 .env 模板
    Init {
        /// 数据目录（默认 ~/.oce/data）
        #[arg(long, default_value_t = default_data_dir_str())]
        data_dir: String,
    },
    /// 打印版本
    Version,
    /// 启动 HTTP 服务
    Serve {
        /// 服务模式数据目录（默认 ~/.oce/data）
        #[arg(long, default_value_t = default_data_dir_str())]
        data_dir: String,
        /// 显式 .env 文件路径
        #[arg(long)]
        env_file: Option<PathBuf>,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8986)]
        port: u16,
        /// 日志级别：-v INFO / -vv DEBUG（默认 WARNING）
        #[arg(short = 'v', action = clap::ArgAction::Count)]
        verbose: u8,
    },
}

fn default_data_dir_str() -> String {
    std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
        .join(".oce").join("data").to_string_lossy().into_owned()
}

const SERVICE_ENV_TEMPLATE: &str = r#"# OpenContextEngine 服务模式配置（Rust 版）

API_KEY=sk-opencontextengine
ADMIN_API_KEY=

DB_URL=postgresql://oce:oce@localhost:25432/oce
DB_POOL_SIZE=10

# trivium | pgvector
VECTOR_BACKEND=pgvector
# VECTOR_BACKEND=trivium 时必填
TRIVIUM_PATH=/var/lib/oce/oce.tdb
MILVUS_DENSE_DIM=1024

EMBED_PROVIDER=openai
EMBED_ENABLED=true
EMBED_ENDPOINT=https://api.siliconflow.cn/v1/embeddings
EMBED_API_KEY=
EMBED_MODEL=Qwen/Qwen3-Embedding-4B
EMBED_DIMENSIONS=1024

REDIS_URL=redis://localhost:26379/0
REDIS_QUEUE_NAME=oce:embed_queue
WORKER_ENABLED=true
WORKER_CONCURRENCY=2
WORKER_MAX_RETRIES=3

RERANK_ENABLED=true
RERANK_ENDPOINT=https://ai.gitee.com/v1/rerank
RERANK_API_KEY=
RERANK_MODEL=Qwen3-Reranker-8B
RERANK_TOP_N=100
RERANK_MAX_DOCS=24
RERANK_DOC_CHARS=5000

LLM_RERANK_ENABLED=false
LLM_BASE_URL=https://api.siliconflow.cn/v1
LLM_API_KEY=
LLM_MODEL=Qwen/Qwen2.5-7B-Instruct

MONITORING_ENABLED=true
"#;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Init { data_dir } => init_data_dir(&PathBuf::from(data_dir)),
        Command::Version => println!("oce {} (rust)", env!("CARGO_PKG_VERSION")),
        Command::Serve { data_dir, env_file, host, port, verbose } => {
            serve(PathBuf::from(data_dir), env_file, host, port, verbose).await;
        }
    }
}

fn init_data_dir(data_dir: &PathBuf) {
    if let Err(e) = std::fs::create_dir_all(data_dir) {
        eprintln!("创建数据目录失败: {e}");
        std::process::exit(1);
    }
    let env_path = data_dir.join(".env");
    if env_path.exists() {
        println!("已存在 {}，跳过初始化", env_path.display());
    } else if std::fs::write(&env_path, SERVICE_ENV_TEMPLATE).is_err() {
        eprintln!("写入 .env 失败");
        std::process::exit(1);
    }
    println!("服务模式数据目录: {}", data_dir.display());
    println!("启动服务: oce serve --data-dir {}", data_dir.display());
}

async fn serve(data_dir: PathBuf, env_file: Option<PathBuf>, host: String, port: u16, verbose: u8) {
    let env_path = env_file.unwrap_or_else(|| data_dir.join(".env"));
    if env_path.exists() {
        let _ = dotenvy::from_path(&env_path);
    }
    let level = match verbose { 0 => "warn", 1 => "info", _ => "debug" };
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(format!("oce={level}"))),
        )
        .init();

    let settings = oce_infra::settings::Settings::from_env();
    let container = match oce_app::container::Container::build(settings).await {
        Ok(c) => c,
        Err(e) => { eprintln!("服务装配失败: {e}"); std::process::exit(1); }
    };

    let state = routes::AppState {
        application: container.application.clone(),
        container: container.clone(),
    };
    let app = routes::router(state).layer(
        tower_http::cors::CorsLayer::new()
            .allow_origin(tower_http::cors::AllowOrigin::list(
                parse_cors_origins(&container.settings.cors_origins)
                    .into_iter()
                    .filter_map(|o| o.parse().ok()),
            ))
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PATCH,
                axum::http::Method::DELETE,
                axum::http::Method::OPTIONS,
            ])
            .allow_headers([axum::http::header::AUTHORIZATION, axum::http::header::CONTENT_TYPE])
            .max_age(std::time::Duration::from_secs(600)),
    );

    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], port)));
    println!("OpenContextEngine (Rust) listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}

fn parse_cors_origins(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
