# CommunityWatch — Implementation Plan

> **Version:** 1.0 | **Last Updated:** 2026-11-27  
> **Estimated Total Effort:** 16–20 weeks (1 senior Android dev + 1 Rust/P2P dev)

---

## Progress Snapshot

> Updated 2026-11-27. See `README.md` for build/test commands.

| Area | Status |
|------|--------|
| Rust workspace + CI workflow | ✅ Done — builds; `cargo clippy -D warnings` clean; 60 tests passing |
| Protobuf wire schema | ✅ Done — `communitywatch-proto` (prost derive) + reference `.proto` |
| Identity & crypto | ✅ Done — Ed25519 keypair, PeerID, sign/verify |
| Topic & key derivation | ✅ Done — hashed suburb gossip topics + bulletin/provider keys |
| Signed alerts | ✅ Done — canonical encoding, verification, anti-replay nonces |
| Bulletin board | ✅ Done — verified, TTL-bounded, Lamport-ordered + in-memory store |
| `rust-libp2p` swarm (task 0.8) | ✅ Done — TCP/Noise/Yamux + mDNS + identify + ping; loopback test |
| mDNS LAN discovery (task 0.9) | ✅ Done — via `communitywatch-net` |
| UniFFI bindings (task 0.4) | ✅ Done — `communitywatch-ffi`; Kotlin generated via `scripts/gen-bindings.ps1` |
| Node lifecycle over FFI (task 0.10) | ✅ Done — `SuburbNode` start/listen/dial/poll-event |
| Android scaffold | ✅ Done (source) — Compose, Foreground Service, `UniFfiP2PBridge`, Hilt module |
| Foreground-service lifecycle (task 0.12) | ✅ Done (source) — service drives node start/stop |
| Chat/gossip broadcast (task 1.1) | ✅ Done — real GossipSub; flood-publish tuned for small suburbs; delivery test |
| DHT bulletin board (tasks 1.7/1.10) | ✅ Done — `put`/`get` over `/suburb-watch/kad/1.0.0`; round-trip test |
| DHT client/server mode (task 1.8) | ✅ Done — `MeshConfig::dht_mode` (phones=Client, anchors=Server) |
| Known issue | ⚠️ `kad` `add_dht_address` can suppress GossipSub on the same peer — documented in `communitywatch-net` docs |
| Android build & CI job (task 0.5) | ⛔ Blocked — no Android SDK/NDK/Gradle detected on this machine |

---

## Phase 0: Foundation (Weeks 1–2)

**Goal:** Project scaffolding, build pipeline, and "hello world" P2P on device.

### Week 1 — Scaffolding & CI

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 0.1 | Initialize Android project with Gradle KTS, Hilt DI, Compose | Android | `app/` compiling, empty "Hello" screen |
| 0.2 | Initialize Rust workspace (`rust/core`, `rust/dht`, `rust/proto`) | Rust | `cargo build` succeeds |
| 0.3 | Define Protobuf schema: Alert, Incident, PatrolUpdate, BulletinRecord | Both | `rust/proto/src/*.proto` + generated code |
| 0.4 | Set up UniFFI build: UDL file in `rust/core/uniffi/` | Rust | `uniffi-bindgen` runs, generates Kotlin stubs |
| 0.5 | Integrate Rust build into Gradle via `cargo-ndk` plugin | Both | `./gradlew assembleDebug` includes `.so` |
| 0.6 | GitHub Actions CI: Rust test + Gradle build on PR | Both | Green CI badge on README |
| 0.7 | Set up Android Keystore wrapper (key generation + signing/verify) | Android | `SecurityModule` with Ed25519 keypair |

