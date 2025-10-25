use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::{RngCore, rngs::OsRng};

const KEY_SIZE: usize = 32;
const NONCE_SIZE: usize = 12;

pub struct Crypto {
    cipher: Aes256Gcm,
}

impl Crypto {
    pub fn new(password: &str) -> Self {
        // パスワードから鍵を生成（本番環境ではPBKDF2等を使用すべき）
        let mut key = [0u8; KEY_SIZE];
        let password_bytes = password.as_bytes();
        for (i, byte) in password_bytes.iter().enumerate().take(KEY_SIZE) {
            key[i] = *byte;
        }

        let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
        Crypto { cipher }
    }

    pub fn encrypt(&self, data: &[u8]) -> Result<(Vec<u8>, Vec<u8>, Vec<u8>), String> {
        let mut nonce_bytes = [0u8; NONCE_SIZE];
        OsRng.fill_bytes(&mut nonce_bytes);
        #[allow(deprecated)]
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = self.cipher
            .encrypt(nonce, data)
            .map_err(|e| format!("Encryption failed: {}", e))?;

        // AES-GCMは認証タグが含まれている
        let tag = ciphertext[ciphertext.len() - 16..].to_vec();
        let encrypted = ciphertext[..ciphertext.len() - 16].to_vec();

        Ok((encrypted, nonce_bytes.to_vec(), tag))
    }

    pub fn decrypt(&self, encrypted: &[u8], nonce: &[u8], tag: &[u8]) -> Result<Vec<u8>, String> {
        #[allow(deprecated)]
        let nonce = Nonce::from_slice(nonce);

        // 暗号文と認証タグを結合
        let mut ciphertext = encrypted.to_vec();
        ciphertext.extend_from_slice(tag);

        self.cipher
            .decrypt(nonce, ciphertext.as_ref())
            .map_err(|e| format!("Decryption failed: {}", e))
    }
}
