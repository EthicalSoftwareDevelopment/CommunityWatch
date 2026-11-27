# CommunityWatch — Product Requirements Document (PRD)

> **Version:** 1.0 | **Status:** Draft  
> **Target:** Android 8.0+ (API 26+) | **Region:** South Africa  

---

## 1. Product Vision

CommunityWatch is a **fully decentralized, offline-capable neighborhood safety network** that runs entirely peer-to-peer — no central server, no cloud dependency, no monthly fees. Residents in a suburb form an ad-hoc mesh: every phone is a node. Incidents, patrol schedules, and panic alerts propagate instantly, even during load-shedding blackouts.

---

## 2. Core Functional Requirements

### FR-1: Panic Button
- **One-tap activation.** Prominent on-screen button + optional hardware shortcut (e.g., triple power-press).
- Sends a cryptographically signed alert to the suburb's **GossipSub** topic.
- Alert payload: GPS coordinates (±5 m), timestamp, device PeerID, optional short voice clip (≤10 s) or text note.
- Receiving peers: full-screen notification, vibration, audible alarm.

### FR-2: Incident Feed
- Chronological list of incidents in the user's suburb(s).
- Each entry: type (panic/report/patrol check-in), sender alias, relative time, distance from receiver, map thumbnail.
- Populated from live GossipSub + DHT bulletin-board (late-joiners see active incidents).

### FR-3: Interactive Map
- Shows own location and consented peers' real-time positions (opt-in).
- Color-coded incident pins: red=active panic, orange=reported incident, blue=patrol.
- Tap pin → incident card with "Responding" / "On my way" one-tap actions.
- Map tile caching for offline use (MapLibre GL with preloaded suburb tiles).

### FR-4: Patrol Mode
- Patrollers start a "shift" — broadcasts location every 30 s to the suburb GossipSub topic.
- Shift summary (route, duration, incidents) saved locally + optionally to DHT bulletin board.

### FR-5: Decentralized Bulletin Board (DHT PutValue/GetValue)
- Signed, immutable records stored at 20 Kademlia peers closest to the record key hash.
- Record types: Active Incident (TTL-driven, auto-expires), Patrol Roster, Suburb Announcement.
- All records signature-validated before display.

### FR-6: Multi-Suburb Support
- A user may belong to multiple suburbs (home + work).
- Auto-suggest nearby suburbs via geofence; manual join-by-invite code.

### FR-7: User Identity & Reputation (Phase 2)
- Anonymous-by-default (PeerID only). Optional pseudonymous profile (alias + avatar, self-signed cert).
- Optional reputation score based on crowd-verified report accuracy.

---

## 3. Non-Functional Requirements

### NFR-1: Always-On Reliability
- P2P stack inside Android **Foreground Service** with persistent notification ("CommunityWatch is active").
- Auto-restart via `START_STICKY` + `WorkManager` periodic watchdog (every 15 min).

### NFR-2: Battery Efficiency
- **Rust** P2P core (via UniFFI) for lower RAM and no GC pauses vs. Go.
- DHT: **Client Mode** on phones (no routing-table maintenance for the wider network).
- Location throttling: 30 s when patrolling, 5 min when idle.
- Radio duty-cycling: P2P discovery suspends when stationary + screen-off > 15 min.

### NFR-3: NAT Traversal & Carrier Resilience
- **AutoNAT** for reachability detection.
- **DCUtR** (Direct Connection Upgrade through Relay) for hole-punching.
- **Circuit Relay v2** fallback via anchor nodes — essential for ZA carrier CGNAT.
- **mDNS** for zero-data LAN discovery when peers share Wi-Fi.

### NFR-4: Data Minimization
- Cellular data target: < 5 MB/day idle, < 30 MB/day active patrol.
- All gossip: Protobuf binary + zstd compression.
- DHT gets: batched, rate-limited (1/s idle, 10/s active).

### NFR-5: Security
- All messages signed with node's Ed25519 private key.
- Suburb topics keyed by hashed shared secret → no drive-by eavesdropping.
- Panic alerts: rolling anti-replay nonce.
- Bulletin-board records: Lamport timestamp for ordering.

### NFR-6: Offline / Intermittent Connectivity
- Outgoing messages queued locally (SQLite) and sent on connectivity restore.
- Map tiles cached aggressively (preload suburb bounding box on Wi-Fi).
- DHT bulletin board provides eventual consistency for late joiners.

### NFR-7: Android Compatibility
- Min SDK 26 (Android 8.0) — covers 95%+ ZA active devices.
- Target SDK 34 (Android 14).
- Handles manufacturer battery optimizations (Samsung, Xiaomi, Huawei, Oppo) — onboarding wizard prompts whitelisting.

### NFR-8: POPI Act Compliance (South Africa)

CommunityWatch processes personal information as defined by the **Protection of Personal Information Act (POPIA, Act 4 of 2013)** — including GPS location, voice recordings, patrol routes, and pseudonymous PeerIDs. The following measures ensure compliance with the 8 conditions for lawful processing:

#### Condition 1: Accountability
- A designated **Information Officer** role is documented in the repository (`PRIVACY.md`).
- All processing decisions are traceable to a specific design choice with rationale.