### Week 2 — Basic P2P Node

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 0.8 | Implement `start_node()` in Rust: libp2p swarm with TCP transport + noise | Rust | Node starts, connects to bootstrap peer |
| 0.9 | Add mDNS discovery behaviour | Rust | Peers on same LAN discover each other |
| 0.10 | Wire UniFFI: `start_node(config) -> NodeHandle` callable from Kotlin | Both | Android starts P2P node from a button |
| 0.11 | Android Foreground Service scaffolding (persistent notification, START_STICKY) | Android | Service starts, notification shows |
| 0.12 | Integrate node lifecycle with Foreground Service | Both | P2P runs in background, survives screen lock |

**Milestone:** Two Android phones on same Wi-Fi can discover each other via mDNS and establish a libp2p connection.



---

## Phase 1: Core Messaging (Weeks 3–5)

**Goal:** GossipSub alerts + DHT bulletin board working end-to-end.

### Week 3 — GossipSub & Panic Alert

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 1.1 | Implement GossipSub behaviour in Rust | Rust | Nodes can publish/subscribe to topics |
| 1.2 | Topic discovery: hash(suburb_id + secret) -> topic ID | Rust | Hashed topic IDs |
| 1.3 | UniFFI: `send_alert(topic, payload)` + `subscribe_topic(topic) -> Stream` | Both | Kotlin can send + receive alerts |
| 1.4 | Panic button UI (full-screen red button, long-press to activate) | Android | Button triggers alert publish |
| 1.5 | Alert receiver: notification + vibration + sound on incoming alert | Android | Receiving phone alerts loudly |
| 1.6 | Signature verification on receive (Rust side, before callback) | Rust | Unsigned alerts rejected at P2P layer |

### Week 4 — DHT Bulletin Board

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 1.7 | Implement custom Kademlia DHT (`/suburb-watch/kad/1.0.0`) in Rust | Rust | DHT with PutValue/GetValue |
| 1.8 | Client mode vs Server mode config toggle | Rust | Phones = Client; anchors = Server |
| 1.9 | Bulletin board record types: ActiveIncident, PatrolRoster, Announcement | Both | Protobuf schemas + Rust serialization |
| 1.10 | UniFFI: `dht_put(key, value, ttl)`, `dht_get(key) -> Vec<Record>` | Both | Kotlin can store/fetch bulletin records |
| 1.11 | TTL-based expiry: Rust prunes expired records on get | Rust | Stale incidents auto-purge |
| 1.12 | Lamport timestamp for record ordering | Rust | Records have causal ordering |

### Week 5 — Incident Feed

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 1.13 | Feed ViewModel: merge live GossipSub + DHT bulletin records | Android | Unified feed stream |
| 1.14 | Incident list UI (Compose LazyColumn, incident cards) | Android | Scrollable incident feed |
| 1.15 | Incident card: type icon, sender alias, time ago, distance, map thumbnail | Android | Rich incident cards |
| 1.16 | Swipe-to-respond: "On my way" / "Resolved" actions | Android | Response actions on swipe |
| 1.17 | Local Room database: IncidentEntity, OutboxEntity, DAOs | Android | Persistent incident storage |

**Milestone:** Phone A sends panic alert → Phone B receives it with loud notification → both can see it in feed. Bulletin records survive sender going offline.



---

## Phase 2: Map & Location (Weeks 6–8)

**Goal:** Interactive map with live peer locations and incident pins.

### Week 6 — Map Integration

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 2.1 | Integrate MapLibre GL SDK (Kotlin wrapper composable) | Android | Map renders in app |
| 2.2 | Download + cache vector tiles for suburb bounding box (on Wi-Fi) | Android | Offline map works without internet |
| 2.3 | Show own location (FusedLocationProvider, blue dot) | Android | Blue dot on map |
| 2.4 | Show active incident pins color-coded (red/orange/blue) | Android | Incident markers visible |

