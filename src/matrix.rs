use crate::numb::Numb;
use std::fmt;
use std::ops::{Add, Sub};

#[derive(Clone, Debug)]
pub struct Matrix<K> {
    pub data: Vec<Vec<K>>,
}

impl<K: fmt::Display> fmt::Display for Matrix<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.data {
            write!(f, "( ")?;
            for nb in row {
                write!(f, "{} ", nb)?
            }
            writeln!(f, ")")?;
        }
        Ok(())
    }
}

impl <K: Numb> Add for Matrix<K> {
    type Output = Self;
    fn add(mut self, m: Matrix<K>) -> Self {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (i, m2) in m.data.iter().enumerate() {
            for (j, m3) in m2.iter().enumerate() {
                self.data[i][j] += *m3;
            }
        }
        self
    }
}

impl <K: Numb> Sub for Matrix<K> {
    type Output = Self;
    fn sub(mut self, m: Matrix<K>) -> Self {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (i, m2) in m.data.iter().enumerate() {
            for (j, m3) in m2.iter().enumerate() {
                self.data[i][j] -= *m3;
            }
        }
        self
    }
}

impl <K: Numb> Matrix<K> {
    //return shape of the matrix
    pub fn shape(&self) -> (usize, usize) {
        return (self.data.len(), self.data[0].len());
    }
    // return true if matrix is square
    pub fn is_square(&self) -> bool {
        return self.data[0].len() == self.data.len();
    }
    pub fn add(&mut self, m: &Matrix<K>) {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (i, m2) in m.data.iter().enumerate() {
            for (j, m3) in m2.iter().enumerate() {
                self.data[i][j] += *m3;
            }
        }
    }
    pub fn sub(&mut self, m: &Matrix<K>) {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (i, m2) in m.data.iter().enumerate() {
            for (j, m3) in m2.iter().enumerate() {
                self.data[i][j] -= *m3;
            }
        }
    }
    pub fn scl(&mut self, a: K) {
        for i in 0..self.data.len() {
            for j in 0..self.data[i].len() {
                self.data[i][j] *= a;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Matrix;

    #[test]
    fn test_shape() {
        let m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        assert_eq!(m.shape(), (3, 3));
        assert_eq!(m1.shape(), (3, 3));
    }
    #[test]
    fn test_matrix_add() {
        let mut m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m2 = Matrix {
            data: vec![
                    vec![0, 2, 4],
                    vec![0, 2, 4],
                    vec![0, 2, 4]
            ]
        };
        m.add(&m1);
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m2.data[i][j]);
            }
        }
    }
    #[test]
    fn test_matrix_add_overload() {
        let m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m2 = Matrix {
            data: vec![
                    vec![0, 2, 4],
                    vec![0, 2, 4],
                    vec![0, 2, 4]
            ]
        };
        let m3 = m1 + m;
        for i in 0..m3.shape().0 {
            for j in 0..m3.shape().1 {
                assert_eq!(m3.data[i][j], m2.data[i][j]);
            }
        }
    }
    #[test]
    fn test_matrix_sub() {
        let mut m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 2, 4],
                    vec![0, 2, 4],
                    vec![0, 2, 4]
            ]
        };
        let m2 = Matrix {
            data: vec![
                    vec![0, -1, -2],
                    vec![0, -1, -2],
                    vec![0, -1, -2]
            ]
        };
        m.sub(&m1);
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m2.data[i][j]);
            }
        }
    }
    #[test]
    fn test_matrix_sub_overload() {
        let m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 2, 4],
                    vec![0, 2, 4],
                    vec![0, 2, 4]
            ]
        };
        let m2 = Matrix {
            data: vec![
                    vec![0, -1, -2],
                    vec![0, -1, -2],
                    vec![0, -1, -2]
            ]
        };
        let m3 = m - m1;
        for i in 0..m3.shape().0 {
            for j in 0..m3.shape().1 {
                assert_eq!(m3.data[i][j], m2.data[i][j]);
            }
        }
    }
    #[test]
    fn test_matrix_scl() {
        let mut m = Matrix {
            data: vec![
                    vec![0, 1, 2],
                    vec![0, 1, 2],
                    vec![0, 1, 2]
            ]
        };
        let m1 = Matrix {
            data: vec![
                    vec![0, 3, 6],
                    vec![0, 3, 6],
                    vec![0, 3, 6]
            ]
        };
        m.scl(3);
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m1.data[i][j]);
            }
        }
    }
}
