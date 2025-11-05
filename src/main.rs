#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

use matrix::tests::ex00::ex00;
use matrix::tests::ex01::ex01;
use std::io;
//use matrix::Matrix;
//use matrix::Vector;
use matrix::linear_combination::linear_combination;
fn main() {
    println!("please enter the exercice (ex00, ex01 etc...) : ");
    let mut input_line = String::new();
    io::stdin()
        .read_line(&mut input_line)
        .expect("failed to read line");
    match input_line.as_str().trim() {
        "ex00" => ex00(),
        "ex01" => ex01(),
        _ => println!("wrong input try this format 'ex00' "),
    }
}
