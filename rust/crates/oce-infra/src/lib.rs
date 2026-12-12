//! OpenContextEngine 基础设施层。
//!
//! 依赖方向：只实现 oce-core 的协议；只能由 composition root（oce-app/oce-server）装配。
//! 元数据走 PostgreSQL，队列走 Redis，向量后端为 pgvector 或 TriviumDB 单文件。

pub mod credentials;
pub mod memory_guard;
pub mod openai;
pub mod resource_sampler;
pub mod pg;
pub mod pgvector;
pub mod redis_queue;
pub mod settings;
pub mod systemone;
pub mod trivium;
