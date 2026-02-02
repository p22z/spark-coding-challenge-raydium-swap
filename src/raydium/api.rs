use std::str::FromStr;

use reqwest;
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

use crate::{layout::TokenInfo, constants::RAYDIUM_API_BASE_URL};

#[derive(Debug, Serialize, Deserialize)]
pub struct PoolInfoApiResponse {
    pub data: PoolInfoData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PoolInfoData {
    pub data: Vec<PoolInfo>,

}

#[derive(Debug, Serialize, Deserialize)]
pub struct PoolInfo {
    pub id: String,
    #[serde(rename = "mintA")]
    pub mint_a: MintInfo,
    #[serde(rename = "mintB")]
    pub mint_b: MintInfo,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MintInfo {
    pub address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct PoolKeyApiResponse {
    pub data: Vec<PoolKey>,

}

#[derive(Debug, Serialize, Deserialize)]
pub struct PoolKey {
    pub vault: Vault,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Vault {
    #[serde(rename = "A")]
    pub a: String,
    #[serde(rename = "B")]
    pub b: String,
}


pub struct RaydiumClient {
    client: reqwest::Client,
    base_url: String,
}

impl RaydiumClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: RAYDIUM_API_BASE_URL.to_string(),
        }
    }

    // Lets assume that the pool with the highest liquidity is the pool we are looking for
    pub async fn get_pools_by_mint(&self, token_address: &str) -> anyhow::Result<(String, MintInfo, MintInfo)> {
        Pubkey::from_str(token_address)
        .map_err(|e| anyhow::anyhow!("Invalid token address '{}': {}", token_address, e))?;
    
        let url = format!(
            "{}/pools/info/mint?mint1={}&poolType=standard&poolSortField=liquidity&sortType=desc&pageSize=10&page=1",
            self.base_url, token_address
        );

        let response = self
            .client
            .get(&url)
            .header("accept", "application/json")
            .send()
            .await?;

        let api_response: PoolInfoApiResponse = response.json().await?;

        let pool_data = api_response.data.data
        .get(0)
        .ok_or_else(|| anyhow::anyhow!("No pools found for token address: {}", token_address))?;

        let pool_id = pool_data.id.clone();
        let mint_a = pool_data.mint_a.clone();
        let mint_b = pool_data.mint_b.clone();

        Ok((pool_id, mint_a, mint_b))
    }

    pub async fn get_pools_by_ids(&self, id: &str) -> anyhow::Result<(String, String)> {
        let url = format!("{}/pools/key/ids?ids={}", self.base_url, id);
        
        let response = self
            .client
            .get(&url)
            .header("accept", "application/json")
            .send()
            .await?;

        let api_response: PoolKeyApiResponse = response.json().await?;

        let pool_key = api_response.data
        .get(0)
        .ok_or_else(|| anyhow::anyhow!("No pool key found for id: {}", id))?;

        let vault_a = pool_key.vault.a.clone();
        let vault_b = pool_key.vault.b.clone();
        
        Ok((vault_a, vault_b))
    }

    fn create_token_info(
        token_address: &str,
        selected_mint: &MintInfo,
        pool_id: &str,
        vault_a: &str,
        vault_b: &str,
        is_pc_wsol: bool,
    ) -> anyhow::Result<TokenInfo> {
        Ok(TokenInfo {
            token_address: Pubkey::from_str(token_address)?,
            token_name: Some(selected_mint.name.clone()),
            token_symbol: Some(selected_mint.symbol.clone()),
            token_decimals: Some(selected_mint.decimals),
            amm: Some(Pubkey::from_str(pool_id)?),
            pool_coin: Some(Pubkey::from_str(vault_a)?),
            pool_pc: Some(Pubkey::from_str(vault_b)?),
            is_pc_wsol: Some(is_pc_wsol),
        })
    }

    pub async fn get_raydium_info(&self, token_address: &str) -> anyhow::Result<TokenInfo> {
        let (pool_id, mint_a , mint_b) = self.get_pools_by_mint(token_address).await?;
        let (vault_a, vault_b) = self.get_pools_by_ids(&pool_id).await?;

        let (selected_mint, is_pc_wsol) = if mint_a.address == token_address {
            (&mint_a, true)
        } else if mint_b.address == token_address {
            (&mint_b, false)
        } else {
            return Err(anyhow::anyhow!(
                "Token address {} not found in pool. Pool contains: {}-{} and {}-{}", 
                token_address, 
                mint_a.name, 
                mint_a.address,
                mint_b.name,
                mint_b.address
            ));
        };

       let updated_token_info = Self::create_token_info(
            token_address,
            selected_mint,
            &pool_id,
            &vault_a,
            &vault_b,
            is_pc_wsol,
        )?;

    Ok(updated_token_info)
    }
}