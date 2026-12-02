use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

/// Hashes a password into the PHC format (Argon2id, random salt).
pub fn hash(password: &str) -> argon2::password_hash::Result<String> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

/// Returns `false` if the password is wrong or the stored hash cannot be parsed.
pub fn verify(password: &str, stored_hash: &str) -> bool {
    PasswordHash::new(stored_hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifie_uniquement_le_bon_mot_de_passe() {
        let stored = hash("secret-123").unwrap();
        assert!(stored.starts_with("$argon2id$"));
        assert!(verify("secret-123", &stored));
        assert!(!verify("autre", &stored));
    }

    #[test]
    fn refuse_le_hash_factice_du_dataset() {
        let placeholder = "$argon2id$v=19$m=19456,t=2,p=1$PLACEHOLDER$PLACEHOLDER";
        assert!(!verify("PLACEHOLDER", placeholder));
    }
}
