//! IndexingPipeline — 索引编排。
//!
//! 职责：
//! - ingest: 轻量入库（元数据 + staging，切块推给 worker/同步路径），立刻返回
//! - embed_pending: 待嵌入 blob → 切块 → 向量化 → 写回 → Blob 置 ready + 路径索引
//!
//! 关键约束（历史事故修复的保留）：
//! - READY 必须意味着「可被检索」：嵌入开关关闭时保持 pending 且保留 staging，
//!   绝不 mark_ready，避免「有 chunk、零向量」的 blob 被点亮后检索恒空。

use crate::blob::{Blob, BlobStatus};
use crate::chunk::lang::detect_language;
use crate::chunk::Chunker;
use crate::chunk::{is_meaningful, Chunk, LocatedChunk};
use crate::error::OceResult;
use crate::path_doc::{build_path_document, is_indexable_path};
use crate::search::{
    DocumentBlockInput, DocumentUpsert, Embedder, PathDoc, PathSearchStore, VectorIndex,
    VectorUpsert,
};
use crate::source_filter::{is_binary_source, is_ignored_source_path};
use async_trait::async_trait;
use rayon::prelude::*;

/// 事件类型常量（与 Python 对齐）。
pub const EVENT_BLOB_CREATED: &str = "blob.created";
pub const EVENT_BLOB_READY: &str = "blob.ready";
pub const EVENT_BLOB_FAILED: &str = "blob.failed";

/// 领域事件。
#[derive(Debug, Clone)]
pub struct DomainEvent {
    pub event_type: String,
    pub data: serde_json::Value,
}

/// scope 内 blob 的状态汇总（就绪度上报用）。
///
/// 只统计**库里存在**的行；范围内但库里没有的条数由调用方按
/// `scope_size - ready - pending - failed` 推出，算作 pending（还没上传完）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlobStatusSummary {
    pub ready: usize,
    pub pending: usize,
    pub failed: usize,
    /// 首个非空错误原因（`failed > 0` 时才有意义）。
    pub last_error_type: Option<String>,
}

/// Blob/Chunk 元数据的仓储端口（infrastructure 实现；对应 Python repositories）。
#[async_trait]
pub trait BlobRepository: Send + Sync {
    async fn get(&self, blob_name: &str) -> OceResult<Option<Blob>>;
    async fn save(&self, blob: &Blob) -> OceResult<()>;
    async fn delete(&self, blob_name: &str) -> OceResult<()>;
    async fn save_staging(&self, blob_name: &str, content: &str) -> OceResult<()>;
    async fn get_staging(&self, blob_name: &str) -> OceResult<Option<String>>;
    async fn delete_staging(&self, blob_name: &str) -> OceResult<()>;
    /// 取 pending 状态的 blob（限定 blob_names 时只取其中 pending 的）。
    async fn find_pending(&self, blob_names: Option<&[String]>) -> OceResult<Vec<Blob>>;
    /// scope 内 blob 的状态汇总（检索就绪度上报用）。
    /// 必须是**一次查询**、不加载 chunk——它在每次检索的入口上跑。
    async fn status_summary(&self, blob_names: &[String]) -> OceResult<BlobStatusSummary>;
    /// 按 last_seen 找过期 blob（GC 用）。
    async fn find_expired(&self, ttl_days: u32, batch_size: usize) -> OceResult<Vec<String>>;
    /// 批量存在性检查。
    async fn exists_many(
        &self,
        blob_names: &[String],
    ) -> OceResult<std::collections::HashMap<String, bool>>;
    async fn get_many(
        &self,
        blob_names: &[String],
    ) -> OceResult<std::collections::HashMap<String, Blob>>;
    /// 取已存在但未嵌入的 chunk 出现位置（LocatedChunk），按 blob 批量。
    async fn find_pending_chunks_for_blobs(
        &self,
        blob_names: &[String],
    ) -> OceResult<Vec<LocatedChunk>>;
    /// 保存切块结果（chunk 内容按 content_hash 去重 + blob_chunk 出现位置）。
    async fn save_chunks(&self, blob_name: &str, chunks: &[Chunk]) -> OceResult<()>;
    /// 批量保存多个 blob 的切块结果。默认逐个转发；基础设施可覆写为单事务批量。
    async fn save_chunks_many(&self, batches: &[(String, Vec<Chunk>)]) -> OceResult<()> {
        for (blob_name, chunks) in batches {
            self.save_chunks(blob_name, chunks).await?;
        }
        Ok(())
    }
    /// 批量读取 staging 内容。默认逐个转发；基础设施可覆写为单查询批量。
    async fn get_staging_many(
        &self,
        blob_names: &[String],
    ) -> OceResult<Vec<(String, Option<String>)>> {
        let mut out = Vec::with_capacity(blob_names.len());
        for name in blob_names {
            out.push((name.clone(), self.get_staging(name).await?));
        }
        Ok(out)
    }
    /// 标记 chunk 已嵌入（按 content_hash）。
    async fn mark_embedded(&self, content_hashes: &[String]) -> OceResult<()>;
    /// 全部 blob 名（工作区嵌入式模式的删除/重建用）。
    async fn find_all_blob_names(&self) -> OceResult<Vec<String>>;
    /// 全部 pending blob 名。队列对账要全集，且只需要标识不需要聚合。
    async fn list_pending_names(&self) -> OceResult<Vec<String>>;
    /// 查有 staging 但长时间未处理的 pending blob（requeue-stale 用）。
    async fn find_stale_with_staging(
        &self,
        stale_hours: i64,
        limit: usize,
    ) -> OceResult<Vec<String>>;
}

