use std::fmt;
use std::ops::{Add, Sub};
use crate::numb::Numb;

#[derive(Clone, Debug)]
pub struct Vector<K> {
    pub data: Vec<K>
}

impl <K: fmt:: Display> fmt::Display for Vector<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            for nb in &self.data {
                writeln!(f, "({})", nb)?
            }
        Ok(())
    }
}

impl<K: Numb> Vector<K> {
pub fn size(& self) -> usize {
        return self.data.len()
    }
}

//operator overload + for Vector<K>
impl<K: Numb> Add for Vector<K> {
    type Output = Self;
    fn add(mut self, v: Vector<K>) -> Self {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        for (i, v2) in v.data.iter().enumerate() {
            self.data[i] += *v2;    
        }
        self
    }
}

//operator overload - for Vector<K>
impl<K: Numb> Sub for Vector<K> {
    type Output = Self;
    fn sub(mut self, v: Vector<K>) -> Self {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        for (i, v2) in v.data.iter().enumerate() {
            self.data[i] -= *v2;    
        }
        self
    }
}

impl<K: Numb>  Vector<K> {
//add a vector to another is just the addition of each line one by one (v1x + v2x, v1y + v2y, etc)
pub fn add(&mut self, v: &Vector<K>) {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        for (i, v2) in v.data.iter().enumerate() {
            self.data[i] += *v2;    
        }
    }
// sub a vector to another is the same as add the neg of the vector
pub fn sub(&mut self, v: &Vector<K>) {
        if self.data.len() != v.data.len() {
            panic!("you can only add vector of same size");
        }
        for (i, v2) in v.data.iter().enumerate() {
            self.data[i] += -*v2;    
        }
    }
pub fn scl(&mut self, scalar: K) {
        for i in 0..self.data.len() {
            self.data[i] *= scalar ;    
        }
    }
}

#[cfg(test)]
mod tests {

    use matrix::Vector;

    #[test]
    fn test_size() {
        let v = Vector {
            data: vec![0, 1, 2, 3, 4]
        };
        assert_eq!(v.size(), 5);
    }

    #[test]
    fn test_overload_add() {
        let v = Vector {
            data: vec![0, 1, 2, 3, 4]
        };
        let v1 = Vector {
            data: vec![0, 1, 2, 3, 4]
        };
        let s = v + v1;
        let v2 = Vector {
            data: vec![0, 1, 2, 3, 4]
        };
        let v3 = Vector {
            data: vec![0, 1, 2, 3, 4]
        };
        let s1 = v2 + v3;
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        assert_eq!(s, s1);
    }
}
