//! Retained retry policy with an explicit host-owned upgrade record.

use super::{Cell, Once, OnceDemand, OnceStatus, RefCell, ic0, system};
use ic_timers::{
    Lifetime, OnceRetryOutcome, OnceRetryPolicy, OnceRetryStatus, RetryBackoff, RetryJitter,
};
use std::{num::NonZeroU32, time::Duration};

thread_local! {
    static HANDLE: RefCell<Option<Once>> = const { RefCell::new(None) };
    static POLICY: Cell<u8> = const { Cell::new(0) };
    static OUTCOME: Cell<u8> = const { Cell::new(0) };
    static RUNS: Cell<u8> = const { Cell::new(0) };
    static FINISHED: Cell<u64> = const { Cell::new(0) };
}

fn bind(policy: u8) -> Once {
    ic_timers::initialize().unwrap();
    POLICY.with(|value| value.set(policy));
    let initial = Duration::from_secs(10);
    let backoff = if policy == 0 {
        RetryBackoff::Doubling {
            initial,
            cap: Duration::from_secs(80),
        }
    } else {
        RetryBackoff::Fixed { delay: initial }
    };
    let jitter = if policy == 2 {
        RetryJitter::Spread {
            window: Duration::from_secs(2),
        }
    } else {
        RetryJitter::Off
    };
    ic_timers::bind_once_with_retry(
        ["retry", "once", "work"],
        Lifetime::Retained,
        OnceRetryPolicy {
            backoff,
            jitter,
            max_attempts: NonZeroU32::new(6).unwrap(),
        },
        || async {
            RUNS.with(|runs| runs.set(runs.get() + 1));
            FINISHED.with(|at| at.set(system::time()));
            match OUTCOME.with(Cell::get) {
                0 => OnceRetryOutcome::RetrySafeFailure,
                1 => OnceRetryOutcome::Success,
                2 => OnceRetryOutcome::NoWork,
                3 => OnceRetryOutcome::ExpectedFailure,
                _ => ic0::trap(b"retry fixture trap"),
            }
        },
    )
    .unwrap()
}

fn argument() -> u8 {
    let mut payload = [0];
    assert_eq!(ic0::msg_arg_data_size(), 1);
    ic0::msg_arg_data_copy(&mut payload, 0);
    payload[0]
}

/// Bind a retry policy selected by the fixture request.
/// # Panics
/// Traps for invalid configuration or repeated setup.
#[expect(unsafe_code, reason = "qualification owns this entrypoint")]
#[unsafe(export_name = "canister_update once_retry_setup")]
pub extern "C" fn setup() {
    let policy = argument();
    assert!(policy <= 2);
    HANDLE.with_borrow_mut(|slot| *slot = Some(bind(policy)));
    ic0::msg_reply();
}

/// Select the callback's next result and start a new sequence.
/// # Panics
/// Traps before setup or if the owner command is refused.
#[expect(unsafe_code, reason = "qualification owns this entrypoint")]
#[unsafe(export_name = "canister_update once_retry_arm")]
pub extern "C" fn arm() {
    OUTCOME.with(|outcome| outcome.set(argument()));
    HANDLE.with_borrow(|slot| slot.as_ref().unwrap().set(OnceDemand::At(0)).unwrap());
    ic0::msg_reply();
}

/// Return retry phase, committed starts, then count, deadline and completion time.
/// # Panics
/// Traps before setup.
#[expect(unsafe_code, reason = "qualification owns this entrypoint")]
#[unsafe(export_name = "canister_query once_retry_state")]
pub extern "C" fn state() {
    let (phase, failed, at) = HANDLE.with_borrow(|slot| {
        let timer = slot.as_ref().unwrap();
        match timer.retry_status().unwrap().unwrap() {
            OnceRetryStatus::Pending {
                failed_attempts,
                at,
            } => (1, failed_attempts.get(), at),
            OnceRetryStatus::Exhausted => (2, 0, 0),
            OnceRetryStatus::Idle => match timer.status().unwrap() {
                OnceStatus::Inactive => (0, 0, 0),
                OnceStatus::RecoveryRequired(_) => (3, 0, 0),
                _ => (4, 0, 0),
            },
        }
    });
    ic0::msg_reply_data_append(&[phase, RUNS.with(Cell::get)]);
    ic0::msg_reply_data_append(&failed.to_le_bytes());
    ic0::msg_reply_data_append(&at.to_le_bytes());
    ic0::msg_reply_data_append(&FINISHED.with(Cell::get).to_le_bytes());
    ic0::msg_reply();
}

pub(super) fn pre_upgrade() -> bool {
    HANDLE.with_borrow(|slot| {
        let Some(timer) = slot else {
            return false;
        };
        let Some(OnceRetryStatus::Pending {
            failed_attempts,
            at,
        }) = timer.retry_status().unwrap()
        else {
            ic0::trap(b"host requires a settled pending retry");
        };
        let mut bytes = b"ONCERTRY".to_vec();
        bytes.extend([POLICY.with(Cell::get), RUNS.with(Cell::get)]);
        bytes.extend(failed_attempts.get().to_le_bytes());
        bytes.extend(at.to_le_bytes());
        bytes.extend(FINISHED.with(Cell::get).to_le_bytes());
        if ic0::stable64_size() == 0 {
            assert_eq!(ic0::stable64_grow(1), Some(0));
        }
        ic0::stable64_write(0, &bytes);
        true
    })
}

pub(super) fn post_upgrade() -> bool {
    let mut bytes = [0; 30];
    ic0::stable64_read(0, &mut bytes);
    if &bytes[..8] != b"ONCERTRY" {
        return false;
    }
    let timer = bind(bytes[8]);
    RUNS.with(|runs| runs.set(bytes[9]));
    FINISHED.with(|at| at.set(u64::from_le_bytes(bytes[22..].try_into().unwrap())));
    timer
        .restore_retry(
            NonZeroU32::new(u32::from_le_bytes(bytes[10..14].try_into().unwrap())).unwrap(),
            u64::from_le_bytes(bytes[14..22].try_into().unwrap()),
        )
        .unwrap();
    HANDLE.with_borrow_mut(|slot| *slot = Some(timer));
    true
}
