use std::fmt::{Debug, Display};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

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
    fn zero() -> Self;
    fn one() -> Self;
    fn abs(&self) -> Self;
    fn to_f32(&self) -> f32;
    fn to_f64(&self) -> f64;

    fn fma(a: Self, b: Self, c: Self) -> Self {
        (a * b) + c
    }
}

impl Numb for i32 {
    fn zero() -> Self {
        0
    }
    fn one() -> Self {
        1
    }
    fn abs(&self) -> Self {
        if *self >= Self::zero() {
            *self
        } else {
            -self
        }
    }
    fn to_f32(&self) -> f32 {
        *self as f32
    }
    fn to_f64(&self) -> f64 {
        *self as f64
    }
}
impl Numb for i64 {
    fn zero() -> Self {
        0
    }
    fn one() -> Self {
        1
    }
    fn abs(&self) -> Self {
        if *self >= Self::zero() {
            *self
        } else {
            -self
        }
    }
    fn to_f32(&self) -> f32 {
        *self as f32
    }
    fn to_f64(&self) -> f64 {
        *self as f64
    }
}
impl Numb for f32 {
    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.
    }
    fn abs(&self) -> Self {
        if *self >= Self::zero() {
            *self
        } else {
            -self
        }
    }
    fn to_f32(&self) -> f32 {
        *self
    }
    fn to_f64(&self) -> f64 {
        *self as f64
    }
    fn fma(a: Self, b: Self, c: Self) -> Self {
        a.mul_add(b, c)
    }
}
impl Numb for f64 {
    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.
    }
    fn abs(&self) -> Self {
        if *self >= Self::zero() {
            *self
        } else {
            -self
        }
    }
    fn to_f32(&self) -> f32 {
        *self as f32
    }
    fn to_f64(&self) -> f64 {
        *self
    }
    fn fma(a: Self, b: Self, c: Self) -> Self {
        a.mul_add(b, c)
    }
}
