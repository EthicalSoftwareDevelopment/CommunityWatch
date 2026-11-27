# CommunityWatch — Architecture Roadmap

> **Version:** 1.0 | **Last Updated:** 2026-11-27

---

## 1. High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     ANDROID APPLICATION LAYER                    │
│  ┌──────────┐  ┌──────────┐  ┌───────────┐  ┌───────────────┐  │
│  │ Onboard  │  │  Map     │  │ Incident  │  │  Patrol Mode  │  │
│  │ Wizard   │  │ Screen   │  │ Feed      │  │  Screen       │  │
│  │ (Compose)│  │ (Compose)│  │ (Compose) │  │  (Compose)    │  │
│  └────┬─────┘  └────┬─────┘  └─────┬─────┘  └───────┬───────┘  │
│       └──────────────┴──────────────┴─────────────────┘          │
│                          │                                       │
│  ┌───────────────────────▼───────────────────────────────────┐  │
│  │              APPLICATION VIEWMODELS (Kotlin)               │  │
│  │  PanicVM  │  FeedVM  │  MapVM  │  PatrolVM  │  SettingsVM │  │
│  └───────────────────────┬───────────────────────────────────┘  │
│                          │                                       │
│  ┌───────────────────────▼───────────────────────────────────┐  │
│  │              DOMAIN LAYER (Pure Kotlin, no Android)        │  │
│  │  UseCases: SendAlert, FetchFeed, UpdateLocation,           │  │
│  │  JoinSuburb, VerifySignature, ResolveIncident              │  │
│  └───────────────────────┬───────────────────────────────────┘  │
│                          │                                       │
│  ┌───────────────────────▼───────────────────────────────────┐  │
│  │                 DATA LAYER (Kotlin)                        │  │
│  │  ┌──────────────────┐  ┌──────────────┐  ┌─────────────┐  │
│  │  │ P2PBridge        │  │ LocalDatabase │  │ Preferences │  │
│  │  │ (UniFFI wrapper) │  │ (Room/SQLite) │  │ (DataStore) │  │
│  │  └────────┬─────────┘  └──────────────┘  └─────────────┘  │
│  └───────────┼────────────────────────────────────────────────┘  │
└──────────────┼──────────────────────────────────────────────────┘
               │ UniFFI (auto-generated Kotlin bindings)
┌──────────────▼──────────────────────────────────────────────────┐
│                   P2P CORE — RUST (rust-libp2p)                  │
│                                                                  │
│  ┌──────────┐  ┌───────────┐  ┌──────────┐  ┌───────────────┐  │
│  │ Kademlia │  │ GossipSub │  │ Circuit  │  │ Identity /    │  │
│  │ DHT      │  │ PubSub    │  │ Relay v2 │  │ Key Management│  │
│  │ (Custom) │  │           │  │ + mDNS   │  │ (Ed25519)     │  │
│  └────┬─────┘  └─────┬─────┘  └────┬─────┘  └───────┬───────┘  │
│       │              │             │                  │          │
│  ┌────▼──────────────▼─────────────▼──────────────────▼───────┐  │
│  │                    P2P Runtime (tokio async)                │  │
│  │  • Swarm event loop    • Transport (TCP + QUIC + WebRTC)   │  │
│  │  • Connection Manager  • Peer Store                        │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │            UniFFI Interface Definition (UDL)                │  │
│  │  • start_node(config) -> NodeHandle                        │  │
│  │  • send_alert(topic, payload) -> Result                    │  │
│  │  • subscribe_topic(topic) -> Stream<Message>               │  │
│  │  • dht_put(key, value, ttl) -> Result                      │  │
│  │  • dht_get(key) -> Result<Vec<Record>>                     │  │
│  │  • get_peers(topic) -> Vec<PeerInfo>                       │  │


---

## 2. Component Breakdown

### 2.1 Android Application Modules

| Module | Path | Responsibility |
|--------|------|----------------|
| `:app` | `app/` | Application class, DI (Hilt), Foreground Service, notifications. |
| `:ui:onboarding` | `ui/onboarding/` | Battery-whitelist wizard, suburb join, permissions. |
| `:ui:map` | `ui/map/` | MapLibre GL composable, peer pins, incident markers, tile cache. |
| `:ui:feed` | `ui/feed/` | Incident list, pull-to-refresh, swipe actions. |
| `:ui:patrol` | `ui/patrol/` | Start/stop shift, route recording, shift summary. |
| `:ui:panic` | `ui/panic/` | Panic button, countdown, voice-clip capture. |
| `:domain` | `domain/` | Pure Kotlin use-cases. Zero Android deps. Unit-testable. |
| `:data:p2p` | `data/p2p/` | UniFFI bindings wrapper, coroutine adapters, serialization. |
| `:data:local` | `data/local/` | Room entities, DAOs, migrations, offline message queue. |
| `:core:common` | `core/common/` | Shared types, Result wrappers, extensions. |

### 2.2 P2P Core (Rust Crates)

| Crate | Path | Responsibility |
|-------|------|----------------|
| `communitywatch-proto` | `rust/proto/` | Protobuf wire messages (prost derive) + reference `.proto`. |
| `communitywatch-core` | `rust/core/` | Identity, topic/key derivation, signed alerts, bulletin board, node config. |
| `communitywatch-net` | `rust/net/` | libp2p mesh: TCP/Noise/Yamux, mDNS, identify, ping. GossipSub + Kademlia land here in Phase 1. |
| `communitywatch-ffi` | `rust/ffi/` | UniFFI bindings; `SuburbNode` lifecycle + crypto primitives for Kotlin/Swift. |
| `communitywatch-anchor` | `rust/anchor/` | Headless relay binary for Raspberry Pi / Android TV box. |