/// 嵌入开关端口（对应 Python settings.embedding.enabled 的运行时读取）。
pub trait EmbeddingGate: Send + Sync {
    fn enabled(&self) -> bool;
}

pub struct IndexingPipeline {
    pub chunker: Box<dyn Chunker>,
    pub embedder: std::sync::Arc<dyn Embedder>,
    pub vector_index: std::sync::Arc<dyn VectorIndex>,
    pub blob_repo: std::sync::Arc<dyn BlobRepository>,
    pub path_store: Option<std::sync::Arc<dyn PathSearchStore>>,
    pub embedding_gate: std::sync::Arc<dyn EmbeddingGate>,
    pub embed_batch_size: usize,
    /// 规则层文件描述注入 embedding_text（RETRIEVAL_FILE_DESC_ENABLED）。
    /// 改变嵌入文本语义，开启时模型指纹带 etext=v2 强制重建索引。
    pub file_desc_enabled: bool,
}

impl IndexingPipeline {
    pub fn new(
        chunker: Box<dyn Chunker>,
        embedder: std::sync::Arc<dyn Embedder>,
        vector_index: std::sync::Arc<dyn VectorIndex>,
        blob_repo: std::sync::Arc<dyn BlobRepository>,
        path_store: Option<std::sync::Arc<dyn PathSearchStore>>,
        embedding_gate: std::sync::Arc<dyn EmbeddingGate>,
    ) -> Self {
        Self {
            chunker,
            embedder,
            vector_index,
            blob_repo,
            path_store,
            embedding_gate,
            embed_batch_size: 64,
            file_desc_enabled: false,
        }
    }

    /// 轻量入库：只写元数据，切块+嵌入由 embed_pending 完成。
    /// blob_name 由调用方按内容哈希算好传入；客户端轮询 ready 状态。
    pub async fn ingest(&self, blob_name: &str, path: &str, content: &str) -> OceResult<u64> {
        let existing = self.blob_repo.get(blob_name).await?;
        let binary = is_binary_source(content);
        if binary || is_ignored_source_path(path) {
            if existing.as_ref().is_some_and(|b| !b.chunks.is_empty()) {
                self.vector_index.delete(&[blob_name.to_string()]).await?;
                self.blob_repo.delete(blob_name).await?;
            }
            let blob = Blob::new(
                blob_name,
                path,
                BlobStatus::Ready,
                content.len() as u64,
                detect_language(path).map(String::from),
                if binary { "binary" } else { "ignored" },
            );
            self.blob_repo.save(&blob).await?;
            return Ok(0);
        }

        if let Some(existing) = existing {
            if matches!(existing.status, BlobStatus::Pending | BlobStatus::Ready) {
                let mut existing = existing;
                existing.touch();
                self.blob_repo.save(&existing).await?;
                return Ok(0); // 异步模式：不返回 chunk_count，客户端轮询
            }
        }

        let mut blob = Blob::new(
            blob_name,
            path,
            BlobStatus::Pending,
            content.len() as u64,
            detect_language(path).map(String::from),
            "text",
        );
        blob.chunks = vec![]; // worker 负责切块后回填
        self.blob_repo.save(&blob).await?;
        self.blob_repo.save_staging(blob_name, content).await?;
        Ok(0)
    }