### Week 7 — Live Peer Locations

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 2.5 | Location sharing GossipSub message type (opt-in, per patrol session) | Both | LocationUpdate protobuf + publish |
| 2.6 | Throttled location broadcast: 30s patrol, 5min idle | Android | Battery-aware location updates |
| 2.7 | Peer location pins on map (with consent indicator) | Android | Friends visible on map |
| 2.8 | Tap pin → peer info card (alias, distance, last seen) | Android | Peer detail on tap |

### Week 8 — Patrol Mode

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 2.9 | Patrol start/stop UI (toggle button, shift timer) | Android | Patrol screen functional |
| 2.10 | Route recording: GPS breadcrumb stored locally | Android | Route polyline on map |
| 2.11 | Shift summary screen: route, duration, incidents reported | Android | Patrol history viewable |
| 2.12 | Optional: publish shift summary to DHT bulletin board | Both | Coordinator can see patrol coverage |

**Milestone:** Patroller starts shift → location shared with suburb → patrol route shown on map. All peers see active patrol.


---

## Phase 3: Connectivity & Resilience (Weeks 9–11)

**Goal:** Reliable NAT traversal, offline queue, battery optimization.

### Week 9 — NAT Traversal

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 3.1 | Add AutoNAT behaviour to Rust swarm | Rust | Node knows its reachability status |
| 3.2 | Add DCUtR (hole-punching) behaviour | Rust | Attempts direct connection upgrade |
| 3.3 | Add Circuit Relay v2 transport (client side) | Rust | Falls back to relay when direct fails |
| 3.4 | Anchor node binary: Circuit Relay v2 server + DHT Server mode | Rust | `communitywatch-anchor` binary for RPi |

### Week 10 — Anchor Node & Resilience

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 3.5 | Anchor node setup guide + systemd service file | Rust | Deployable on Raspberry Pi |
| 3.6 | Bootstrap peer list configuration (hardcoded relay Multiaddrs) | Both | App ships with relay addresses |
| 3.7 | Connection health monitoring + auto-reconnect logic | Rust | Drops detected, reconnect attempted |
| 3.8 | Offline message queue: Room OutboxEntity + drain on connectivity | Android | Messages queued offline, sent when online |

### Week 11 — Battery & Data Optimization

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 3.9 | Onboarding wizard: battery optimization whitelist prompt | Android | User guided to disable battery optimization |
| 3.10 | DHT Client Mode enforcement on mobile | Rust | Mobile nodes confirm Client mode |
| 3.11 | Radio duty-cycling: suspend discovery when stationary + screen-off >15min | Both | P2P sleeps to save battery |
| 3.12 | Data usage monitoring dashboard (settings screen) | Android | User sees MB used today/this month |
| 3.13 | zstd compression on all GossipSub messages | Rust | Wire payloads compressed |

**Milestone:** Phones behind Vodacom/MTN CGNAT connect reliably via anchor relay. App survives 8-hour patrol shift with <30% battery/hour and <30MB data.




---

## Phase 4: Onboarding & Multi-Suburb (Weeks 12–14)

**Goal:** User-friendly onboarding, multiple suburbs, invite system.

### Week 12 — Onboarding

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 4.1 | Onboarding wizard: permissions (location, notifications, battery) | Android | Multi-step onboarding flow |
| 4.2 | Suburb creation: generate secret, hash to topic ID, share invite code | Both | First user creates a suburb |
| 4.3 | Suburb join: enter invite code, derive topic ID, subscribe | Both | Second user joins suburb |
| 4.4 | Suburb list management (join/leave, set active suburb) | Android | Multi-suburb switching |

### Week 13 — Identity & Profiles

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 4.5 | Pseudonymous profile: alias + avatar, self-signed certificate | Both | Optional identity layer |
| 4.6 | Profile settings screen (edit alias, avatar picker) | Android | User can set display name |
| 4.7 | Peer identity resolution: PeerID → alias lookup (local cache + DHT) | Both | Peers show as chosen names |

