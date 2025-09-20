// functions2.rs
//
// Execute `rustlings hint functions2` or use the `hint` watch subcommand for a
// hint.

fn main() {
    func(2);
}

fn func(number: i32) {
    for i in 0..number {
        println!("Ring Call number");
        println!("Ring Call number{}", i + 1);
    }
}
