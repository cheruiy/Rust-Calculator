use std::io;

fn main() {
    println!("Welcome to the Simple Calculator!");

    println!("Enter the first number:");
    let mut first = String::new();
    io::stdin().read_line(&mut first).expect("Failed to read input");
    let first: f64 = first.trim().parse().expect("Please enter a number");

    println!("Enter an operator (+, -, *, /):");
    let mut operator = String::new();
    io::stdin().read_line(&mut operator).expect("Failed to read input");
    let operator = operator.trim();

    println!("Enter the second number:");
    let mut second = String::new();
    io::stdin().read_line(&mut second).expect("Failed to read input");
    let second: f64 = second.trim().parse().expect("Please enter a number");

    let result = match operator {
        "+" => first + second,
        "-" => first - second,
        "*" => first * second,
        "/" => {
            if second != 0.0 {
                first / second
            } else {
                println!("Error: Cannot divide by zero!");
                return;
            }
        },
        _ => {
            println!("Invalid operator");
            return;
        }
    };

    println!("Result: {} {} {} = {}", first, operator, second, result);
}