    /// 处理待嵌入 blob：切块（如需）→ 向量化 → 写回 → 置 ready。
    /// 返回嵌入条数。路径索引写入失败不影响主索引。
    pub async fn embed_pending(
        &self,
        blob_names: Option<&[String]>,
        mark_failures: bool,
    ) -> OceResult<usize> {
        let t_start = std::time::Instant::now();
        let blobs = self.blob_repo.find_pending(blob_names).await?;
        if blobs.is_empty() {
            return Ok(0);
        }
        tracing::info!(
            "[perf] embed_pending enter: blobs={} find={:?}",
            blobs.len(),
            t_start.elapsed()
        );

        let mut ready_blobs: Vec<Blob> = Vec::new();

        // 第一阶段：补切块（针对 ingest 只写元数据的 blob）。
        // staging 读取与写回走仓储端口；切块是 CPU 密集的
        // tree-sitter 解析，是全量索引的主要耗时——跨 blob 用 rayon 并行，
        // par_iter 保序收集，写回顺序与语义不变。
        let need_chunk_names: Vec<String> = blobs
            .iter()
            .filter(|b| b.chunks.is_empty())
            .map(|b| b.blob_name.clone())
            .collect();
        let staging_map: std::collections::HashMap<String, Option<String>> =
            if need_chunk_names.is_empty() {
                std::collections::HashMap::new()
            } else {
                self.blob_repo
                    .get_staging_many(&need_chunk_names)
                    .await?
                    .into_iter()
                    .collect()
            };
        let mut to_chunk: Vec<(&Blob, String)> = Vec::new();
        for blob in &blobs {
            if blob.chunks.is_empty() {
                match staging_map.get(&blob.blob_name) {
                    None | Some(None) => {
                        if blob.content_size == 0 {
                            // 空文件没有 staging 内容，无需切块，直接 ready
                            let mut b = blob.clone();
                            b.mark_ready();
                            self.blob_repo.save(&b).await?;
                            ready_blobs.push(b);
                        } else {
                            // staging 不存在（被清理或异常）：标记 error
                            let mut b = blob.clone();
                            b.mark_error("staging content not found");
                            self.blob_repo.save(&b).await?;
                        }
                    }
                    Some(Some(content)) => to_chunk.push((blob, content.clone())),
                }
            }
        }
        let chunked: Vec<(&Blob, Vec<Chunk>, Option<String>)> = to_chunk
            .par_iter()
            .map(|(blob, content)| {
                let chunks = self.chunker.chunk(content, &blob.path);
                // 静默丢代码（正文与 span 不符 / 实质重叠 / 非空行没人覆盖）
                // 必须变成可见的索引失败，而不是少索引一段实现。
                // 1 行边界共享（cAST 实测形态）只告警：它不丢代码，把整个文件判 error 更糟。
                let inspection = crate::chunk::validate::inspect_chunks(content, &chunks);
                if !inspection.boundary_overlaps.is_empty() {
                    tracing::warn!(
                        "chunk boundary overlap in {}: lines {:?} indexed twice",
                        blob.path,
                        inspection.boundary_overlaps
                    );
                }
                let invalid = inspection.hard.first().cloned();
                (*blob, chunks, invalid)
            })
            .collect();
        // 空切块与有切块分开处理：有切块的走一次批量事务写回
        let mut write_back: Vec<(String, Vec<Chunk>)> = Vec::new();
        for (blob, chunks, invalid) in &chunked {
            if invalid.is_none() && !chunks.is_empty() {
                write_back.push((blob.blob_name.clone(), chunks.clone()));
            }
        }
        if !write_back.is_empty() {
            self.blob_repo.save_chunks_many(&write_back).await?;
        }
        for (blob, chunks, invalid) in &chunked {
            if let Some(reason) = invalid {
                let mut b = (*blob).clone();
                b.mark_error(&format!("chunk validation: {reason}"));
                self.blob_repo.save(&b).await?;
                continue;
            }
            if chunks.is_empty() {
                let mut b = (*blob).clone();
                b.mark_ready();
                self.blob_repo.save(&b).await?;
                self.blob_repo.delete_staging(&blob.blob_name).await?;
                ready_blobs.push(b);
            } else {
                let mut b = (*blob).clone();
                b.chunks = chunks.iter().map(|c| c.to_ref()).collect();
                self.blob_repo.save(&b).await?;
            }
        }

        // 嵌入开关关闭：切块已落库，但没有任何向量。保持 pending 且保留 staging，
        // 待开关恢复、blob 重新入队后补嵌。
        if !self.embedding_gate.enabled() {
            return Ok(0);
        }
        tracing::info!(
            "[perf] stage1 chunk done: blobs={} elapsed={:?}",
            blobs.len(),
            t_start.elapsed()
        );

        // 第二阶段：嵌入。描述注入需要文件级 staging 内容（README 首段），
        let t_stage2 = std::time::Instant::now();
        // 与切块阶段共用同一 staging_map；切块阶段可能已消费过，这里按需补取。
        let desc_names: Vec<String> = if self.file_desc_enabled {
            blobs
                .iter()
                .filter(|b| {
                    crate::file_desc::description_needs_content(&b.path)
                        && !staging_map.contains_key(&b.blob_name)
                })
                .map(|b| b.blob_name.clone())
                .collect()
        } else {
            Vec::new()
        };
        let desc_staging = if desc_names.is_empty() {
            std::collections::HashMap::new()
        } else {
            self.blob_repo
                .get_staging_many(&desc_names)
                .await?
                .into_iter()
                .collect::<std::collections::HashMap<String, Option<String>>>()
        };
        let mut file_descs: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        if self.file_desc_enabled {
            for blob in &blobs {
                if !file_descs.contains_key(&blob.blob_name) {
                    let content = staging_map
                        .get(&blob.blob_name)
                        .or_else(|| desc_staging.get(&blob.blob_name))
                        .and_then(|c| c.as_deref());
                    let desc =
                        crate::file_desc::file_description(&blob.path, content.unwrap_or(""));
                    if !desc.is_empty() {
                        file_descs.insert(blob.blob_name.clone(), desc);
                    }
                }
            }
        }
        let names: Vec<String> = blobs.iter().map(|b| b.blob_name.clone()).collect();
        let pending = self.blob_repo.find_pending_chunks_for_blobs(&names).await?;
        // pending blob 不一定有 pending chunk：chunks.embedded 是内容级标记，
        // 一个 blob 被置回 pending（例如按 blob 状态重建）而它的 chunk 仍标记为
        // embedded 时，下面按 blob 的写入循环不会执行，blob 就永远停在 pending。
        // 这类 blob 视为「已有向量」直接收尾，由后续路径索引重建补位。
        let blobs_with_pending_chunks: std::collections::HashSet<&str> =
            pending.iter().map(|chunk| chunk.blob_name.as_str()).collect();
        let already_embedded: Vec<Blob> = blobs
            .iter()
            .filter(|b| !blobs_with_pending_chunks.contains(b.blob_name.as_str()))
            .cloned()
            .collect();
        let mut embedded = 0usize;

        let result: OceResult<()> = async {
            // 文档路径需要整篇正文：chunk 只有片段。按 blob 聚合后一次性写入文档，
            // 这样 TriviumDB 能把 chunk 组织成带结构清单的文档并获得位置索引。
            let mut by_blob: std::collections::BTreeMap<&str, Vec<&LocatedChunk>> =
                std::collections::BTreeMap::new();
            for chunk in &pending {
                by_blob.entry(chunk.blob_name.as_str()).or_default().push(chunk);
            }

            // 只为本次这批 blob 取 staging 全文（尚未 delete_staging）。
            let doc_names: Vec<String> = by_blob.keys().map(|s| (*s).to_string()).collect();
            let mut doc_content: std::collections::HashMap<String, String> = self
                .blob_repo
                .get_staging_many(&doc_names)
                .await?
                .into_iter()
                .filter_map(|(name, content)| content.map(|c| (name, c)))
                .collect();

            // 批量嵌入：仍按 embed_batch_size 分片，避免超大批次。
            let mut vectors_by_chunk: std::collections::HashMap<String, Vec<f32>> =
                std::collections::HashMap::new();
            for batch in pending.chunks(self.embed_batch_size) {
                let texts: Vec<String> = batch
                    .iter()
                    .map(|c| embedding_text(c, file_descs.get(&c.blob_name).map(String::as_str)))
                    .collect();
                let vectors = self.embedder.embed_documents(texts).await?;
                if vectors.len() != batch.len() {
                    return Err(crate::error::OceError::new(
                        format!(
                            "Embedding count mismatch: expected {}, got {}",
                            batch.len(),
                            vectors.len()
                        ),
                        "EmbeddingMismatch",
                    ));
                }
                for (chunk, vector) in batch.iter().zip(vectors) {
                    vectors_by_chunk.insert(chunk.chunk_id(), vector);
                }
                // 注意：chunks.embedded 在**向量真正写入之后**才标记（见下方
                // mark_embedded 调用）。此前在这里就置 true，一旦 upsert 失败，
                // chunks 已是 embedded 而 chunk_vectors 为空，重传也不会补嵌。
                embedded += batch.len();
            }

            // 逐 blob 组装文档并写入。
            for (blob_name, chunks) in &by_blob {
                let Some(content) = doc_content.remove(*blob_name) else {
                    // 无 staging 全文（异常/已清理）：退化为纯 chunk 写入，保证不丢向量。
                    let items: Vec<VectorUpsert> = chunks
                        .iter()
                        .filter_map(|c| {
                            let vector = vectors_by_chunk.get(&c.chunk_id())?.clone();
                            Some(VectorUpsert {
                                chunk_id: c.chunk_id(),
                                content_hash: c.content_hash.clone(),
                                blob_name: c.blob_name.clone(),
                                content: c.content.clone(),
                                vector,
                                path: c.path.clone(),
                                start_line: c.start_line,
                                end_line: c.end_line,
                            })
                        })
                        .collect();
                    if !items.is_empty() {
                        self.vector_index.upsert(items).await?;
                    }
                    continue;
                };

                let content_hash = content_hash_of(&content);
                let mut items: Vec<VectorUpsert> = Vec::with_capacity(chunks.len());
                let mut blocks: Vec<DocumentBlockInput> = Vec::with_capacity(chunks.len());
                // 行首字节偏移表：把 1-based 行区间换成字节范围。
                let line_offsets = line_byte_offsets(&content);
                for chunk in chunks {
                    let Some(vector) = vectors_by_chunk.get(&chunk.chunk_id()).cloned() else {
                        continue;
                    };
                    let Some((start_byte, end_byte)) =
                        line_span_to_bytes(&line_offsets, &content, chunk.start_line, chunk.end_line)
                    else {
                        continue;
                    };
                    items.push(VectorUpsert {
                        chunk_id: chunk.chunk_id(),
                        content_hash: chunk.content_hash.clone(),
                        blob_name: chunk.blob_name.clone(),
                        content: chunk.content.clone(),
                        vector: vector.clone(),
                        path: chunk.path.clone(),
                        start_line: chunk.start_line,
                        end_line: chunk.end_line,
                    });
                    blocks.push(DocumentBlockInput {
                        key: chunk.chunk_id(),
                        kind: "chunk".into(),
                        start_byte,
                        end_byte,
                        node_id: Some(1),
                        vector,
                        payload: serde_json::json!({
                            "chunk_id": chunk.chunk_id(),
                            "content_hash": chunk.content_hash,
                            "content": chunk.content,
                            "path": chunk.path,
                            "start_line": chunk.start_line,
                            "end_line": chunk.end_line,
                        }),
                    });
                }
                if blocks.is_empty() {
                    continue;
                }
                // 先写 chunk 向量节点：upsert_documents 只负责文档结构，
                // 不具备文档能力的后端（pgvector）默认返回 Unsupported。
                // 漏掉这一步会让 chunk_vectors 为空，dense 召回对所有查询返回 0 条。
                self.vector_index.upsert(items).await?;
                self.vector_index
                    .upsert_documents(vec![DocumentUpsert {
                        blob_name: (*blob_name).to_string(),
                        path: chunks[0].path.clone(),
                        content,
                        content_hash,
                        blocks,
                    }])
                    .await?;
            }
            // 向量与文档都写成功后才标记 embedded：否则 chunks 已是 embedded、
            // chunk_vectors 为空，重传不会补嵌（曾导致 dense 召回全 0 条）。
            let embedded_hashes: Vec<String> = by_blob
                .values()
                .flat_map(|chunks| chunks.iter().map(|c| c.content_hash.clone()))
                .collect();
            let mut seen_hashes = std::collections::HashSet::new();
            let embedded_hashes: Vec<String> = embedded_hashes
                .into_iter()
                .filter(|hash| seen_hashes.insert(hash.clone()))
                .collect();
            self.blob_repo.mark_embedded(&embedded_hashes).await?;
            Ok(())
        }
        .await;

        if let Err(exc) = result {
            if mark_failures {
                // 整批失败：本批所有 blob 都可能未写入（向量写入是按 blob 循环的，
                // 无法区分已完成与未完成），统一标记 error 并保留原因，避免
                // 停在 pending 让客户端无限轮询。
                for blob in &blobs {
                    let mut b = blob.clone();
                    b.mark_error(format!("{exc}"));
                    self.blob_repo.save(&b).await?;
                }
            }
            return Err(exc);
        }

        // 第三阶段：标记 ready + 清理 staging
        tracing::info!(
            "[perf] stage2 embed done: blobs={} elapsed={:?}",
            blobs.len(),
            t_stage2.elapsed()
        );
        for blob in &blobs {
            if blob.status == BlobStatus::Pending {
                let mut b = blob.clone();
                b.mark_ready();
                self.blob_repo.save(&b).await?;
                self.blob_repo.delete_staging(&blob.blob_name).await?;
                ready_blobs.push(b);
            }
        }
        // 无 pending chunk 的 blob 单独计时，便于识别「状态被置回 pending
        // 但内容已嵌入」这类不一致（本次出现的正是这种情况）。
        if !already_embedded.is_empty() {
            tracing::info!(
                "embed_pending: {} blob(s) had no pending chunk, marked ready without re-embedding",
                already_embedded.len()
            );
        }

        // 路径索引写入失败不应影响主索引（chunk 已嵌入、blob 已 ready），仅记日志
        let t_stage3 = std::time::Instant::now();
        self.index_paths(&ready_blobs).await;
        tracing::info!(
            "[perf] stage3 ready+paths done: blobs={} elapsed={:?}",
            ready_blobs.len(),
            t_stage3.elapsed()
        );
        Ok(embedded)
    }

