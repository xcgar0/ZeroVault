use argon2::{Argon2, Params, Algorithm, Version};
use rand::rngs::OsRng;
use rand::RngCore;
use zeroize::Zeroize;

/// Generate a 16-byte cryptographically secure random salt.
pub fn generate_salt() -> [u8; 16] {
    let mut s = [0u8; 16];
    OsRng.fill_bytes(&mut s);
    s
}

/// Derive a key from `password` and `salt` using Argon2id.
///
/// - `hash_len`: output key length in bytes
/// - `mem_cost_kib`: memory cost in KiB (e.g. 65536 for 64 MiB)
/// - `time_cost`: number of iterations
/// - `parallelism`: degree of parallelism
pub fn derive_key(
    password: &str,
    salt: &[u8],
    hash_len: usize,
    mem_cost_kib: u32,
    time_cost: u32,
    parallelism: u32,
) -> Result<Vec<u8>, String> {
    let params = Params::new(mem_cost_kib, time_cost, parallelism, Some(hash_len as u32))
        .map_err(|e| format!("invalid argon2 params: {}", e))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    // copy password bytes into a zeroizable buffer
    let mut pw = password.as_bytes().to_vec();
    let mut out = vec![0u8; hash_len];

    argon2
        .hash_password_into(&pw, salt, &mut out)
        .map_err(|e| format!("argon2 error: {}", e))?;

    // zeroize password bytes
    pw.zeroize();

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_consistent() {
        let salt = [0u8; 16];
        // use modest params for CI speed
        let k1 = derive_key("password", &salt, 32, 32, 1, 1).expect("derive");
        let k2 = derive_key("password", &salt, 32, 32, 1, 1).expect("derive");
        assert_eq!(k1, k2);
        assert_eq!(k1.len(), 32);
    }

    #[test]
    fn generate_salt_len() {
        let s = generate_salt();
        assert_eq!(s.len(), 16);
    }
}
