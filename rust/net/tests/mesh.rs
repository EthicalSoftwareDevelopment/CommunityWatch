//! Phase 1 integration tests: GossipSub delivery and the Kademlia bulletin
//! board (`put` / `get`). mDNS is disabled so the topology is deterministic.

use communitywatch_net::{DhtMode, Mesh, MeshConfig, Multiaddr, PeerId};

fn config(dht_mode: DhtMode) -> MeshConfig {
    MeshConfig {
        enable_mdns: false,
        dht_mode,
        ..MeshConfig::default()
    }
}

/// Append `/p2p/<peer>` to a bare listen address (if not already present) so the
/// dial is immediately associated with the peer.
fn peer_addr(base: &Multiaddr, peer: PeerId) -> Multiaddr {
    let s = base.to_string();
    let full = if s.contains("/p2p/") {
        s
    } else {
        format!("{s}/p2p/{peer}")
    };
    full.parse().expect("valid multiaddr")
}

/// Connect two local nodes. When `register_dht` is true, also seed each peer's
/// Kademlia routing table with the other's address.
///
/// NOTE: seeding is required over loopback because `identify` filters loopback
/// listen addresses; on real networks `identify` populates kad from reachable
/// addresses automatically. See the crate docs for the known GossipSub
/// interaction.
async fn connect_pair(dht_mode: DhtMode, register_dht: bool) -> (Mesh, Mesh) {
    let a = Mesh::start(config(dht_mode)).expect("start A");
    let b = Mesh::start(config(dht_mode)).expect("start B");

    a.listen_on("/ip4/127.0.0.1/tcp/0".parse().unwrap())
        .await
        .expect("A listen");
    b.listen_on("/ip4/127.0.0.1/tcp/0".parse().unwrap())
        .await
        .expect("B listen");
    let a_addr = a.wait_listen_addr().await.expect("A listen addr");
    let b_addr = b.wait_listen_addr().await.expect("B listen addr");

    a.dial(peer_addr(&b_addr, b.local_peer_id()))
        .await
        .expect("dial");
    a.wait_connected().await.expect("A sees B");
    b.wait_connected().await.expect("B sees A");

    if register_dht {
        a.add_dht_address(b.local_peer_id(), b_addr)
            .await
            .expect("A knows B");
        b.add_dht_address(a.local_peer_id(), a_addr)
            .await
            .expect("B knows A");
    }

    (a, b)
}

#[tokio::test]
async fn gossip_message_is_delivered_to_a_subscriber() {
    let (a, b) = connect_pair(DhtMode::Client, false).await;
    let topic = "/suburb-watch/gossip/test-suburb";

    a.subscribe_topic(topic).await.expect("A subscribe");
    b.subscribe_topic(topic).await.expect("B subscribe");

    // Wait until A has actually learned that B subscribed before publishing.
    let subscriber = a.wait_subscribed(topic).await.expect("A sees B subscribe");
    assert_eq!(subscriber, b.local_peer_id());

    a.publish(topic, b"suspicious-vehicle".to_vec())
        .await
        .expect("publish");

    let (from, data) = b.wait_gossip(topic).await.expect("B receives");
    assert_eq!(data, b"suspicious-vehicle");
    assert_eq!(from, a.local_peer_id(), "message originates from A");

    a.shutdown().await;
    b.shutdown().await;
}

#[tokio::test]
async fn bulletin_record_round_trips_through_the_dht() {
    let (a, b) = connect_pair(DhtMode::Server, true).await;

    let key = communitywatch_core::topic::bulletin_key("incident", "crash-van-wyck");
    let value = b"signed incident payload".to_vec();

    a.dht_put(key.clone(), value.clone()).await.expect("put");

    b.dht_get(key.clone()).await.expect("get");
    let values = b.wait_dht_value(&key).await.expect("value retrieved");
    assert!(
        values.contains(&value),
        "expected the stored value, got {values:?}"
    );

    a.shutdown().await;
    b.shutdown().await;
}