> The custom Kademlia DHT (protocol `/suburb-watch/kad/1.0.0`) and GossipSub
> behaviours are added to `communitywatch-net` in Phase 1, reusing the signed
> message types and bulletin-board logic already in `communitywatch-core`.

### 2.3 Anchor Node (Headless)

Separate binary `communitywatch-anchor` compiled for `aarch64-unknown-linux-gnu` (RPi) and `aarch64-linux-android` (TV box). Runs libp2p Server Mode DHT, Circuit Relay v2, and an optional HTTP health-check (`:9090/health`).

│  │  • stop_node(handle)                                       │  │
│  └────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────┘


---

## 3. Data Flow Diagrams

### 3.1 Panic Alert Flow

```
[User taps Panic] → PanicVM
  → SendAlertUseCase
    → P2PBridge.send_alert(topic, payload)
      → Rust: sign(payload, ed25519_key)
        → Rust: gossip_sub.publish(topic, signed_payload)
          → GossipSub mesh delivers to all subscribers
            → On each peer: validate signature
              → Rust callback → P2PBridge → FeedVM
                → [Notification + Vibration + Alarm]
                → [Insert into local DB]
```

### 3.2 Peer Discovery & NAT Traversal

```
[Node Start]
  → mDNS: find peers on same LAN (fast, zero-data)
  → Kademlia Bootstrap: connect to known bootstrap/relay nodes
  → AutoNAT: determine reachability (public / private / NAT'd)
  → If NAT'd:
      → DCUtR: attempt direct hole-punch via relay
      → On success: direct connection
      → On failure: stay on Circuit Relay v2
  → DHT: announce self as provider for suburb topic key
  → DHT: find other providers → connect via GossipSub
```

### 3.3 Offline Message Queue

```
[Send message while offline]
  → P2PBridge.send_*() fails (no connectivity)
  → OutboxRepository.enqueue(message, topic)
    → Room: INSERT INTO outbox (payload, topic, created_at, retry_count)
[Connectivity restored]
  → ConnectivityManager callback


---

## 4. Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **Rust over Go** | No GC pauses = predictable latency. UniFFI generates safe Kotlin bindings. Smaller binary. |
| **UniFFI over JNI** | Auto-generates bindings; handles async callbacks. Less error-prone than hand-written JNI. |
| **Single Foreground Service** | Android kills background services. Foreground + START_STICKY + WorkManager watchdog = best survival. |
| **Client-mode DHT on phones** | Phones don't route DHT for others — saves battery, CPU, and data. |
| **Protobuf over JSON** | ~10x smaller on wire, schema-evolvable, libp2p-native. Critical for ZA prepaid data caps. |
| **MapLibre over Google Maps** | No API key, no usage fees, fully offline vector tiles. |
| **Hashed topic secrets** | Without the shared secret, attacker cannot subscribe to or decrypt topic messages. |

---

## 5. Security Architecture

```
KEY HIERARCHY
  Ed25519 Keypair (generated on first launch)
  ├── Private Key → Android Keystore (hardware-backed where TEE available)
  └── Public Key → PeerID (libp2p identity)

  Suburb Secret (shared out-of-band)
  └── Hashed → Suburb Topic ID

  Coordinator Key (optional, per suburb)
  └── Signs bulletin-board records

MESSAGE VERIFICATION (receiving peer):
  1. Verify Ed25519 signature against sender PeerID
  2. Check anti-replay nonce > last seen nonce
  3. If bulletin record: verify coordinator signature
  4. If TTL expired: discard
  5. Accept → deliver to UI
```

---

## 6. CI/CD Pipeline

```
GitHub PR → GitHub Actions:
  1. Rust: cargo build + test
  2. UniFFI: bindgen → generate Kotlin bindings
  3. Gradle: build + test (unit + instrumentation)
  Artifacts: APK (debug), AAB (release), anchor binary (linux/aarch64)
```

---

## 7. Risk Register

| Risk | L | I | Mitigation |
|------|---|---|------------|
| UniFFI async callback complexity | M | H | Start with sync FFI + coroutine wrappers; add async callbacks later. |
| Android OS kills Foreground Service | H | H | Battery wizard + WorkManager watchdog + persistent notification. |
| CGNAT hole-punch failure (ZA carriers) | H | M | Anchor nodes + Circuit Relay v2 fallback always available. |
| DHT poisoning / Sybil attacks | M | M | Shared topic secret; coordinator-signed bulletin records only. |
| Rust cross-compilation for Android | M | M | `cargo-ndk` + Docker CI; well-documented path. |
| Low suburb adoption | H | M | Single-node bootstrap works. Anchor + 2 phones = functional network. |

---

## 8. Evolution Path (v2+)

1. **Voice clip streaming** — real-time audio via libp2p streams (not just clips).
2. **Coordinator web dashboard** — Tauri or Electron app for suburb coordinators.
3. **Security company integration** — opt-in relay of panic alerts to private security APIs.
4. **iOS support** — SwiftUI app + same Rust core via UniFFI for iOS.
5. **BLE mesh extension** — libp2p BLE transport for device-to-device relay when cellular is down.

  → OutboxRepository.drain()
    → for each queued message:
        → P2PBridge.send_*()
        → on success: DELETE FROM outbox
        → on failure: increment retry_count, exponential backoff
```

```