    /// 把 ready blob 的路径写入路径索引（文件名查询专用通道）。
    /// 放在 embed_pending 完成后统一批量写入，避免 ingest 阶段多一次 embedding。
    async fn index_paths(&self, blobs: &[Blob]) {
        let t_paths = std::time::Instant::now();
        let Some(path_store) = &self.path_store else {
            return;
        };
        let indexable: Vec<&Blob> = blobs
            .iter()
            .filter(|b| is_indexable_path(&b.path))
            .collect();
        if indexable.is_empty() {
            return;
        }
        let docs: Vec<(String, String, String)> = indexable
            .iter()
            .map(|b| {
                (
                    b.blob_name.clone(),
                    b.path.clone(),
                    build_path_document(&b.path),
                )
            })
            .collect();
        let texts: Vec<String> = docs.iter().map(|(_, _, doc)| doc.clone()).collect();
        match self.embedder.embed_documents(texts).await {
            Ok(vectors) => {
                let path_docs: Vec<PathDoc> = docs
                    .into_iter()
                    .zip(vectors.into_iter())
                    .map(|((blob_name, path, path_document), path_vector)| PathDoc {
                        path_id: format!("path_{blob_name}"),
                        blob_name,
                        path,
                        path_document,
                        path_vector,
                    })
                    .collect();
                let count = path_docs.len();
                match path_store.insert(path_docs).await {
                    Ok(_) => tracing::info!(
                        "path index write: {} blobs elapsed={:?}",
                        count,
                        t_paths.elapsed()
                    ),
                    Err(exc) => {
                        tracing::warn!("path index write failed for {} blobs: {}", count, exc)
                    }
                }
            }
            Err(exc) => tracing::warn!("path index embed failed: {}", exc),
        }
    }
}

