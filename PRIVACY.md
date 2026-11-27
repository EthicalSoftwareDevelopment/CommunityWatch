# CommunityWatch — Privacy Notice & POPIA Statement

> **Version:** 1.0 | **Last updated:** 27 November 2026
> **Information Officer:** privacy@communitywatch.example (placeholder — must be
> replaced with a real, monitored contact before any public release)

This notice explains how CommunityWatch ("the App") processes your personal
information, in line with the **Protection of Personal Information Act, 2013
(POPIA)** of South Africa. It must be read together with `DISCLAIMER.md`.

---

## 1. Who is responsible

CommunityWatch is a decentralized, peer-to-peer application. **There is no
central server and the App developers do not collect or store your personal
information.** Because the authors do not act as a "responsible party" for data
you choose to share with your suburb peers, responsibility for lawful
processing sits with **you** and the **operator of any anchor node** you or your
suburb run. This notice describes the safeguards the software provides to help
you meet those obligations.

## 2. What personal information is processed

| Data | Why | Where it goes |
|------|-----|---------------|
| GPS location | Show your position on the suburb map; enable panic alerts to carry coordinates | Broadcast to peers in your suburb topic (opt-in); patrol updates are TTL-bounded |
| Voice clips (≤10 s) | Attach audio to an alert | Shared via content-addressed reference to suburb peers |
| Incident reports & notes | Neighbourhood coordination | Stored on the DHT bulletin board (up to 20 nearby peers), TTL ≤ 96 h |
| Pseudonymous PeerID (Ed25519 public-key fingerprint) | Authenticate messages | Shared with the peers you connect to |
| Optional alias/avatar | Human-readable identity | Shared with your suburb |

We do **not** collect: your name, ID number, email, contacts, or advertising
identifiers. We do **not** use any analytics, tracking, or advertising SDKs.

## 3. Lawful basis (POPIA s11)

Processing relies on your **explicit consent**, given granularly during
onboarding. You may participate in the suburb feed **without** sharing your
location, and you can withdraw consent at any time (see §7).

## 4. Purpose limitation

Your information is used **only** to coordinate neighbourhood safety. It is
never sold, shared with advertisers, mined, or combined across suburbs.

## 5. Distributed storage (important)

Because CommunityWatch is peer-to-peer, incident reports and patrol summaries
may be **temporarily stored on the devices of other suburb members** near the
relevant DHT key. All bulletin records are:

- **TTL-bounded** (maximum 96 hours) and purged by every peer after expiry;
- **pseudonymized** by default (PeerID, not your real name);
- **signed**, so contents cannot be forged or altered;
- **scoped to your suburb** via a hashed shared secret, so outsiders cannot
  retrieve them.

Anchor nodes in Server mode route DHT lookups and must **not** persist bulletin
records beyond what routing requires.

## 6. Security safeguards (POPIA s19)

- Ed25519 signatures on every message (integrity + authenticity).
- Topic ids derived from a hashed shared secret (confidentiality of membership).
- Local database encrypted at rest (SQLCipher), key held in the Android Keystore.
- Private keys stored in hardware-backed keystore where the device supports it.
- Anti-replay nonces to block message injection.

## 7. Your rights (POPIA s23–s25)

From **Settings → Privacy** you can:

- **Access / portability** — export your locally stored data as JSON.
- **Correction** — edit your alias or retract an incident you filed in error
  (a signed revocation record is published to the board).
- **Deletion / withdrawal of consent** — stop location sharing and recording,
  generate a new PeerID to break the link to your history, and erase all local
  incident and patrol data.

## 8. Children

The App is not directed at, and must not be used by, persons under 18.

## 9. Changes

Material changes to this notice will be surfaced in-app before they take effect.
