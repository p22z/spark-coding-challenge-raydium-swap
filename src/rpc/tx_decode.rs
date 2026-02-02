use base64::{Engine as _, engine::general_purpose};
use solana_transaction_status::{option_serializer::OptionSerializer, EncodedConfirmedTransactionWithStatusMeta};

use crate::{constants::WSOL_DECIMALS, layout::TokenInfo};

pub fn extract_ray_log_data(transaction: &EncodedConfirmedTransactionWithStatusMeta) -> Option<String> {
    let meta = transaction.transaction.meta.as_ref()?;
    
    let log_messages = match &meta.log_messages {
        OptionSerializer::Some(messages) => messages,
        OptionSerializer::None | OptionSerializer::Skip => return None,
    };
    
    for message in log_messages {
        if let Some(data) = message.strip_prefix("Program log: ray_log: ") {
            return Some(data.to_string());
        }
    }
    
    None
}

#[derive(Debug)]
pub struct RaydiumSwap {
    pub amount_in: u64,
    pub min_amount_out: u64,
    pub amount_out: u64,
    pub direction: u64,
}

impl RaydiumSwap {
    pub fn decode(base64_log: &str) -> Option<Self> {
        let bytes = general_purpose::STANDARD.decode(base64_log).ok()?;
        
        if bytes.len() < 57 {
            return None;
        }

        let amount_in = Self::read_u64_le(&bytes[1..9]);
        let min_amount_out = Self::read_u64_le(&bytes[9..17]);
        let amount_out = Self::read_u64_le(&bytes[49..57]);
        let direction = Self::read_u64_le(&bytes[17..25]);

        Some(RaydiumSwap {
            amount_in,
            min_amount_out,
            amount_out,
            direction,
        })
    }

    fn read_u64_le(bytes: &[u8]) -> u64 {
        let mut buf = [0u8; 8];
        buf.copy_from_slice(bytes);
        u64::from_le_bytes(buf)
    }

    pub fn executed_price(&self, token_decimals: u8) -> f64 {
        if self.direction == 2 {
            (self.amount_in as f64 / 10_f64.powf(WSOL_DECIMALS as f64)) / (self.amount_out as f64 / 10_f64.powf(token_decimals as f64))

        } else {
            (self.amount_out as f64 / 10_f64.powf(WSOL_DECIMALS as f64)) / (self.amount_in as f64 / 10_f64.powf(token_decimals as f64))
        }
    }

    pub fn print_swap_info(&self, token_info: &TokenInfo) {

        let token_decimals = token_info.token_decimals.unwrap_or(0);

        if self.direction == 2 {
            println!("=== Raydium Swap ===");
            println!("Type: BUY");
            println!("Amount In: {}", self.amount_in as f64 / 10_f64.powf(WSOL_DECIMALS as f64));
            println!("Amount Out: {}", self.amount_out as f64 / 10_f64.powf(token_decimals as f64));
            let slippage_difference = ((self.min_amount_out as f64 - self.amount_out as f64) / self.min_amount_out as f64) * 100.0;
            println!("There was a {:.2}% difference between the slippage you requested and the slippage that was executed.", slippage_difference);
            println!("Executed Price: {:.9} Token/SOL", self.executed_price(token_decimals));
            println!("==================");
        } else {
            println!("=== Raydium Swap ===");
            println!("Type: SELL"); 
            println!("Amount In: {}", self.amount_in as f64 / 10_f64.powf(token_decimals as f64));
            println!("Amount Out: {}", self.amount_out as f64 / 10_f64.powf(WSOL_DECIMALS as f64));
            let slippage_difference = ((self.min_amount_out as f64 - self.amount_out as f64) / self.min_amount_out as f64) * 100.0;
            println!("There was a {:.2}% difference between the slippage you requested and the slippage that was executed.", slippage_difference);
            println!("Executed Price: {:.9} Token/SOL", self.executed_price(token_decimals));
            println!("==================");
        }
    }
}

// Simple function to analyze any Raydium log
pub fn analyze_raydium_log(base64_log: &str, token_info: &TokenInfo) {
    match RaydiumSwap::decode(base64_log) {
        Some(swap) => swap.print_swap_info(token_info),
        None => println!("Failed to decode Raydium log"),
    }
}