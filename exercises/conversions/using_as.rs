// using_as.rs
//
// Type casting in Rust is done via the usage of the `as` operator. Please note
// that the `as` operator is not only used when type casting. It also helps with
// renaming imports.
//
// The goal is to make sure that the division does not fail to compile and
// returns the proper type.
//
// Execute `rustlings hint using_as` or use the `hint` watch subcommand for a
// hint.

fn average(values: &[f64]) -> f64 {
    let total = values.iter().sum::<f64>();
    // 将usize类型的长度转换为f64类型，解决类型不匹配问题
    total / values.len() as f64
}

fn main() {
    let values = [3.5, 0.3, 13.0, 11.7];
    println!("{}", average(&values));
}

#[cfg(test)]
mod tests {
    use super::*;

    // 测试函数不能有参数和返回值，重命名为test_average并修正结构
    #[test]
    fn test_average() {
        let values = [3.5, 0.3, 13.0, 11.7];
        assert_eq!(average(&values), 7.125);
    }
}
