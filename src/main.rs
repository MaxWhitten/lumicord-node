use anyhow::Result;
use libp2p::identity::{self, ed25519};
use std::{fs, path::Path};

const KEYPAIR_PATH: &str = "node_keypair";

fn load_or_create_keypair() -> Result<identity::Keypair> {
    if Path::new(KEYPAIR_PATH).exists() {
        let bytes: Vec<u8> = fs::read(KEYPAIR_PATH)?;
        let secret = ed25519::SecretKey::try_from_bytes(bytes);
        let keypair: ed25519::Keypair = ed25519::Keypair::from(secret?);
        Ok(identity::Keypair::from(keypair))
    } else {
        let keypair = ed25519::Keypair::generate();
        let secret = keypair.secret();
        let secret_bytes = secret.as_ref().to_vec();
        fs::write(KEYPAIR_PATH, secret_bytes)?;
        Ok(identity::Keypair::from(keypair))
    }
}

fn main() -> Result<()> {
    let keypair: identity::Keypair = load_or_create_keypair()?;
    let peer_id: libp2p::PeerId = identity::PeerId::from_public_key(&keypair.public());
    println!("Peer ID: {}", peer_id);
    Ok(())
}
