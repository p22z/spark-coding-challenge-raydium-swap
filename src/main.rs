
use std::str::FromStr;

use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey, signature::Keypair};
use spark_coding_challenge2::{config::Config, raydium::{api::RaydiumClient, handler::handle_raydium_swap, quote::get_quote}, rpc::{client::{create_rpc_client, get_tx_report}, tx_decode::{extract_ray_log_data, RaydiumSwap}}, terminal::{terminal_acceptance_slippage, terminal_quote}};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    
    let config = Config::from_env()?;

    let keypair = Keypair::from_base58_string(&config.private_key);

    // Create RPC Client
    let rpc_client = create_rpc_client(
        String::from(config.rpc_url),
        CommitmentConfig::confirmed(),
    )?;

    // Create Raydium Api Client
    let client = RaydiumClient::new();

    // Get Token Address, Side, and Quantity from Terminal
    let (token_address, side, quantity) = terminal_quote()?;

    // Get Quote
    let (token_info, _, max_amount_out) = get_quote(&rpc_client, &client, &token_address, quantity, &side).await?;

    // Get Desired Slippage from Terminal or get rejected by the user
    let desired_slippage = terminal_acceptance_slippage()?;

    if desired_slippage.is_none() {
        return Ok(());
    }

    let keypair_wsol_account = Pubkey::from_str(&config.wsol_address).unwrap();

    let is_buy = if side.clone().to_lowercase() == "buy" { true } else { false };

    let tx_hash = handle_raydium_swap(quantity, max_amount_out, &rpc_client, &keypair, keypair_wsol_account, desired_slippage.unwrap(), is_buy, &token_info).await?;

    let report= get_tx_report(&rpc_client, tx_hash).await?;

    let ray_log = extract_ray_log_data(&report);

    let swap = RaydiumSwap::decode(&ray_log.unwrap()).unwrap();
    swap.print_swap_info(&token_info);

    Ok(())
}