### Week 14 — Polish & Edge Cases

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 4.8 | Handle process death: restore P2P state on Foreground Service restart | Both | App survives Android killing service |
| 4.9 | Handle airplane mode / no SIM: queue messages, notify user | Android | Graceful offline mode |
| 4.10 | Handle permission revocation at runtime | Android | Informs user which features disabled |
| 4.11 | Localization: English + Afrikaans string resources | Android | Multi-language support |
| 4.12 | Accessibility: content descriptions, minimum touch targets (48dp) | Android | Screen-reader friendly |



---

## Phase 5: Testing, Hardening & Release (Weeks 15–18)

**Goal:** Production-ready APK, field tested, published.

### Week 15 — Testing

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 5.1 | Rust unit tests: DHT operations, signature verification, serialization | Rust | >80% Rust test coverage |
| 5.2 | Kotlin unit tests: ViewModels, UseCases, repositories | Android | >80% domain layer coverage |
| 5.3 | Integration tests: Rust swarm with 3+ simulated nodes | Rust | Multi-node scenarios pass |
| 5.4 | Android instrumentation tests: UI flow + Foreground Service | Android | E2E on emulator |

### Week 16 — Performance & Stress

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 5.5 | Benchmark: 50-node simulation (GossipSub message propagation latency) | Rust | <2s propagation under load |
| 5.6 | Memory profiling: 8-hour idle run, check for leaks | Android | No unbounded growth |
| 5.7 | Battery drain measurement: idle vs patrol mode | Android | Within targets (NFR-2) |
| 5.8 | Weak-network testing: packet loss 10–30%, latency 200–2000ms | Both | Degrades gracefully |

### Week 17 — Field Trial

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 5.9 | Deploy anchor node on Raspberry Pi at test location | Rust | Anchor node running 24/7 |
| 5.10 | Internal alpha: 5–10 testers in one suburb | Both | Real-world feedback collected |
| 5.11 | Bug triage + critical fixes from field trial | Both | P0/P1 bugs resolved |
| 5.12 | Data usage validation: compare actual vs estimated | Android | Confirm NFR-4 data target |

### Week 18 — Release

| # | Task | Owner | Deliverable |
|---|------|-------|-------------|
| 5.13 | Signed release AAB (Play Store signing) | Android | Release artifact |
| 5.14 | Play Store listing: screenshots, description, privacy policy | Android | Store listing ready |
| 5.15 | Anchor node release: pre-built binary + Docker image | Rust | One-command anchor deploy |
| 5.16 | User documentation: getting started guide, FAQ | Both | `docs/` folder populated |
| 5.17 | Open-source: LICENSE (MIT/Apache 2.0), CONTRIBUTING.md | Both | GitHub repo public-ready |

**Milestone:** App published to Google Play Store (internal testing track). Anchor node deployable in <5 minutes. All documentation live.

---

## Dependency Graph

```
Phase 0 (Foundation)
  └──▶ Phase 1 (Core Messaging)
         ├──▶ Phase 2 (Map & Location)
         │      └──▶ Phase 4 (Onboarding)
         └──▶ Phase 3 (Connectivity & Resilience)
                └──▶ Phase 5 (Testing & Release)
```

---

## Summary Timeline

| Phase | Weeks | Key Deliverable |
|-------|-------|-----------------|
| 0: Foundation | 1–2 | P2P node running on Android, mDNS discovery |
| 1: Core Messaging | 3–5 | Panic alerts + DHT bulletin board + incident feed |
| 2: Map & Location | 6–8 | Offline map, live peer locations, patrol mode |
| 3: Connectivity & Resilience | 9–11 | NAT traversal, anchor relay, offline queue, battery optimization |
| 4: Onboarding & Multi-Suburb | 12–14 | User onboarding, invite system, profiles, polish |
| 5: Testing & Release | 15–18 | Field trial, Play Store release, anchor node deployment |

**Milestone:** New user installs app → completes onboarding → joins suburb via invite code → sees existing peers and active incidents.
