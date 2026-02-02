use std::sync::Arc;

use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;

use crate::{raydium::{api::RaydiumClient, slippage::get_max_amount_out}, constants::WSOL_DECIMALS, layout::TokenInfo, rpc::client::get_token_balance};

pub async fn get_quote(rpc_client: &Arc<RpcClient>, raydium_client: &RaydiumClient, token_address: &str, mut quantity: f64, side: &str) -> anyhow::Result<(TokenInfo, f64, u128)> {
    let token_info = raydium_client.get_raydium_info(token_address).await?;

    let balance1 = get_token_balance(rpc_client, &token_info.pool_coin.unwrap(), CommitmentConfig::confirmed()).await?;
    let balance2 = get_token_balance(rpc_client, &token_info.pool_pc.unwrap(), CommitmentConfig::confirmed()).await?;

    if side.to_lowercase() == "buy" {
        quantity = quantity * 10_f64.powi(WSOL_DECIMALS as i32);

        let quote = get_max_amount_out(quantity as u128, balance1 as u128, balance2 as u128);
        let quote_f64 = quote as f64 / 10_f64.powi(token_info.token_decimals.unwrap() as i32);
        println!("Quote: {:.4} {}", quote_f64, token_info.token_name.clone().unwrap());

        return Ok((token_info, quote_f64, quote));
    } else if side.to_lowercase() == "sell" {
        quantity = quantity * 10_f64.powi(token_info.token_decimals.unwrap() as i32);

        let quote = get_max_amount_out(quantity as u128, balance2 as u128, balance1 as u128);
        let quote_f64 = quote as f64 / 10_f64.powi(WSOL_DECIMALS as i32);
        println!("Quote: {:.4} SOL", quote_f64);

        return Ok((token_info, quote_f64, quote));
    }

    Ok((token_info, 0.0, 0))
}