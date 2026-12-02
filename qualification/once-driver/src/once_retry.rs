//! Exercise the public Once retry policy on installed Wasm.
use ic_testkit::pocket_ic::{CanisterId, nonblocking::PocketIc};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
struct State {
    phase: u8,
    runs: u8,
    failed: u32,
    at: u64,
    finished: u64,
}

async fn state(pic: &PocketIc, id: CanisterId, sender: CanisterId) -> State {
    let bytes = pic
        .query_call(id, sender, "once_retry_state", vec![])
        .await
        .unwrap();
    State {
        phase: bytes[0],
        runs: bytes[1],
        failed: u32::from_le_bytes(bytes[2..6].try_into().unwrap()),
        at: u64::from_le_bytes(bytes[6..14].try_into().unwrap()),
        finished: u64::from_le_bytes(bytes[14..22].try_into().unwrap()),
    }
}

async fn advance(pic: &PocketIc, seconds: u64) {
    pic.advance_time(Duration::from_secs(seconds)).await;
    for _ in 0..12 {
        pic.tick().await;
    }
}

pub(super) async fn check(pic: &PocketIc, wasm: &[u8], sender: CanisterId) {
    const SECOND: u64 = 1_000_000_000;
    for policy in 0..=2 {
        let id = pic.create_canister().await;
        pic.add_cycles(id, 10_000_000_000_000).await;
        pic.install_canister(id, wasm.to_vec(), vec![], None).await;
        pic.update_call(id, sender, "once_retry_setup", vec![policy])
            .await
            .unwrap();
        pic.update_call(id, sender, "once_retry_arm", vec![0])
            .await
            .unwrap();
        advance(pic, 1).await;
        let mut current = state(pic, id, sender).await;
        if policy == 0 {
            for (index, delay) in [10, 20, 40, 80, 80].into_iter().enumerate() {
                assert_eq!(current.phase, 1);
                assert_eq!(current.failed, u32::try_from(index + 1).unwrap());
                assert_eq!(current.at - current.finished, delay * SECOND);
                if index == 1 {
                    pic.upgrade_canister(id, wasm.to_vec(), vec![], None)
                        .await
                        .unwrap();
                    assert_eq!(state(pic, id, sender).await, current);
                }
                advance(pic, delay - 2).await;
                assert_eq!(state(pic, id, sender).await, current);
                advance(pic, 4).await;
                current = state(pic, id, sender).await;
            }
            assert_eq!((current.phase, current.runs), (2, 6));
            advance(pic, 120).await;
            assert_eq!(state(pic, id, sender).await, current);
            for outcome in 1..=3 {
                pic.update_call(id, sender, "once_retry_arm", vec![outcome])
                    .await
                    .unwrap();
                advance(pic, 1).await;
                assert_eq!(state(pic, id, sender).await.phase, 0);
            }
            pic.update_call(id, sender, "once_retry_arm", vec![0])
                .await
                .unwrap();
            advance(pic, 1).await;
            let restarted = state(pic, id, sender).await;
            assert_eq!(restarted.failed, 1);
            assert_eq!(restarted.at - restarted.finished, 10 * SECOND);
            pic.update_call(id, sender, "once_retry_arm", vec![4])
                .await
                .unwrap();
            advance(pic, 1).await;
            let trapped = state(pic, id, sender).await;
            assert_eq!(trapped.phase, 3);
            advance(pic, 120).await;
            assert_eq!(state(pic, id, sender).await, trapped);
        } else {
            for failed in 1..=2 {
                assert_eq!((current.phase, current.failed), (1, failed));
                let delay = current.at - current.finished;
                if policy == 1 {
                    assert_eq!(delay, 10 * SECOND);
                } else {
                    assert!((8 * SECOND..=10 * SECOND).contains(&delay));
                }
                advance(pic, 11).await;
                current = state(pic, id, sender).await;
            }
        }
    }
    println!(
        "Once retry: fixed delay, bounded jitter, doubling, upgrade, exhaustion, owner reset and trap barrier pass"
    );
}
