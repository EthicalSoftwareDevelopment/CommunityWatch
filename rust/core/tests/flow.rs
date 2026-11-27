//! End-to-end tests exercising the full message lifecycle across two or more
//! simulated peers — no network required.

use communitywatch_core::alert::{self, AlertRequest, AlertType, NonceGenerator};
use communitywatch_core::anti_replay::NonceTracker;
use communitywatch_core::identity::Identity;
use communitywatch_core::lamport::LamportClock;
use communitywatch_core::record::{RecordKind, RecordStore, SignedRecord};
use communitywatch_core::topic;

const SECRET: &[u8] = b"melville-shared-secret-2026";

/// Simulates the receive path on a peer: verify the alert, then enforce
/// anti-replay, mirroring what the Rust callback does before the UI sees it.
fn receive(alert: &communitywatch_proto::Alert, nonces: &mut NonceTracker) -> bool {
    if alert::verify_alert(alert).is_err() {
        return false;
    }
    nonces.accept(&alert.author, alert.nonce).is_ok()
}

#[test]
fn panic_alert_reaches_a_suburb_peer() {
    let patroller = Identity::generate();
    let neighbor = Identity::generate();

    // Both derive the same topic from the shared secret.
    assert_eq!(
        topic::gossip_topic("melville-jhb", SECRET),
        topic::gossip_topic("melville-jhb", SECRET)
    );

    let mut nonces = NonceGenerator::from_now();
    let a = alert::create_alert(
        &patroller,
        AlertRequest {
            alert_type: AlertType::Panic,
            latitude: -26.2041,
            longitude: 28.0473,
            timestamp_ms: communitywatch_core::now_ms(),
            text: Some("suspicious vehicle".into()),
            voice_clip_cid: None,
        },
        nonces.next_nonce(),
    );

    // Simulate the wire hop through protobuf bytes.
    let wire = alert::encode(&a);
    let received = alert::decode(&wire).unwrap();

    let mut receiver_nonces = NonceTracker::new();
    assert!(receive(&received, &mut receiver_nonces));
    assert_ne!(neighbor.peer_id(), patroller.peer_id());
}

#[test]
fn attacker_relaying_a_captured_alert_is_rejected() {
    let patroller = Identity::generate();
    let mut nonces = NonceGenerator::from_now();
    let a = alert::create_alert(
        &patroller,
        AlertRequest {
            alert_type: AlertType::Panic,
            latitude: -26.2041,
            longitude: 28.0473,
            timestamp_ms: communitywatch_core::now_ms(),
            text: None,
            voice_clip_cid: None,
        },
        nonces.next_nonce(),
    );

    let mut receiver_nonces = NonceTracker::new();
    // First delivery is fine.
    assert!(receive(&a, &mut receiver_nonces));
    // A replay of the exact same bytes is dropped.
    assert!(!receive(&a, &mut receiver_nonces));
}

#[test]
fn forged_alert_is_rejected() {
    let attacker = Identity::generate();
    let mut a = alert::create_alert(
        &attacker,
        AlertRequest {
            alert_type: AlertType::Panic,
            latitude: -26.2041,
            longitude: 28.0473,
            timestamp_ms: communitywatch_core::now_ms(),
            text: None,
            voice_clip_cid: None,
        },
        1,
    );
    a.latitude = -25.0; // move the pin after signing
    let mut nonces = NonceTracker::new();
    assert!(!receive(&a, &mut nonces));
}

#[test]
fn bulletin_record_survives_senders_disappearing() {
    let coordinator = Identity::generate();
    let mut clock = LamportClock::new();
    let now = communitywatch_core::now_ms();

    let key = topic::bulletin_key("incident", "crash-van-wyck-2026-11-27");
    let record = SignedRecord::new(
        RecordKind::ActiveIncident,
        key.clone(),
        b"armed robbery, 4 suspects, white Hilux".to_vec(),
        4 * 60 * 60, // 4h TTL
        clock.tick(),
        now,
        &coordinator,
    )
    .unwrap();

    // Late-joining peer fetches from the DHT (simulated by a shared store).
    let mut store = RecordStore::with_capacity(1000);
    store.put(record.clone()).unwrap();

    let fetched = store.get(&key, now + 60_000);
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0], record);
}

#[test]
fn competing_records_resolve_by_lamport_time() {
    let coordinator = Identity::generate();
    let now = communitywatch_core::now_ms();
    let key = topic::bulletin_key("incident", "abc");

    let early = SignedRecord::new(
        RecordKind::ActiveIncident,
        key.clone(),
        b"reported".to_vec(),
        3600,
        1,
        now,
        &coordinator,
    )
    .unwrap();
    let resolved = SignedRecord::new(
        RecordKind::ActiveIncident,
        key.clone(),
        b"resolved".to_vec(),
        3600,
        2,
        now + 1_000,
        &coordinator,
    )
    .unwrap();

    let mut store = RecordStore::with_capacity(100);
    store.put(early).unwrap();
    store.put(resolved).unwrap();

    let all = store.get(&key, now + 2_000);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].record.payload, b"resolved");
}

#[test]
fn expired_records_are_purged_from_the_board() {
    let coordinator = Identity::generate();
    let now = communitywatch_core::now_ms();
    let key = topic::bulletin_key("incident", "soon-expired");

    let short = SignedRecord::new(
        RecordKind::ActiveIncident,
        key.clone(),
        b"transient".to_vec(),
        60, // 1 minute
        clock_tick(),
        now,
        &coordinator,
    )
    .unwrap();

    let mut store = RecordStore::with_capacity(100);
    store.put(short).unwrap();

    assert_eq!(store.get(&key, now + 1_000).len(), 1);
    // 2 minutes later the record is gone.
    assert_eq!(store.get(&key, now + 120_000).len(), 0);
}

fn clock_tick() -> u64 {
    let mut c = LamportClock::new();
    c.tick()
}
