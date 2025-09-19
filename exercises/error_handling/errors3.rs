// errors3.rs
//
// This is a program that is trying to use a completed version of the
// `total_cost` function from the previous exercise. It's not working though!
// Why not? What should we do to fix it?
//
// Execute `rustlings hint errors3` or use the `hint` watch subcommand for a
// hint.
use std::num::ParseIntError;

// 修改main返回类型，支持错误传播
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut tokens = 100;
    let pretend_user_input = "8";

    // 用?传播total_cost的错误
    let cost = total_cost(pretend_user_input)?;

    if cost > tokens {
        println!("You can't afford that many!");
    } else {
        tokens -= cost;
        println!("You now have {} tokens.", tokens);
    }

    Ok(()) // 无错误时返回Ok(())
}

pub fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;
    let qty = item_quantity.parse::<i32>()?; // 解析失败时返回Err

    Ok(qty * cost_per_item + processing_fee)
}
