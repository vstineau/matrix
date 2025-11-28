#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

use matrix::tests::{
    ex00::ex00, ex01::ex01, ex02::ex02, ex03::ex03, ex04::ex04, ex05::ex05, ex06::ex06, ex07::ex07,
    ex08::ex08, ex09::ex09, ex10::ex10, ex11::ex11, ex12::ex12, ex13::ex13, ex14::ex14,
};
use std::io;
//use matrix::Matrix;
//use matrix::Vector;

fn main() {
    println!("please enter the exercice (ex00, ex01 etc...) : ");
    let mut input_line = String::new();
    io::stdin()
        .read_line(&mut input_line)
        .expect("failed to read line");
    match input_line.as_str().trim() {
        "ex00" => ex00(),
        "ex01" => ex01(),
        "ex02" => ex02(),
        "ex03" => ex03(),
        "ex04" => ex04(),
        "ex05" => ex05(),
        "ex06" => ex06(),
        "ex07" => ex07(),
        "ex08" => ex08(),
        "ex09" => ex09(),
        "ex10" => ex10(),
        "ex11" => ex11(),
        "ex12" => ex12(),
        "ex13" => ex13(),
        "ex14" => ex14(),
        _ => println!("wrong input try this format 'ex00' "),
    }
}
