use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub token_address: Pubkey,
    pub token_name: Option<String>,
    pub token_symbol: Option<String>,
    pub token_decimals: Option<u8>,
    pub amm: Option<Pubkey>,
    pub pool_coin: Option<Pubkey>,
    pub pool_pc: Option<Pubkey>,
    pub is_pc_wsol: Option<bool>,
}