/// 嵌入输入文本（与 Python `LocatedChunk.embedding_text` 一致）。
/// description 非空时插入 path 与正文之间（借鉴 BCE embedDocText：
/// 清单/配置文件的桥接句让自然语言查询够得着无词法重叠的内容）。
fn embedding_text(chunk: &LocatedChunk, description: Option<&str>) -> String {
    match description {
        Some(desc) if !desc.is_empty() => {
            format!("File: {}\n{}\n\n{}", chunk.path, desc, chunk.content)
        }
        _ => format!("File: {}\n\n{}", chunk.path, chunk.content),
    }
}

/// 判定内容是否可切块（re-export 便捷用）。
pub fn content_meaningful(content: &str) -> bool {
    is_meaningful(content)
}

/// `_classify` 的 blob 状态分类（find_missing / blob-status 共用）。
/// 依赖仅限 BlobRepository 端口方法，放 core 供仓储实现共享。
/// 三分类版本：把 error 从 nonindexed 里拆出来。
///
/// 只用 `!is_ready()` 会把 error 也算成「还在索引」，客户端于是无限轮询
/// 一个永远不会 ready 的 blob。error 是终态，必须单独上报。
pub async fn classify_blob_status_detailed(
    repo: &dyn BlobRepository,
    blob_names: Vec<String>,
) -> OceResult<(Vec<String>, Vec<String>, Vec<String>)> {
    if blob_names.is_empty() {
        return Ok((vec![], vec![], vec![]));
    }
    let exists = repo.exists_many(&blob_names).await?;
    let unknown: Vec<String> = blob_names
        .iter()
        .filter(|n| !exists.get(*n).copied().unwrap_or(false))
        .cloned()
        .collect();
    let existing: Vec<String> = blob_names
        .iter()
        .filter(|n| exists.get(*n).copied().unwrap_or(false))
        .cloned()
        .collect();
    let blobs = repo.get_many(&existing).await?;
    let mut failed: Vec<String> = Vec::new();
    let mut nonindexed: Vec<String> = Vec::new();
    for name in existing {
        match blobs.get(&name).map(|b| &b.status) {
            Some(BlobStatus::Ready) => {}
            Some(BlobStatus::Error) => failed.push(name),
            _ => nonindexed.push(name),
        }
    }
    Ok((unknown, nonindexed, failed))
}

