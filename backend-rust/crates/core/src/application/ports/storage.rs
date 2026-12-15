use async_trait::async_trait;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    InvalidKey,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresignedUrl {
    /// Relativa (mesma origem) no storage local; absoluta no R2.
    pub url: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectMeta {
    pub key: String,
    pub size: u64,
    pub content_type: String,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub meta: ObjectMeta,
    pub bytes: Vec<u8>,
}

#[async_trait(?Send)]
pub trait FileStoragePort {
    async fn presign_put(
        &self,
        key: &str,
        content_type: &str,
        max_bytes: u64,
        ttl_secs: u32,
    ) -> Result<PresignedUrl, StorageError>;
    async fn presign_get(&self, key: &str, ttl_secs: u32) -> Result<PresignedUrl, StorageError>;
    async fn head(&self, key: &str) -> Result<Option<ObjectMeta>, StorageError>;
    /// SHA-256 em hexadecimal do conteúdo gravado; `None` quando a chave não existe.
    async fn sha256(&self, key: &str) -> Result<Option<String>, StorageError>;
    async fn list(&self, prefix: &str) -> Result<Vec<ObjectMeta>, StorageError>;
    async fn delete(&self, key: &str) -> Result<(), StorageError>;
}

/// Armazenamento de objetos por trás do adapter local (binding R2 simulado).
#[async_trait(?Send)]
pub trait ObjectStorePort {
    async fn put(&self, key: &str, content_type: &str, bytes: Vec<u8>) -> Result<(), StorageError>;
    async fn get(&self, key: &str) -> Result<Option<StoredObject>, StorageError>;
    async fn head(&self, key: &str) -> Result<Option<ObjectMeta>, StorageError>;
    async fn list(&self, prefix: &str) -> Result<Vec<ObjectMeta>, StorageError>;
    async fn delete(&self, key: &str) -> Result<(), StorageError>;
}
