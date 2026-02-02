use std::io::{self, Write};

pub fn terminal_quote() -> anyhow::Result<(String, String, f64)> {
    let token_address = read_input("Enter the token address: ")?;

     // Prompt for side (buy/sell)
     let side = loop {
        let input = read_input("Enter the side (buy/sell): ")?;
        let side_trimmed = input.to_lowercase();
        if side_trimmed == "buy" || side_trimmed == "sell" {
            break side_trimmed;
        }
        println!("Invalid input. Please enter either 'buy' or 'sell'.");
    };
 
    // Prompt for quantity
    let prompt = format!(
        "Enter the quantity in {}: ",
        if side == "buy" { "SOL" } else { "Tokens" }
    );
    let quantity: f64 = loop {
        let input = read_input(&prompt)?;
        match input.parse() {
            Ok(num) if num > 0.0 => break num,
            _ => println!("Invalid input. Please enter a positive number."),
        }
    };

    Ok((token_address, side, quantity))
}

pub fn terminal_acceptance_slippage() -> anyhow::Result<Option<f64>> {
    loop {
        let input = read_input("Do you accept the quote? (yes/no): ")?;
        let accept_quote_trimmed = input.to_lowercase();
        if accept_quote_trimmed == "yes" {
            break;
        } else if accept_quote_trimmed == "no" {
            println!("Exiting script due to non-acceptance of the quote.");
            return Ok(None);
        } else {
            println!("Invalid input. Please enter either 'yes' or 'no'.");
        }
    }

    let slippage: f64 = loop {
        let input = read_input("Enter the desired slippage (0.1-100): ")?;
        match input.parse() {
            Ok(num) if num >= 0.1 && num <= 100.0 => break num,
            _ => println!("Invalid input. Please enter a number between 0.1 and 100."),
        }
    };

    Ok(Some(slippage))
}

fn read_input(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}