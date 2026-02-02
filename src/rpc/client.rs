use std::sync::Arc;

use solana_client::{nonblocking::rpc_client::RpcClient, rpc_config::{RpcSendTransactionConfig, RpcTransactionConfig}};
use solana_sdk::{commitment_config::{CommitmentConfig, CommitmentLevel}, instruction::Instruction, message::{v0::Message, VersionedMessage}, program_pack::Pack, pubkey::Pubkey, signature::{Keypair, Signature}, signer::Signer, transaction::VersionedTransaction};
use solana_transaction_status::{EncodedConfirmedTransactionWithStatusMeta, UiTransactionEncoding};
use spl_associated_token_account::get_associated_token_address;


pub fn create_rpc_client( rpc_url: String, commitment: CommitmentConfig) -> anyhow::Result<Arc<RpcClient>> {
    Ok(Arc::new(RpcClient::new_with_commitment(rpc_url, commitment)))
}

pub async fn get_token_balance(rpc_client: &Arc<RpcClient>, wallet_address: &Pubkey, commitment: CommitmentConfig) -> anyhow::Result<u64> {
    let balance = rpc_client.get_token_account_balance_with_commitment(wallet_address, commitment).await?;
    let amount = balance.value.amount.parse::<u64>()?;
    Ok(amount)
}

pub async fn send_and_confirm_tx(
    client: &Arc<RpcClient>,
    instructions: Vec<Instruction>,
    keypair: &Keypair,
) -> anyhow::Result<Signature> {
    let recent_blockhash = client.get_latest_blockhash().await?;

    // Create Transaction Message
    let message = Message::try_compile(&keypair.pubkey(), &instructions, &vec![], recent_blockhash)?;

    // Create Transaction
    let versioned_transaction =
        VersionedTransaction::try_new(VersionedMessage::V0(message), &[&keypair])?;

    // Send Transaction Config
    let tx_config = RpcSendTransactionConfig {
        skip_preflight: false,
        preflight_commitment: Some(CommitmentLevel::Confirmed),
        encoding: Some(UiTransactionEncoding::Base64),
        max_retries: Some(5),
        min_context_slot: None,
    };

    // Send the transaction
    match client
        .send_and_confirm_transaction_with_spinner_and_config(
            &versioned_transaction,
            CommitmentConfig::confirmed(),
            tx_config,
        )
        .await
    {
        Ok(sig) => {
            println!("Tx signature: {:?}", sig);
            Ok(sig)
        }
        Err(e) => Err(anyhow::anyhow!("Error sending transaction: {:?}", e)),
    }
}



#[derive(Debug)]
pub enum TokenAccountStatus {
    Initialized {
        address: Pubkey,
        balance: u64,
    },
    NotInitialized {
        expected_address: Pubkey,
    },
    Invalid,
}

pub async fn check_token_account_status(
    rpc_client: &RpcClient,
    owner: &Pubkey,
    mint: &Pubkey,
) -> anyhow::Result<TokenAccountStatus> {
    let associated_token_account = get_associated_token_address(owner, mint);
    
    match rpc_client.get_account(&associated_token_account).await {
        Ok(account) => {
            // Account exists, check if it's properly initialized
            match spl_token::state::Account::unpack(&account.data) {
                Ok(token_account) => {
                    Ok(TokenAccountStatus::Initialized {
                        address: associated_token_account,
                        balance: token_account.amount,
                    })
                }
                Err(_) => {
                    Ok(TokenAccountStatus::Invalid)
                }
            }
        }
        Err(_) => {
            // Account doesn't exist
            Ok(TokenAccountStatus::NotInitialized {
                expected_address: associated_token_account,
            })
        }
    }
}


pub async fn get_tx_report(rpc_client: &RpcClient, tx_hash: Signature) -> anyhow::Result<EncodedConfirmedTransactionWithStatusMeta> {
    let config = RpcTransactionConfig {
        encoding: Some(UiTransactionEncoding::Json),
        commitment: Some(CommitmentConfig::confirmed()),
        max_supported_transaction_version: Some(0),
    };

    let transaction = rpc_client.get_transaction_with_config(&tx_hash, config).await?;

    Ok(transaction)
}

