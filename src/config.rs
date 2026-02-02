// src/config.rs
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub rpc_url: String,
    pub private_key: String,
    pub wsol_address: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenv::dotenv().ok();
        
        Ok(Config {
            rpc_url: env::var("RPC").expect("RPC must be set"),
            private_key: env::var("PRIVATE_KEY").expect("PRIVATE_KEY must be set"),
            wsol_address: env::var("WSOL_ADDRESS").expect("WSOL_ADDRESS must be set"),
        })
    }
}