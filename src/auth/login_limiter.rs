//! Limits password guessing: 5 attempts per email in 15 minutes, a successful
//! login clears them. Kept in memory, so per server and lost on restart.

use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

const MAX_ATTEMPTS: usize = 5;
const WINDOW: Duration = Duration::from_secs(15 * 60);
/// Above this many emails, the expired ones are dropped.
const CLEANUP_SIZE: usize = 10_000;

#[derive(Clone, Default)]
pub struct LoginLimiter {
    /// Emails are hashed: fixed size keys, whatever is sent.
    hasher: RandomState,
    attempts: Arc<Mutex<HashMap<u64, Vec<Instant>>>>,
}

impl LoginLimiter {
    /// Counts an attempt before the password is checked, so that simultaneous
    /// requests cannot all pass. `Err` gives the time left to wait.
    pub fn attempt(&self, email: &str) -> Result<(), Duration> {
        self.attempt_at(email, Instant::now())
    }

    /// Forgets the attempts after a successful login.
    pub fn clear(&self, email: &str) {
        let key = self.key(email);
        self.lock().remove(&key);
    }

    fn attempt_at(&self, email: &str, now: Instant) -> Result<(), Duration> {
        let key = self.key(email);
        let recent = |time: &Instant| now.duration_since(*time) < WINDOW;

        let mut attempts = self.lock();
        if attempts.len() >= CLEANUP_SIZE {
            attempts.retain(|_, times| times.last().is_some_and(recent));
        }
        let times = attempts.entry(key).or_default();
        times.retain(recent);
        // Refused attempts are not counted: the wait does not grow.
        match times.first() {
            Some(&oldest) if times.len() >= MAX_ATTEMPTS => {
                Err(WINDOW - now.duration_since(oldest))
            }
            _ => {
                times.push(now);
                Ok(())
            }
        }
    }

    /// Case and surrounding spaces do not give extra attempts.
    fn key(&self, email: &str) -> u64 {
        self.hasher.hash_one(email.trim().to_lowercase())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<u64, Vec<Instant>>> {
        // The map stays usable even if a thread panicked while holding it.
        self.attempts.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(limiter: &LoginLimiter, email: &str, now: Instant) {
        for _ in 0..MAX_ATTEMPTS {
            assert!(limiter.attempt_at(email, now).is_ok());
        }
    }

    #[test]
    fn blocks_an_email_until_the_window_has_passed() {
        let limiter = LoginLimiter::default();
        let start = Instant::now();
        fill(&limiter, "a@test.tn", start);

        let later = start + Duration::from_secs(60);
        let wait = limiter.attempt_at(" A@TEST.TN ", later);
        assert_eq!(wait, Err(WINDOW - Duration::from_secs(60)));
        assert!(limiter.attempt_at("b@test.tn", later).is_ok());
        assert!(limiter.attempt_at("a@test.tn", start + WINDOW).is_ok());
    }

    #[test]
    fn a_success_clears_the_attempts() {
        let limiter = LoginLimiter::default();
        let now = Instant::now();
        fill(&limiter, "a@test.tn", now);
        limiter.clear("a@test.tn");
        fill(&limiter, "a@test.tn", now);
    }
}
