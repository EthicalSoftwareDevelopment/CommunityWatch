# CommunityWatch

A fully decentralized, offline-capable neighbourhood safety network for Android —
peer-to-peer, no central server, no monthly fees. Built for South African
suburbs where load-shedding and carrier CGNAT are everyday realities.

> ⚠️ **Experimental demo software.** Not intended for real-life safety use.
> Read [`DISCLAIMER.md`](DISCLAIMER.md) before using anything here.

---

## Documentation

| Document | Purpose |
|----------|---------|
| [`REQUIREMENTS.md`](REQUIREMENTS.md) | Product requirements (functional + non-functional, incl. POPIA compliance) |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | System architecture, data flows, risk register |
| [`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md) | 18-week phased delivery plan |
| [`PRIVACY.md`](PRIVACY.md) | POPIA privacy notice |
| [`DISCLAIMER.md`](DISCLAIMER.md) | Liability disclaimer & safety tips |

## Repository layout

```
CommunityWatch/
├── Cargo.toml                  # Rust workspace root
├── rust/
│   ├── proto/                  # communitywatch-proto: wire messages (protobuf)
│   ├── core/                   # communitywatch-core: identity, topics, alerts, bulletin board
│   ├── net/                    # communitywatch-net: libp2p mesh (TCP/Noise/Yamux + mDNS)
│   ├── ffi/                    # communitywatch-ffi: UniFFI bindings + node lifecycle
│   └── anchor/                 # communitywatch-anchor: headless relay node
├── android/                    # Android app (Kotlin + Jetpack Compose)
├── scripts/gen-bindings.ps1    # regenerate Kotlin bindings from the Rust core
└── .github/workflows/ci.yml    # CI: rust fmt + clippy + build + test
```

## Building the Rust core

Requires a recent stable Rust toolchain (no `protoc` needed).

```bash
cargo build --workspace      # build everything
cargo test  --workspace      # run the full test suite
```

Run the anchor node CLI:

```bash
cargo run -p communitywatch-anchor -- --suburb melville-jhb --secret s3cret --dry-run
```

## What works today

- **Identity** — Ed25519 keypair + self-certifying PeerID (fingerprint).
- **Topic derivation** — suburb gossip topics & DHT keys from a hashed shared secret.
- **Signed alerts** — panic/report/patrol messages with canonical encoding, verification, and anti-replay nonces.
- **Bulletin board** — TTL-bounded, Lamport-ordered, signature-verified records with an in-memory store that prunes on read.
- **libp2p mesh** — real TCP + Noise + Yamux transport with mDNS LAN discovery, identify, and ping (`communitywatch-net`).
- **GossipSub broadcast** — real-time suburb alerts on hashed topics (tuned for small suburb meshes).
- **Kademlia bulletin board** — DHT `put`/`get` over the custom `/suburb-watch/kad/1.0.0` protocol, with client/server modes.
- **Node lifecycle over FFI** — `SuburbNode` (start/listen/dial/subscribe/publish/dht/poll events) exposed via UniFFI (`communitywatch-ffi`).
- **Node config** — resource caps tuned for 3 GB RAM devices.
- **Anchor CLI** — configuration smoke test.

## Generating the Kotlin bindings

The Android layer calls the Rust core through UniFFI-generated Kotlin:

```powershell
pwsh -File scripts/gen-bindings.ps1
# -> android/app/src/main/java/uniffi/communitywatch_ffi/communitywatch_ffi.kt
```

The generated bindings are git-ignored; run the script after changing the FFI
surface in `rust/ffi`.

## Roadmap (high level)

| Phase | Weeks | Focus |
|-------|-------|-------|
| 0 | 1–2 | Foundation: P2P node on device, mDNS discovery |
| 1 | 3–5 | Core messaging: GossipSub alerts + DHT bulletin board |
| 2 | 6–8 | Map, live peer locations, patrol mode |
| 3 | 9–11 | NAT traversal, anchor relay, offline queue, battery |
| 4 | 12–14 | Onboarding, multi-suburb, profiles |
| 5 | 15–18 | Testing, field trial, Play Store release |

See [`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md) for the task-level breakdown.
