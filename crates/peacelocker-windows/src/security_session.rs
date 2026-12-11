//! PIN-gated access to the current-user DPAPI encrypted configuration.
//!
//! The PIN is an authentication gate; DPAPI remains responsible for protecting
//! the data-encryption key. No default PIN or plaintext fallback exists.

use peacelocker_security::{
<<<<<<< HEAD
    AuthError, LockoutState, PinAuthOutcome, PinError, RecoveryCodeError,
    authenticate_pin, generate_recovery_codes, hash_pin, verify_pin, RecoveryCodeSet,
=======
    AuthError, LockoutState, PinAuthOutcome, PinError, RecoveryCodeError, authenticate_pin,
    generate_recovery_codes, hash_pin,
>>>>>>> 3245969 (idk)
};
use peacelocker_storage::{ConfigDocument, EncryptedStore, StoreError};
use thiserror::Error;

use crate::DpapiKeyProtector;

const RECOVERY_CODE_COUNT: usize = 8;

#[derive(Debug, Error)]
pub enum SecuritySessionError {
    #[error("encrypted configuration storage failed")]
    Store(#[from] StoreError),
    #[error("PIN operation failed")]
    Pin(#[from] PinError),
    #[error("recovery-code operation failed")]
    Recovery(#[from] RecoveryCodeError),
    #[error("PIN authentication state is invalid")]
    Authentication(#[from] AuthError),
    #[error("security is already configured")]
    AlreadyConfigured,
    #[error("security has not been configured")]
    NotConfigured,
    #[error("the supplied recovery code is invalid or has already been used")]
    InvalidRecoveryCode,
    #[error("the current PIN is incorrect")]
    InvalidCurrentPin,
}

/// Result of first-run setup. Recovery codes are plaintext and must be shown
/// to the user once; only their Argon2id verifiers are persisted.
pub struct SetupResult {
    pub recovery_codes: Vec<String>,
}

/// Authenticated configuration session. Keep this object alive only while the
/// app is unlocked. Dropping it releases the in-memory configuration.
pub enum UnlockResult {
    Authenticated(SecuritySession),
    Rejected { attempts_remaining: u8 },
    LockedOut { until_unix: u64 },
}

pub struct SecuritySession {
    store: EncryptedStore<DpapiKeyProtector>,
    config: ConfigDocument,
}

impl SecuritySession {
    pub fn configuration_exists(path: impl Into<std::path::PathBuf>) -> bool {
        EncryptedStore::new(path, DpapiKeyProtector).exists()
    }

    /// First-run setup. Refuses to overwrite any existing file, including a
    /// corrupt one. The caller must securely display and let the user save
    /// the returned one-time recovery codes.
    pub fn setup(
        path: impl Into<std::path::PathBuf>,
        pin: &[u8],
        now_unix: u64,
    ) -> Result<(Self, SetupResult), SecuritySessionError> {
        let store = EncryptedStore::new(path, DpapiKeyProtector);
        if store.exists() {
            return Err(SecuritySessionError::AlreadyConfigured);
        }
        let verifier = hash_pin(pin)?;
        let recovery = generate_recovery_codes(RECOVERY_CODE_COUNT)?;
        let mut config = ConfigDocument::new(
            verifier,
            recovery.verifier_set.verifiers_for_storage().to_vec(),
            now_unix,
        );
        config.lockout = LockoutState::default();
        store.create(&config)?;
        Ok((
            Self { store, config },
            SetupResult {
                recovery_codes: recovery.codes,
            },
        ))
    }

    /// Authenticate against an existing encrypted configuration. Lockout
    /// state is saved before returning both success and failure outcomes.
    pub fn unlock(
        path: impl Into<std::path::PathBuf>,
        pin: &[u8],
        now_unix: u64,
    ) -> Result<UnlockResult, SecuritySessionError> {
        let store = EncryptedStore::new(path, DpapiKeyProtector);
        if !store.exists() {
            return Err(SecuritySessionError::NotConfigured);
        }
        let mut config = store.load()?;
<<<<<<< HEAD
        let outcome = authenticate_pin(
            pin,
            &config.pin_verifier,
            &mut config.lockout,
            now_unix,
        )?;
        config.revision = config
            .revision
            .checked_add(1)
            .ok_or(StoreError::InvalidConfiguration)?;
=======
        let outcome = authenticate_pin(pin, &config.pin_verifier, &mut config.lockout, now_unix)?;
        config.revision = config.revision.saturating_add(1);
>>>>>>> 3245969 (idk)
        config.updated_at_unix = config.updated_at_unix.max(now_unix);
        store.save(&config)?;
        match outcome {
            PinAuthOutcome::Authenticated => {
                Ok(UnlockResult::Authenticated(Self { store, config }))
            }
            PinAuthOutcome::Rejected { attempts_remaining } => {
                Ok(UnlockResult::Rejected { attempts_remaining })
            }
            PinAuthOutcome::LockedOut { until_unix } => Ok(UnlockResult::LockedOut { until_unix }),
        }
    }

    /// Unlock with a one-time recovery code and replace the PIN in the same
    /// encrypted-store transaction. The consumed verifier is removed before
    /// the new authenticated session is returned.
    pub fn recover_with_code(
        path: impl Into<std::path::PathBuf>,
        recovery_code: &[u8],
        new_pin: &[u8],
        now_unix: u64,
    ) -> Result<Self, SecuritySessionError> {
        let store = EncryptedStore::new(path, DpapiKeyProtector);
        if !store.exists() {
            return Err(SecuritySessionError::NotConfigured);
        }

        let mut config = store.load()?;
        let mut recovery = RecoveryCodeSet::from_stored_verifiers(
            std::mem::take(&mut config.recovery_verifiers),
        )?;
        let submitted = std::str::from_utf8(recovery_code)
            .map_err(|_| SecuritySessionError::InvalidRecoveryCode)?;
        if !recovery.consume(submitted) {
            return Err(SecuritySessionError::InvalidRecoveryCode);
        }

        config.pin_verifier = hash_pin(new_pin)?;
        config.recovery_verifiers = recovery.verifiers_for_storage().to_vec();
        config.lockout = LockoutState::default();
        config.revision = config.revision.checked_add(1)
            .ok_or(StoreError::InvalidConfiguration)?;
        config.updated_at_unix = config.updated_at_unix.max(now_unix);
        store.save(&config)?;

        Ok(Self { store, config })
    }

    /// Change the PIN from an authenticated session. The current PIN is
    /// verified again at the operation boundary before the verifier is
    /// replaced and persisted.
    pub fn change_pin(
        &mut self,
        current_pin: &[u8],
        new_pin: &[u8],
        now_unix: u64,
    ) -> Result<(), SecuritySessionError> {
        match verify_pin(current_pin, &self.config.pin_verifier) {
            Ok(()) => {}
            Err(PinError::Mismatch) => return Err(SecuritySessionError::InvalidCurrentPin),
            Err(error) => return Err(SecuritySessionError::Pin(error)),
        }

        let mut next = self.config.clone();
        next.pin_verifier = hash_pin(new_pin)?;
        next.revision = next.revision.checked_add(1)
            .ok_or(StoreError::InvalidConfiguration)?;
        next.updated_at_unix = next.updated_at_unix.max(now_unix);
        self.store.save(&next)?;
        self.config = next;
        Ok(())
    }

    pub fn config(&self) -> &ConfigDocument {
        &self.config
    }

    /// Persist a complete rule snapshot while preserving all unrelated
    /// settings, credentials, recovery verifiers and lockout state.
    pub fn save_rules(
        &mut self,
        rules: Vec<peacelocker_core::Rule>,
        now_unix: u64,
    ) -> Result<(), SecuritySessionError> {
        let mut next = self.config.clone();
        next.rules = rules;
        next.revision = next
            .revision
            .checked_add(1)
            .ok_or(StoreError::InvalidConfiguration)?;
        next.updated_at_unix = next.updated_at_unix.max(now_unix);
        self.store.save(&next)?;
        self.config = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use peacelocker_core::{Rule, RuleAction, RuleTargetKind};

    #[test]
    fn recovery_code_is_consumed_and_replaces_pin() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("config.enc");
        let (_session, setup) =
            SecuritySession::setup(&path, b"old passphrase", 1_800_000_000)
                .expect("first-run setup succeeds");
        let code = setup.recovery_codes[0].clone();

        let recovered = SecuritySession::recover_with_code(
            &path, code.as_bytes(), b"new passphrase", 1_800_000_001,
        ).expect("recovery succeeds");
        assert_eq!(recovered.config().recovery_verifiers.len(), RECOVERY_CODE_COUNT - 1);
        drop(recovered);

        assert!(matches!(
            SecuritySession::recover_with_code(
                &path, code.as_bytes(), b"another passphrase", 1_800_000_002,
            ),
            Err(SecuritySessionError::InvalidRecoveryCode)
        ));
        assert!(matches!(
            SecuritySession::unlock(&path, b"old passphrase", 1_800_000_003),
            Ok(UnlockResult::Rejected { .. })
        ));
        assert!(matches!(
            SecuritySession::unlock(&path, b"new passphrase", 1_800_000_004),
            Ok(UnlockResult::Authenticated(_))
        ));
    }

    #[test]
    fn pin_change_requires_current_pin_and_persists_new_verifier() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("config.enc");
        let (mut session, _setup) =
            SecuritySession::setup(&path, b"old passphrase", 1_800_000_000)
                .expect("first-run setup succeeds");

        assert!(matches!(
            session.change_pin(b"wrong", b"new passphrase", 1_800_000_001),
            Err(SecuritySessionError::InvalidCurrentPin)
        ));
        session.change_pin(b"old passphrase", b"new passphrase", 1_800_000_002)
            .expect("correct current PIN changes credential");
        drop(session);

        assert!(matches!(
            SecuritySession::unlock(&path, b"old passphrase", 1_800_000_003),
            Ok(UnlockResult::Rejected { .. })
        ));
        assert!(matches!(
            SecuritySession::unlock(&path, b"new passphrase", 1_800_000_004),
            Ok(UnlockResult::Authenticated(_))
        ));
    }

    #[test]
    fn setup_unlock_and_rule_persistence_round_trip() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("config.enc");
        let (session, setup) = SecuritySession::setup(&path, b"test passphrase", 1_800_000_000)
            .expect("first-run setup succeeds");
        drop(session);
        assert_eq!(setup.recovery_codes.len(), RECOVERY_CODE_COUNT);

        assert!(matches!(
            SecuritySession::setup(&path, b"another passphrase", 1_800_000_001),
            Err(SecuritySessionError::AlreadyConfigured)
        ));

        assert!(matches!(
            SecuritySession::unlock(&path, b"incorrect", 1_800_000_001),
            Ok(UnlockResult::Rejected {
                attempts_remaining: 2
            })
        ));

        let unlocked = SecuritySession::unlock(&path, b"test passphrase", 1_800_000_002)
            .expect("unlock operation succeeds");
        let UnlockResult::Authenticated(mut session) = unlocked else {
            panic!("correct PIN must authenticate");
        };
        assert_eq!(session.config().lockout.failed_attempts(), 0);

        let rule = Rule::new(
            1,
            "Distracting site",
            RuleTargetKind::BrowserHost,
            "example.com",
            RuleAction::Notify,
        )
        .expect("valid rule");
        session
            .save_rules(vec![rule.clone()], 1_800_000_003)
            .expect("rule snapshot persists");
        drop(session);

        let unlocked = SecuritySession::unlock(&path, b"test passphrase", 1_800_000_004)
            .expect("second unlock operation succeeds");
        let UnlockResult::Authenticated(session) = unlocked else {
            panic!("correct PIN must authenticate after persisted rule change");
        };
        assert_eq!(session.config().rules, vec![rule]);
    }
}
