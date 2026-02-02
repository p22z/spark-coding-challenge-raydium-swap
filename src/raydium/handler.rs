use std::sync::Arc;

use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signature}, signer::Signer,
};

use crate::{constants::WSOL_DECIMALS, layout::TokenInfo, raydium::{slippage::get_min_amount_out, transaction::{new_raydium_swap_tx, raydium_swap_tx}}, rpc::client::{check_token_account_status, send_and_confirm_tx, TokenAccountStatus}};


pub async fn handle_raydium_swap(
    mut amount_in: f64,
    max_amount_out: u128,
    rpc_client: &Arc<RpcClient>,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    slippage: f64,
    is_buy: bool,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    if is_buy {
        amount_in = amount_in * 10_f64.powf(WSOL_DECIMALS as f64);
    } else {
        amount_in = amount_in * 10_f64.powf(token_info.token_decimals.unwrap() as f64);
    }
    let amount_in_scaled = amount_in as u64;

    let min_amount_out = get_min_amount_out(max_amount_out, slippage) as u64;

    let token_account_status = check_token_account_status(&rpc_client, &keypair.pubkey(), &token_info.token_address).await?;

    let transaction_raydium = match token_account_status {
        TokenAccountStatus::Initialized { .. } => raydium_swap_tx(
            amount_in_scaled,
            min_amount_out,
            is_buy,
            &keypair,
            keypair_wsol_account,
            token_info,
        )?,
        TokenAccountStatus::NotInitialized { .. } => new_raydium_swap_tx(
            amount_in_scaled,
            min_amount_out,
            is_buy,
            &keypair,
            keypair_wsol_account,
            token_info,
        )?,
        TokenAccountStatus::Invalid => return Err(anyhow::anyhow!("Token account status is invalid")),
    };

    let sig = send_and_confirm_tx(&rpc_client, transaction_raydium, keypair).await?;
        
    Ok(sig)
}