#### Condition 2: Processing Limitation (Consent & Necessity)
- **Explicit opt-in consent** at onboarding for each category: location sharing, voice recording, PeerID visibility.
- Consent is granular — a user can participate in the suburb feed **without** sharing their location.
- No processing of children's data (app is not targeted at under-18s).
- Personal information is processed only for the specific purpose of neighborhood safety coordination — never for marketing, profiling, or sale.

#### Condition 3: Purpose Specification
- At onboarding, the app clearly states: "Your location, voice clips, and incident reports are shared with other verified members of your suburb for safety coordination only."
- Data is used for **one purpose only**: neighborhood watch. No secondary uses.

#### Condition 4: Further Processing Limitation
- Data stored in the DHT bulletin board is immutable by design, but TTL-limited.
- No data mining, no analytics, no aggregation across suburbs.

#### Condition 5: Information Quality
- Users can correct their own records (update alias, revoke an incident report they filed in error) via a "correct" or "retract" action in the feed.
- Retracted records are flagged in the DHT; peers stop displaying them.

#### Condition 6: Openness
- A `PRIVACY.md` document is bundled in the app and available in Settings.
- Users are notified if a new version changes data handling significantly.
- The information officer contact is accessible from within the app.

#### Condition 7: Security Safeguards
- All wire messages are Ed25519-signed (integrity + authenticity).
- Suburb topics are hashed with a shared secret (confidentiality of topic membership).
- Local database at rest uses **SQLCipher** (encrypted SQLite) with a key derived from Android Keystore.
- Private keys stay in hardware-backed Android Keystore (TEE) where available.
- Voice clips and images are stored with file-level encryption.
- Anti-replay nonces prevent message injection.

#### Condition 8: Data Subject Participation
- Users can request a copy of their personal data stored locally (export as JSON from Settings).
- Users can request deletion of their DHT records by issuing a **signed revocation record** to the bulletin board — peers honor revocation by purging on sight.
- Users can withdraw consent at any time (Settings → Withdraw Consent), which:
  - Stops all location sharing immediately.
  - Stops voice recording.
  - Switches PeerID to a newly generated one (break link to history).
  - Deletes all local incident and patrol data.

#### POPIA-Specific DHT Considerations

The decentralized nature of the DHT means personal data (incident reports, patrol summaries) is stored on 20 peers' devices by the Kademlia `PutValue` operation. This is treated as **cross-border / distributed storage** under POPIA:

- Only **TTL-limited records** are stored in the DHT (max 96 hours). After TTL, peers MUST purge.
- Records are pseudonymized (PeerID, not real name) by default.
- The shared-suburb-secret model ensures only verified suburb members can retrieve bulletin records — unauthorized retrieval requires breaking Ed25519 or possessing the secret.
- Users are informed during onboarding that their incident reports will be temporarily stored on other members' devices within the suburb.

#### Operator Obligations

- App operators (anyone running an anchor node) must not inspect, log, or retain DHT records beyond their TTL.
- Anchor node operators sign an "operator agreement" (included in the anchor setup guide) acknowledging their obligations under POPIA.
- Anchor nodes in Server Mode only route DHT queries — they do not persist bulletin records longer than necessary for routing.

---

## 4. Technology Decisions

| Concern              | Decision                                  | Rationale                                                                 |
|----------------------|-------------------------------------------|---------------------------------------------------------------------------|
| P2P library          | **rust-libp2p**                           | Lower RAM, no GC pauses, UniFFI for Android FFI.                          |
| FFI binding          | **UniFFI** (Mozilla)                      | Auto-generates Kotlin bindings from Rust; battle-tested in Firefox mobile.|
| UI framework         | **Jetpack Compose** + Material 3          | Modern declarative UI; official Google recommendation.                    |
| Map                  | **MapLibre GL** (open-source MapBox fork) | No API key required; supports offline vector tiles.                       |
| Serialization        | **Protobuf**                              | Compact binary format; libp2p native.                                     |
| Local DB             | **SQLite** (via Room)                     | Reliable, transactional, ships with Android.                              |
| Image/Voice storage  | Local filesystem + content hashes in DHT  | No central blob store; blobs referenced by CID.                           |
| Crypto               | **Ed25519** (libp2p identity)             | Standard for libp2p PeerIDs; fast signing on ARM.                         |
| Compression          | **zstd** (level 3)                        | Excellent ratio/speed tradeoff on ARM.                                    |

---

## 5. Anchor Node Specification

Each suburb should deploy **at least one** anchor node (ideally 2 for redundancy):

- **Hardware:** Raspberry Pi 4 (2 GB) or Android TV box, Ethernet to home fibre, powered via UPS/mini-UPS.
- **Software:** Headless `communitywatch-anchor` binary (Rust) running:
  - libp2p **Server Mode** DHT.
  - Circuit Relay v2 listener.
  - Optional: Prometheus metrics endpoint for health monitoring.
- **Expected load:** Serves 50–200 mobile peers per suburb on a Raspberry Pi 4.

---

## 6. Out of Scope (v1)

- End-to-end encrypted voice/video calls.
- Integration with private security companies (ADR, Fidelity, etc.).
- Automated drone dispatch.
- Blockchain / token-based incentives.
- iOS support.
- Web dashboard.
