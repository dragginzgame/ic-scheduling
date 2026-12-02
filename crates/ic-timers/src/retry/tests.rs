use super::*;

#[test]
fn spread_is_bounded_reproducible_and_canister_specific() {
    let mut samples = std::collections::BTreeSet::new();
    let policy = OnceRetryPolicy {
        backoff: RetryBackoff::Fixed {
            delay: Duration::from_nanos(100),
        },
        jitter: RetryJitter::Spread {
            window: Duration::from_nanos(40),
        },
        max_attempts: NonZeroU32::new(3).unwrap(),
    };
    for canister in 0..16_u8 {
        let mut delays = [0; 2];
        for delay in &mut delays {
            let mut plan = RetryPlan::new(policy).unwrap();
            plan.seed(&[canister], ["o", "g", "n"]);
            *delay = plan.next(0).unwrap();
        }
        assert_eq!(delays[0], delays[1]);
        assert!((60..=100).contains(&delays[0]));
        samples.insert(delays[0]);
    }
    assert!(samples.len() > 1);
}

#[test]
fn duration_limits_and_large_attempt_counts_are_checked() {
    let mut policy = OnceRetryPolicy {
        backoff: RetryBackoff::Fixed {
            delay: Duration::ZERO,
        },
        jitter: RetryJitter::Off,
        max_attempts: NonZeroU32::MAX,
    };
    assert!(matches!(
        RetryPlan::new(policy),
        Err(OnceRetryError::InvalidPolicy)
    ));
    policy.backoff = RetryBackoff::Fixed {
        delay: Duration::MAX,
    };
    assert!(matches!(
        RetryPlan::new(policy),
        Err(OnceRetryError::InvalidPolicy)
    ));
    policy.backoff = RetryBackoff::Doubling {
        initial: Duration::from_nanos(10),
        cap: Duration::from_nanos(9),
    };
    assert!(matches!(
        RetryPlan::new(policy),
        Err(OnceRetryError::InvalidPolicy)
    ));
    policy.backoff = RetryBackoff::Doubling {
        initial: Duration::from_nanos(10),
        cap: Duration::from_nanos(80),
    };
    let mut plan = RetryPlan::new(policy).unwrap();
    plan.restore(NonZeroU32::new(u32::MAX - 2).unwrap())
        .unwrap();
    assert_eq!(plan.next(0), Some(80));
    assert_eq!(plan.next(0), None);
}
