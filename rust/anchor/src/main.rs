//! # communitywatch-anchor
//!
//! Headless anchor/relay node intended to run on a Raspberry Pi or spare
//! Android TV box on a home fibre connection (see REQUIREMENTS.md §5).
//!
//! The anchor runs the DHT in **Server** mode and acts as a libp2p Circuit
//! Relay v2 so that phones behind strict carrier CGNAT can always reach the
//! suburb mesh. It exposes **no HTTP/web server** — liveness is checked with a
//! libp2p ping, not an HTTP health endpoint.
//!
//! This binary is a thin CLI over `communitywatch-core`. The libp2p swarm is
//! wired in a later milestone; today it validates configuration and prints the
//! identity + topic the anchor would serve.

use communitywatch_core::node::{DhtMode, NodeConfig};
use communitywatch_core::{identity::Identity, topic};

/// Parsed command-line options.
struct Options {
    suburb_id: String,
    secret: Vec<u8>,
    /// Print config and exit without running (useful for CI/smoke tests).
    dry_run: bool,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut suburb_id = None;
        let mut secret = None;
        let mut dry_run = false;

        let mut it = args.iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--suburb" => suburb_id = it.next().cloned(),
                "--secret" => secret = it.next().map(|s| s.as_bytes().to_vec()),
                "--dry-run" => dry_run = true,
                "-h" | "--help" => return Err(usage()),
                other => return Err(format!("unknown argument: {other}\n\n{}", usage())),
            }
        }

        Ok(Options {
            suburb_id: suburb_id.ok_or_else(|| format!("missing --suburb\n\n{}", usage()))?,
            secret: secret.ok_or_else(|| format!("missing --secret\n\n{}", usage()))?,
            dry_run,
        })
    }
}

fn usage() -> String {
    "communitywatch-anchor --suburb <id> --secret <secret> [--dry-run]".to_string()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // No arguments at all: print help and exit non-zero.
    if args.is_empty() {
        eprintln!("{}", usage());
        std::process::exit(2);
    }

    let options = match Options::parse(&args) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(2);
        }
    };

    let config = NodeConfig::anchor();
    let identity = Identity::generate();
    let gossip_topic = topic::gossip_topic(&options.suburb_id, &options.secret);
    let provider_key = topic::provider_key(&options.suburb_id, &options.secret);

    println!("communitywatch-anchor v{}", env!("CARGO_PKG_VERSION"));
    println!("  suburb id      : {}", options.suburb_id);
    println!("  peer id        : {}", identity.peer_id());
    println!("  dht mode       : {:?}", config.mode);
    println!("  gossip topic   : {gossip_topic}");
    println!("  provider key   : {}", hex::encode(&provider_key));
    println!("  max connections: {}", config.max_connections);
    println!("  kad protocol   : {}", topic::KAD_PROTOCOL_ID);

    assert_eq!(config.mode, DhtMode::Server);

    if options.dry_run {
        println!("dry-run: configuration OK, exiting.");
        return;
    }

    println!("\nAnchor would now start the libp2p Circuit Relay v2 + Server-mode DHT.");
    println!("(swarm wiring lands in a later milestone; see ARCHITECTURE.md §2.3)");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_required_options() {
        let o = Options::parse(&args(&["--suburb", "melville", "--secret", "s3cret"])).unwrap();
        assert_eq!(o.suburb_id, "melville");
        assert_eq!(o.secret, b"s3cret");
        assert!(!o.dry_run);
    }

    #[test]
    fn missing_suburb_is_an_error() {
        assert!(Options::parse(&args(&["--secret", "x"])).is_err());
    }

    #[test]
    fn unknown_flag_is_an_error() {
        assert!(Options::parse(&args(&["--suburb", "a", "--secret", "b", "--nope"])).is_err());
    }

    #[test]
    fn dry_run_flag_parses() {
        let o = Options::parse(&args(&["--suburb", "a", "--secret", "b", "--dry-run"])).unwrap();
        assert!(o.dry_run);
    }
}
