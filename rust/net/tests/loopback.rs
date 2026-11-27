//! Integration test: two meshes connect over a real TCP/Noise/Yamux loopback
//! connection. mDNS is disabled to keep the test deterministic.

use communitywatch_net::{Mesh, MeshConfig};
use std::time::Duration;

fn test_config() -> MeshConfig {
    MeshConfig {
        enable_mdns: false,
        ..MeshConfig::default()
    }
}

#[tokio::test]
async fn two_nodes_connect_over_tcp_loopback() {
    let a = Mesh::start(test_config()).expect("start A");
    let b = Mesh::start(test_config()).expect("start B");

    assert_ne!(a.local_peer_id(), b.local_peer_id());

    a.listen_on("/ip4/127.0.0.1/tcp/0".parse().unwrap())
        .await
        .expect("listen");
    let listen_addr = a.wait_listen_addr().await.expect("listen addr");

    b.dial(listen_addr.clone()).await.expect("dial");

    let peer_seen_by_a = a.wait_connected().await.expect("A sees B");
    let peer_seen_by_b = b.wait_connected().await.expect("B sees A");

    assert_eq!(peer_seen_by_a, b.local_peer_id(), "A connected to B");
    assert_eq!(peer_seen_by_b, a.local_peer_id(), "B connected to A");

    a.shutdown().await;
    b.shutdown().await;
}

#[tokio::test]
async fn wait_for_listen_addr_times_out_without_listening() {
    let node = Mesh::start(test_config()).expect("start");
    // Nothing is listening, so the short-timeout variant must report a timeout.
    let result = node
        .wait_listen_addr_within(Duration::from_millis(250))
        .await;
    assert!(matches!(
        result,
        Err(communitywatch_net::MeshError::Timeout)
    ));
    node.shutdown().await;
}
