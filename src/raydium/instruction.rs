use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};
use spl_associated_token_account::get_associated_token_address;

use crate::{
    constants::{AMM_AUTHORITY, RAYDIUM_LP_V4, TOKEN_PROGRAM},
    layout::TokenInfo,
};

/// Get the buy swap instruction for a Raydium swap.
pub fn create_raydium_swap_instruction(
    amount_in: u64,
    is_buy: bool,
    min_amount_out: u64,
    keypair_pubkey: Pubkey,
    keypair_wsol_account: Pubkey,
    token_info: &TokenInfo,
) -> Instruction {
    let user_token_account =
        get_associated_token_address(&keypair_pubkey, &token_info.token_address);

    // Set source and destination accounts based on swap direction
    let (source_account, destination_account) = if is_buy {
        (keypair_wsol_account, user_token_account)
    } else {
        (user_token_account, keypair_wsol_account)
    };

    let accounts = vec![
        // SPL Token
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        // AMM
        AccountMeta::new(token_info.amm.unwrap(), false),
        AccountMeta::new_readonly(AMM_AUTHORITY, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new(token_info.pool_coin.unwrap(), false),
        AccountMeta::new(token_info.pool_pc.unwrap(), false),
        // Serum
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        // User accounts
        AccountMeta::new(source_account, false),
        AccountMeta::new(destination_account, false),
        AccountMeta::new_readonly(keypair_pubkey, true),
    ];

    Instruction {
        program_id: RAYDIUM_LP_V4,
        accounts,
        data: serialize_swap_instruction(amount_in, min_amount_out),
    }
}

/// Serialize the data for a swap instruction.
fn serialize_swap_instruction(amount_in: u64, minimum_amount_out: u64) -> Vec<u8> {
    let mut data = Vec::new();
    data.push(9); // Instruction identifier
    data.extend_from_slice(&amount_in.to_le_bytes());
    data.extend_from_slice(&minimum_amount_out.to_le_bytes());
    data
}
