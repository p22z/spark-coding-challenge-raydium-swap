// Raydium takes a 0.25% fee (9975/10000)
const RAYDIUM_SWAP_FEE: u64 = 9975;
const FEE_DENOMINATOR: u128 = 10000;

// We use u128 because Raydium uses u128 for internal Maths.
// Given an input amount of an asset and pair reserves, returns the maximum output amount of the other asset
pub fn get_max_amount_out(amount_in: u128, reserve_in: u128, reserve_out: u128) -> u128 {
    let amount_in_with_fee = amount_in * RAYDIUM_SWAP_FEE as u128;
    let numerator = amount_in_with_fee * reserve_out;
    let mut denominator = reserve_in * FEE_DENOMINATOR;
    denominator += amount_in_with_fee;
    let max_amount_out = numerator / denominator;
    max_amount_out
}

// We use u128 because Raydium uses u128 for internal Maths.
/// Get the minimum amount out to prevent sandwich attacks.
pub fn get_min_amount_out(max_amount_out: u128, slippage: f64) -> u128 {
    let slippage_formatted = 1000.0 - (slippage * 10.0);
    // Note: slippage is out of of 1000 so 995 = 99.5% or 0.5%
    let numerator = max_amount_out * slippage_formatted as u128;
    let min_amount_out = numerator / 1000;
    min_amount_out
}