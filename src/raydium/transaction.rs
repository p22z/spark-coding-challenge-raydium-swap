use std::vec;

use solana_sdk::{
    compute_budget::ComputeBudgetInstruction, instruction::Instruction, pubkey::Pubkey,
    signature::Keypair, signer::Signer,
};
use spl_associated_token_account::instruction::create_associated_token_account;
use crate::{
    constants::TOKEN_PROGRAM, raydium::instruction::create_raydium_swap_instruction, layout::TokenInfo};


pub fn raydium_swap_tx(
    amount_in: u64,
    amount_out: u64,
    is_buy: bool,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(40_000);

    let cup = ComputeBudgetInstruction::set_compute_unit_price(1_000_000);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(200_000);

    let rsi: Instruction = if is_buy {
        // Raydium Buy Swap Instructions
        create_raydium_swap_instruction(
            amount_in,
            true,
            amount_out,
            keypair.pubkey(),
            keypair_wsol_account.clone(),
            token_info,
        )
    } else {
        // Raydium Sell Swap Instructions
        create_raydium_swap_instruction(
            amount_in,
            false,
            amount_out,
            keypair.pubkey(),
            keypair_wsol_account.clone(),
            token_info,
        )
    };

    // Create Transaction Instructions
    let instructions = vec![cul, cup, rsi, ladsl];

    Ok(instructions)
}

pub fn new_raydium_swap_tx(
    amount_in: u64,
    min_amount_out: u64,
    is_buy: bool,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(70_000);

    let cup = ComputeBudgetInstruction::set_compute_unit_price(1_000_000);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(300_000);

    // Create Associated Token Account for SPL Token
    let cata = create_associated_token_account(
        &keypair.pubkey(),         // funding_address
        &keypair.pubkey(),         // keypair_address
        &token_info.token_address, // token_mint_address
        &TOKEN_PROGRAM,            // token_program
    );

    let rsi = if is_buy {
        create_raydium_swap_instruction(
            amount_in,
            true,
            min_amount_out,
            keypair.pubkey(),
            keypair_wsol_account.clone(),
            token_info,
        )
    } else {
        create_raydium_swap_instruction(
            amount_in,
            false,
            min_amount_out,
            keypair.pubkey(),
            keypair_wsol_account.clone(),
            token_info,
        )
    };

    // Create Transaction Instructions
    let instructions = vec![cul, cup, cata, rsi, ladsl];

    Ok(instructions)
}
