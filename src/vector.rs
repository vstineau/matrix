use crate::numb::Numb;
use std::fmt;
use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Clone, Debug, PartialEq)]
pub struct Vector<K> {
    pub data: Vec<K>,
}

impl<K: fmt::Display> fmt::Display for Vector<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for nb in &self.data {
            writeln!(f, "[{:.1}]", nb)?
        }
        Ok(())
    }
}

// implement ::from(Vec<K>)
impl<K: Numb> From<Vec<K>> for Vector<K> {
    fn from(data: Vec<K>) -> Self {
        Vector { data: data }
    }
}

// implement ::from(&[K])
impl<K: Numb> From<&[K]> for Vector<K> {
    fn from(slice: &[K]) -> Self {
        Vector {
            data: slice.to_vec(),
        }
    }
}

// implement ::from([K; N])
impl<K: Numb, const N: usize> From<[K; N]> for Vector<K> {
    fn from(arr: [K; N]) -> Self {
        Vector { data: arr.to_vec() }
    }
}

//return size of the vector
impl<K: Numb> Vector<K> {
    pub fn size(&self) -> usize {
        return self.data.len();
    }
}

//operator overload * for Vector<K> mult by Numb
impl<K: Numb> Mul<K> for Vector<K> {
    type Output = Self;
    fn mul(mut self, scalar: K) -> Self {
        for i in 0..self.data.len() {
            self.data[i] *= scalar;
        }
        self
    }
}

//operator overload * for Vector<K>
impl<K: Numb> Mul for Vector<K> {
    type Output = K;
    fn mul(self, v: Vector<K>) -> K {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        let mut result = K::zero();
        for (a, b) in self.data.iter().zip(v.data.iter()) {
            result += *a * *b;
        }
        result
    }
}

//operator overload + for Vector<K>
impl<K: Numb> Add for Vector<K> {
    type Output = Self;
    fn add(mut self, v: Vector<K>) -> Self {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        for (a, b) in self.data.iter_mut().zip(v.data.iter()) {
            *a += *b;
        }
        self
    }
}

//operator overload - for Vector<K>
impl<K: Numb> Sub for Vector<K> {
    type Output = Self;
    fn sub(mut self, v: Vector<K>) -> Self {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        for (a, b) in self.data.iter_mut().zip(v.data.iter()) {
            *a -= *b;
        }
        self
    }
}

//operator overload -= for Vector<K>
impl<K: Numb> SubAssign for Vector<K> {
    fn sub_assign(&mut self, rhs: Self) {
        self.sub(&rhs);
    }
}

//operator overload *= for Vector<K> by Numb
impl<K: Numb> MulAssign<K> for Vector<K> {
    fn mul_assign(&mut self, rhs: K) {
        self.scl(rhs);
    }
}

//operator overload += for Vector<K>
impl<K: Numb> AddAssign for Vector<K> {
    fn add_assign(&mut self, rhs: Self) {
        self.add(&rhs);
    }
}

impl<K: Numb> Vector<K> {
    pub fn zero(size: usize) -> Self {
        let mut data = Vec::with_capacity(size);
        for _i in 0..size {
            data.push(K::zero());
        }
        Vector { data }
    }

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
            self.data[i] *= scalar;
        }
    }
    pub fn dot(&self, v: &Vector<K>) -> K {
        assert_eq!(self.data.len(), v.data.len(), "vector sizes must match");
        let mut result = K::zero();
        for (a, b) in self.data.iter().zip(v.data.iter()) {
            result += *a * *b;
        }
        result
    }
    //taxicab norm or manhattan norm
    pub fn norm_1(&self) -> f32 {
        let mut sum = 0f32;
        for a in &self.data {
            sum += a.to_f32().abs();
        }
        sum
    }
    //Euclidean norm
    pub fn norm(&self) -> f32 {
        let mut res = 0f32;
        for a in &self.data {
            res = a.to_f32().mul_add(a.to_f32(), res);
        }
        res.sqrt()
    }
    //supremum norm
    pub fn norm_inf(&self) -> f32 {
        let mut max = 0f32;
        for a in &self.data {
            max = max.max(a.to_f32().abs());
        }
        max
    }
}

#[cfg(test)]
mod tests {

    use super::Vector;

    #[test]
    fn test_vector_size() {
        let v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        assert_eq!(v.size(), 5);
    }

    #[test]
    fn test_vector_add() {
        let mut v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        v.add(&v1);
        let v2 = Vector {
            data: vec![0, 2, 4, 6, 8],
        };
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..v.size() {
            assert_eq!(v2.data[i], v.data[i]);
        }
    }

    #[test]
    fn test_vector_sub() {
        let mut v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 2, 3, 4, 5],
        };
        v.sub(&v1);
        let v2 = Vector {
            data: vec![0, -1, -1, -1, -1],
        };
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..v.size() {
            assert_eq!(v2.data[i], v.data[i]);
        }
    }

    #[test]
    fn test_vector_overload_add() {
        let v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let s = v + v1;
        let v2 = Vector {
            data: vec![0, 2, 4, 6, 8],
        };
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..s.size() {
            assert_eq!(s.data[i], v2.data[i]);
        }
    }

    #[test]
    fn test_vector_overload_sub() {
        let v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v3 = Vector {
            data: vec![0, 0, 0, 0, 0],
        };
        let s = v - v1;
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..s.size() {
            assert_eq!(s.data[i], v3.data[i]);
        }
    }

    #[test]
    fn test_vector_scl() {
        let mut v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 5, 10, 15, 20],
        };
        v.scl(5);
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..v1.size() {
            assert_eq!(v1.data[i], v.data[i]);
        }
    }

    #[test]
    fn test_vector_scl_overload() {
        let mut v = Vector {
            data: vec![0, 1, 2, 3, 4],
        };
        let v1 = Vector {
            data: vec![0, 5, 10, 15, 20],
        };
        v = v * 5;
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        for i in 0..v1.size() {
            assert_eq!(v1.data[i], v.data[i]);
        }
    }

    #[test]
    fn test_vector_scl_product_overload() {
        let v = Vector {
            data: vec![2, 3, 4],
        };
        let v1 = Vector {
            data: vec![1, -2, 2],
        };
        let res = v * v1;
        // This assert would fire and test will fail.
        // Please note, that private functions can be tested too!
        assert_eq!(res, 4);
    }
    #[test]
    fn test_dot_product() {
        let v = Vector {
            data: vec![2, 3, 4],
        };
        let v1 = Vector {
            data: vec![1, -2, 2],
        };
        let p = v.dot(&v1);
        assert_eq!(p, 4)
    }
    #[test]
    fn test_norm1() {
        let v = Vector {
            data: vec![2, 3, 4],
        };
        assert_eq!(v.norm_1(), 9.);
        let v = Vector {
            data: vec![-2, 3, -4],
        };
        assert_eq!(v.norm_1(), 9.);
    }
    #[test]
    fn test_norm() {
        let v = Vector {
            data: vec![2, 3, 4],
        };
        let res: f32 = 29.0;
        assert_eq!(v.norm(), res.sqrt());
    }
    #[test]
    fn test_norm_inf() {
        let v = Vector {
            data: vec![2, 3, 4],
        };
        assert_eq!(v.norm_inf(), 4.);
        let v = Vector {
            data: vec![-2.90, 3.87, -84.78],
        };
        assert_eq!(v.norm_inf(), 84.78);
    }
}
