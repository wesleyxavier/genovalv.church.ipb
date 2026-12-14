//! Binding R2 (`STORAGE`), simulado em disco pelo `wrangler dev`.

use async_trait::async_trait;
use chrono::DateTime;
use genova_core::application::ports::{ObjectMeta, ObjectStorePort, StorageError, StoredObject};
use worker::{Bucket, HttpMetadata, Object};

pub struct R2ObjectStore {
    bucket: Bucket,
}

impl R2ObjectStore {
    pub fn new(bucket: Bucket) -> Self {
        Self { bucket }
    }
}

fn falha<E>(_: E) -> StorageError {
    StorageError::Unavailable
}

fn meta(object: &Object) -> ObjectMeta {
    let millis = object.uploaded().as_millis() as i64;
    ObjectMeta {
        key: object.key(),
        size: object.size(),
        content_type: object.http_metadata().content_type.unwrap_or_default(),
        uploaded_at: DateTime::from_timestamp_millis(millis).unwrap_or_default(),
    }
}

#[async_trait(?Send)]
impl ObjectStorePort for R2ObjectStore {
    async fn put(&self, key: &str, content_type: &str, bytes: Vec<u8>) -> Result<(), StorageError> {
        let metadata = HttpMetadata {
            content_type: Some(content_type.to_string()),
            ..Default::default()
        };
        self.bucket
            .put(key, bytes)
            .http_metadata(metadata)
            .execute()
            .await
            .map_err(falha)?;
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<StoredObject>, StorageError> {
        let Some(object) = self.bucket.get(key).execute().await.map_err(falha)? else {
            return Ok(None);
        };
        let body = object.body().ok_or(StorageError::Unavailable)?;
        let bytes = body.bytes().await.map_err(falha)?;
        Ok(Some(StoredObject {
            meta: meta(&object),
            bytes,
        }))
    }

    async fn head(&self, key: &str) -> Result<Option<ObjectMeta>, StorageError> {
        Ok(self
            .bucket
            .head(key)
            .await
            .map_err(falha)?
            .as_ref()
            .map(meta))
    }

    async fn list(&self, prefix: &str) -> Result<Vec<ObjectMeta>, StorageError> {
        let mut out = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut list = self.bucket.list().prefix(prefix);
            if let Some(c) = &cursor {
                list = list.cursor(c);
            }
            let page = list.execute().await.map_err(falha)?;
            out.extend(page.objects().iter().map(meta));
            cursor = page.cursor();
            if !page.truncated() || cursor.is_none() {
                return Ok(out);
            }
        }
    }

    async fn delete(&self, key: &str) -> Result<(), StorageError> {
        self.bucket.delete(key).await.map_err(falha)
    }
}

/// Fase 7: URLs SigV4 do R2. Stub que falha de forma explícita.
#[cfg(feature = "prod-cloud")]
pub struct R2PresignedAdapter;

#[cfg(feature = "prod-cloud")]
#[async_trait(?Send)]
impl genova_core::application::ports::FileStoragePort for R2PresignedAdapter {
    async fn presign_put(
        &self,
        _key: &str,
        _content_type: &str,
        _max_bytes: u64,
        _ttl_secs: u32,
    ) -> Result<genova_core::application::ports::PresignedUrl, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn presign_get(
        &self,
        _key: &str,
        _ttl_secs: u32,
    ) -> Result<genova_core::application::ports::PresignedUrl, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn head(&self, _key: &str) -> Result<Option<ObjectMeta>, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn sha256(&self, _key: &str) -> Result<Option<String>, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn list(&self, _prefix: &str) -> Result<Vec<ObjectMeta>, StorageError> {
        Err(StorageError::Unavailable)
    }

    async fn delete(&self, _key: &str) -> Result<(), StorageError> {
        Err(StorageError::Unavailable)
    }
}
