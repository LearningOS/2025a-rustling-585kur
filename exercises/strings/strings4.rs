// strings4.rs
//
// Ok, here are a bunch of values-- some are `String`s, some are `&str`s. Your
// task is to call one of these two functions on each value depending on what
// you think each value is. That is, add either `string_slice` or `string`
// before the parentheses on each line. If you're right, it will compile!
//
// No hints this time!

fn string_slice(arg: &str) {
    println!("{}", arg);
}
fn string(arg: String) {
    println!("{}", arg);
}

fn main() {
    string_slice("blue"); // "blue"是字符串字面量，类型为&str
    string("red".to_string()); // to_string()将&str转换为String
    string(String::from("hi")); // String::from直接创建String
    string("rust is fun!".to_owned()); // to_owned()为&str创建拥有所有权的String
    string("nice weather".into()); // into()将&str转换为String
    string(format!("Interpolation {}", "Station")); // format!返回String
    string_slice(&String::from("abc")[0..1]); // 对String切片后取引用，类型为&str
    string_slice("  hello there ".trim()); // trim()返回&str（修剪后的切片）
    string("Happy Monday!".to_string().replace("Mon", "Tues")); // replace()返回新的String
    string("mY sHiFt KeY iS sTiCkY".to_lowercase()); // to_lowercase()返回String
}
