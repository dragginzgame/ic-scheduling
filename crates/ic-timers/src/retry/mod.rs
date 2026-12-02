//! Opt-in scheduling policy for normally returned, retry-safe Once failures.

#[cfg(test)]
mod tests;

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    num::NonZeroU32,
    time::Duration,
};

/// Delay measured from the completion of a retry-safe attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetryBackoff {
    /// Wait the same delay after each retry-safe failure.
    Fixed {
        /// Positive delay before retrying.
        delay: Duration,
    },
    /// Double the initial delay after each successive retry-safe failure.
    Doubling {
        /// Positive delay after the first failure.
        initial: Duration,
        /// Maximum delay, at least as large as the initial delay.
        cap: Duration,
    },
}

/// Optional bounded spread for retries, independent of backoff.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RetryJitter {
    /// Use the policy delay exactly.
    #[default]
    Off,
    /// Spread retries across the window ending at the policy delay.
    Spread {
        /// Maximum amount to subtract. A retry always waits at least one nanosecond.
        window: Duration,
    },
}

/// Retry configuration for one retained Once declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OnceRetryPolicy {
    /// Delay rule. The owner arms the first attempt separately.
    pub backoff: RetryBackoff,
    /// Optional spread keyed by canister, timer identity and failed attempt.
    pub jitter: RetryJitter,
    /// Total attempts in a sequence, including its first attempt.
    pub max_attempts: NonZeroU32,
}

/// A normal callback result for a Once timer with a retry policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OnceRetryOutcome {
    /// Work completed successfully. Stop the sequence.
    Success,
    /// There was no work to perform. Stop the sequence.
    NoWork,
    /// Work failed. Stop the sequence and record the failure.
    ExpectedFailure,
    /// The caller has established that repeating the work is safe.
    RetrySafeFailure,
}

/// Retry progress for an opted-in Once declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OnceRetryStatus {
    /// No retry is queued. Use ordinary Once status to distinguish running and recovery.
    Idle,
    /// A retry is queued. Persist these fields with the matching timer definition.
    Pending {
        /// Number of normally returned retry-safe attempts in this sequence.
        failed_attempts: NonZeroU32,
        /// Chosen absolute Unix nanosecond deadline, including any jitter.
        at: u64,
    },
    /// The attempt budget ran out or a retry deadline could not be represented.
    Exhausted,
}

/// Failure to bind a retry policy or restore its progress.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OnceRetryError {
    /// Delay is zero, a duration exceeds u64 nanoseconds, or the cap is too small.
    InvalidPolicy,
    /// The declaration lacks a policy or the saved count leaves no further attempt.
    InvalidProgress,
    /// The timer refused the operation.
    Timer(crate::Error),
}

impl From<crate::Error> for OnceRetryError {
    fn from(error: crate::Error) -> Self {
        Self::Timer(error)
    }
}

impl std::fmt::Display for OnceRetryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for OnceRetryError {}

#[derive(Debug)]
pub(super) struct RetryPlan {
    initial: u64,
    cap: u64,
    window: u64,
    salt: u64,
    limit: u32,
    pub(super) failed: u32,
}

impl RetryPlan {
    pub(super) fn new(policy: OnceRetryPolicy) -> Result<Self, OnceRetryError> {
        fn ns(duration: Duration) -> Result<u64, OnceRetryError> {
            u64::try_from(duration.as_nanos()).map_err(|_| OnceRetryError::InvalidPolicy)
        }

        let (initial, cap) = match policy.backoff {
            RetryBackoff::Fixed { delay } => {
                let delay = ns(delay)?;
                (delay, delay)
            }
            RetryBackoff::Doubling { initial, cap } => (ns(initial)?, ns(cap)?),
        };
        if initial == 0 || cap < initial {
            return Err(OnceRetryError::InvalidPolicy);
        }
        let window = match policy.jitter {
            RetryJitter::Off => 0,
            RetryJitter::Spread { window } => ns(window)?,
        };

        Ok(Self {
            initial,
            cap,
            window,
            salt: 0,
            limit: policy.max_attempts.get(),
            failed: 0,
        })
    }

    pub(super) fn seed(&mut self, canister: &[u8], identity: [&str; 3]) {
        if self.window != 0 {
            let mut hasher = DefaultHasher::new();
            canister.hash(&mut hasher);
            identity.hash(&mut hasher);
            self.salt = hasher.finish();
        }
    }

    pub(super) fn pending(&self) -> Option<NonZeroU32> {
        NonZeroU32::new(self.failed).filter(|count| count.get() < self.limit)
    }

    pub(super) fn exhausted(&self) -> bool {
        self.failed == self.limit
    }

    pub(super) fn restore(&mut self, count: NonZeroU32) -> Result<(), OnceRetryError> {
        if count.get() >= self.limit {
            return Err(OnceRetryError::InvalidProgress);
        }
        self.failed = count.get();

        Ok(())
    }

    pub(super) fn next(&mut self, now: u64) -> Option<u64> {
        self.failed = self.failed.saturating_add(1).min(self.limit);
        if self.exhausted() {
            return None;
        }
        let base = 1_u64
            .checked_shl(self.failed - 1)
            .and_then(|factor| self.initial.checked_mul(factor))
            .unwrap_or(self.cap)
            .min(self.cap);
        let window = self.window.min(base - 1);
        let delay = if window == 0 {
            base
        } else {
            let mut hasher = DefaultHasher::new();
            (self.salt, self.failed).hash(&mut hasher);
            base - hasher.finish() % (window + 1)
        };
        let at = now.checked_add(delay);
        if at.is_none() {
            self.failed = self.limit;
        }

        at
    }
}
