//! `LocalDiskStorageAdapter` (design D26): URLs HMAC de curta duração para
//! `/api/_local-storage/{key}`, gravando no R2 simulado do `wrangler dev`.

use std::rc::Rc;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

use crate::application::ports::{
    ClockPort, FileStoragePort, ObjectMeta, ObjectStorePort, PresignedUrl, StorageError,
};

pub const LOCAL_STORAGE_PREFIX: &str = "/api/_local-storage/";

/// Recusa caminhos absolutos, `..` e caracteres fora de `[A-Za-z0-9._/-]`.
pub fn chave_valida(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 255
        && !key.starts_with('/')
        && !key.contains("..")
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
}

fn content_type_valido(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '+'))
}

pub struct LocalDiskStorageAdapter {
    pub store: Rc<dyn ObjectStorePort>,
    pub clock: Rc<dyn ClockPort>,
    pub secret: Vec<u8>,
}

/// Campos cobertos pela assinatura.
pub struct Assinado<'a> {
    pub method: &'a str,
    pub key: &'a str,
    pub expires: i64,
    pub max_bytes: u64,
    pub content_type: &'a str,
}

impl LocalDiskStorageAdapter {
    fn mac(&self, a: &Assinado<'_>) -> Result<Hmac<Sha256>, StorageError> {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.secret).map_err(|_| StorageError::Unavailable)?;
        let dados = format!(
            "{}\n{}\n{}\n{}\n{}",
            a.method, a.key, a.expires, a.max_bytes, a.content_type
        );
        mac.update(dados.as_bytes());
        Ok(mac)
    }

    /// Comparação em tempo constante, mais validade.
    pub fn verificar(&self, dados: &Assinado<'_>, assinatura_hex: &str) -> bool {
        let Some(assinatura) = decode_hex(assinatura_hex) else {
            return false;
        };
        dados.expires > self.clock.now_utc().timestamp()
            && chave_valida(dados.key)
            && self
                .mac(dados)
                .is_ok_and(|mac| mac.verify_slice(&assinatura).is_ok())
    }

    fn assinar(
        &self,
        method: &str,
        key: &str,
        content_type: &str,
        max_bytes: u64,
        ttl_secs: u32,
    ) -> Result<PresignedUrl, StorageError> {
        if !chave_valida(key) {
            return Err(StorageError::InvalidKey);
        }
        let expires_at: DateTime<Utc> =
            self.clock.now_utc() + Duration::seconds(i64::from(ttl_secs));
        let expires = expires_at.timestamp();
        let mac = self.mac(&Assinado {
            method,
            key,
            expires,
            max_bytes,
            content_type,
        })?;
        let sig: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        // Content-type validado: só `/` e `+` precisam de escape na query.
        let ct = content_type.replace('/', "%2F").replace('+', "%2B");
        let url =
            format!("{LOCAL_STORAGE_PREFIX}{key}?exp={expires}&max={max_bytes}&ct={ct}&sig={sig}");
        Ok(PresignedUrl { url, expires_at })
    }
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) || !value.is_ascii() {
        return None;
    }
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).ok())
        .collect()
}

#[async_trait(?Send)]
impl FileStoragePort for LocalDiskStorageAdapter {
    async fn presign_put(
        &self,
        key: &str,
        content_type: &str,
        max_bytes: u64,
        ttl_secs: u32,
    ) -> Result<PresignedUrl, StorageError> {
        if !content_type_valido(content_type) {
            return Err(StorageError::InvalidKey);
        }
        self.assinar("PUT", key, content_type, max_bytes, ttl_secs)
    }

    async fn presign_get(&self, key: &str, ttl_secs: u32) -> Result<PresignedUrl, StorageError> {
        self.assinar("GET", key, "", 0, ttl_secs)
    }

    async fn head(&self, key: &str) -> Result<Option<ObjectMeta>, StorageError> {
        self.store.head(key).await
    }

    async fn sha256(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.store.get(key).await?.map(|objeto| {
            Sha256::digest(&objeto.bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()
        }))
    }

    async fn list(&self, prefix: &str) -> Result<Vec<ObjectMeta>, StorageError> {
        self.store.list(prefix).await
    }

    async fn delete(&self, key: &str) -> Result<(), StorageError> {
        self.store.delete(key).await
    }
}
