use std::ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign, Div, DivAssign, Neg};
use std::fmt::{Debug, Display};

pub trait Numb :
    Add<Output = Self> +    // a + b
    AddAssign +             // a += b  
    Sub<Output = Self> +    // a - b
    SubAssign +             // a -= b
    Mul<Output = Self> +    // a * b
    MulAssign +             // a *= b
    Div<Output = Self> +    // a / b
    DivAssign +             // a /=
    Neg<Output = Self> +    // -a
    PartialEq +             // a == b, a != b
    PartialOrd +            // a < b, a > b, a >= b , a <= b 
    Copy +                  // value can be copied 
    Debug +                 // println!("{:?}", a); 
    Display +               // println!("{}", a);
    Clone +                 // value can use .clone() method 
    Sized                   // size of Numb is known at compilation time
{
    
}

impl Numb for i32 {}
impl Numb for i64 {}
impl Numb for f32 {}
impl Numb for f64 {}