pub async fn classify_blob_status(
    repo: &dyn BlobRepository,
    blob_names: Vec<String>,
) -> OceResult<(Vec<String>, Vec<String>)> {
    if blob_names.is_empty() {
        return Ok((vec![], vec![]));
    }
    let exists = repo.exists_many(&blob_names).await?;
    let unknown: Vec<String> = blob_names
        .iter()
        .filter(|n| !exists.get(*n).copied().unwrap_or(false))
        .cloned()
        .collect();
    let existing: Vec<String> = blob_names
        .iter()
        .filter(|n| exists.get(*n).copied().unwrap_or(false))
        .cloned()
        .collect();
    let blobs = repo.get_many(&existing).await?;
    let nonindexed: Vec<String> = existing
        .iter()
        .filter(|n| blobs.get(*n).map(|b| !b.is_ready()).unwrap_or(true))
        .cloned()
        .collect();
    Ok((unknown, nonindexed))
}


/// 整篇正文的内容寻址摘要（sha256 hex），与 `Chunk::compute_hash` 同算法。
pub fn content_hash_of(content: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(content.as_bytes()))
}

/// 每行起始字节偏移（0-based 行号 → 字节偏移；末尾追加 `content.len()` 哨兵）。
fn line_byte_offsets(content: &str) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(64);
    offsets.push(0usize);
    for (idx, byte) in content.bytes().enumerate() {
        if byte == b'\n' {
            offsets.push(idx + 1);
        }
    }
    offsets
}

/// 1-based 闭区间行跨度 → 字节范围 `[start, end)`。
///
/// 返回 `None` 表示行号越界（调用方跳过该块，不写坏文档）。
fn line_span_to_bytes(
    offsets: &[usize],
    content: &str,
    start_line: u32,
    end_line: u32,
) -> Option<(usize, usize)> {
    if start_line == 0 || end_line < start_line {
        return None;
    }
    let start_idx = (start_line - 1) as usize;
    let end_idx = (end_line - 1) as usize;
    if start_idx >= offsets.len() || end_idx >= offsets.len() {
        return None;
    }
    let start = offsets[start_idx];
    let end = if end_idx + 1 < offsets.len() {
        offsets[end_idx + 1]
    } else {
        content.len()
    };
    (start <= end && end <= content.len()).then_some((start, end))
}
