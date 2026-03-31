/*
By: <Asen Doiron>
Date: 2026-03-31
Program Details: <The purpose of this program is to allow the user to input two negative or positive values and be told which of the four quadrants they are in>
*/
use std::io;
fn main() {
    let mut input1 = String::new();
    println!("Enter a + or - number:");
    io::stdin().read_line(&mut input1).expect("Failed to read line");
    let number1: f64 = input1.trim().parse().expect("Enter a + or - number:");

    let mut input2 = String::new();
    println!("Enter a + or - number:");
    io::stdin().read_line(&mut input2).expect("Failed to read line");
    let number2: f64 = input2.trim().parse().expect("Enter a + or - number:");

    if number1 > 0 as f64 && number2 > 0 as f64 {
        println!("This number is in quadrant 1");
    }
    else if number1 < 0 as f64 && number2 > 0 as f64 {
        println!("This number is in quadrant 2");
    }
    else if number1 < 0 as f64 && number2 < 0 as f64 {
        println!("This number is in quadrant 3");
    }
    else if number1 > 0 as f64 && number2 < 0 as f64 {
        println!("This number is in quadrant 4");
    }
}

