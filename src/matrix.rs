use crate::numb::Numb;
use crate::Vector;
use std::fmt;
use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Debug)]
pub enum MatrixError {
    SingularMatrix,
    MatrixNotSquare,
    Msg(String),
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatrixError::SingularMatrix => writeln!(f, "Matrix is singular"),
            MatrixError::MatrixNotSquare => writeln!(f, "Matrix is not square"),
            MatrixError::Msg(s) => writeln!(f, "{}", s),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix<K> {
    pub data: Vec<Vec<K>>,
}

impl<K: Numb + fmt::Display> fmt::Display for Matrix<K> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.data {
           //write!(f, "[ ")?;
            for nb in row {
                write!(f, "{}, ", nb.to_f32())?
            }
            writeln!(f)?;
            //writeln!(f, "]")?;
        }
        Ok(())
    }
}

// implement ::from(Vec<Vec<K>>)
impl<K: Numb> From<Vec<Vec<K>>> for Matrix<K> {
    fn from(data: Vec<Vec<K>>) -> Self {
        Matrix { data: data }
    }
}

// implement ::from([K; N])
impl<K: Numb, const R: usize, const C: usize> From<[[K; C]; R]> for Matrix<K> {
    fn from(arr: [[K; C]; R]) -> Self {
        let data = arr
            .into_iter()
            .map(|row| row.into_iter().collect::<Vec<K>>())
            .collect::<Vec<Vec<K>>>();
        Matrix { data }
    }
}

// operator overload * by Numb
impl<K: Numb> Mul<K> for Matrix<K> {
    type Output = Self;
    fn mul(mut self, scalar: K) -> Self {
        for i in 0..self.data.len() {
            for j in 0..self.data[i].len() {
                self.data[i][j] *= scalar;
            }
        }
        self
    }
}

// operator overload * by Vector
impl<K: Numb> Mul<Vector<K>> for Matrix<K> {
    type Output = Vector<K>;
    fn mul(self, rhs: Vector<K>) -> Self::Output {
        assert_eq!(
            self.shape().1,
            rhs.size(),
            "matrix number of column must match vector size"
        );
        let mut result = Vector::zero(rhs.size());

        for i in 0..rhs.size() {
            let mut sum = K::zero();
            for (m_row, v) in self.data[i].iter().zip(rhs.data.iter()) {
                sum += *v * *m_row
            }
            result.data[i] = sum;
        }
        result
    }
}
// operator overload *
impl<K: Numb> Mul for Matrix<K> {
    type Output = Self;
    fn mul(self, m: Matrix<K>) -> Self {
        let shape_a = self.shape();
        let shape_b = m.shape();
        assert_eq!(
            shape_a.1, shape_b.0,
            "first matrix number of column must match second matrix number of rows"
        );
        let mut result = vec![vec![K::zero(); shape_b.1]; shape_b.0];
        for i in 0..shape_a.0 {
            for j in 0..shape_b.1 {
                let mut sum = K::zero();
                for k in 0..shape_b.0 {
                    sum += self.data[i][k] * m.data[k][j];
                }
                result[i][j] = sum;
            }
        }
        Matrix { data: result }
    }
}

// operator overload +
impl<K: Numb> Add for Matrix<K> {
    type Output = Self;
    fn add(mut self, m: Matrix<K>) -> Self {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (row_self, row_m) in self.data.iter_mut().zip(m.data.iter()) {
            for (a, b) in row_self.iter_mut().zip(row_m.iter()) {
                *a += *b;
            }
        }
        self
    }
}

// operator overload -
impl<K: Numb> Sub for Matrix<K> {
    type Output = Self;
    fn sub(mut self, m: Matrix<K>) -> Self {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (row_self, row_m) in self.data.iter_mut().zip(m.data.iter()) {
            for (a, b) in row_self.iter_mut().zip(row_m.iter()) {
                *a -= *b;
            }
        }
        self
    }
}

impl<K: Numb> SubAssign for Matrix<K> {
    fn sub_assign(&mut self, rhs: Self) {
        self.sub(&rhs);
    }
}

impl<K: Numb> AddAssign for Matrix<K> {
    fn add_assign(&mut self, rhs: Self) {
        self.add(&rhs);
    }
}

impl<K: Numb> MulAssign<K> for Matrix<K> {
    fn mul_assign(&mut self, rhs: K) {
        self.scl(rhs);
    }
}

impl<K: Numb> Matrix<K> {
    pub fn is_zero_matrix(&self) -> bool {
        for a in self.data.iter() {
            for b in a.iter() {
                if *b != K::zero() {
                    return false;
                }
            }
        }
        true
    }
    //return shape of the matrix (row, column)
    pub fn shape(&self) -> (usize, usize) {
        self.data
            .first()
            .map_or((0, 0), |row| (self.data.len(), row.len()))
    }
    // return true if matrix is square
    pub fn is_square(&self) -> bool {
        if self.data.len() == 0 {
            false
        } else {
            self.data[0].len() == self.data.len()
        }
    }
    pub fn add(&mut self, m: &Matrix<K>) {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (row_self, row_m) in self.data.iter_mut().zip(m.data.iter()) {
            for (a, b) in row_self.iter_mut().zip(row_m.iter()) {
                *a += *b;
            }
        }
    }
    pub fn sub(&mut self, m: &Matrix<K>) {
        assert_eq!(self.shape(), m.shape(), "matrix shape doesn't match");
        for (row_self, row_m) in self.data.iter_mut().zip(m.data.iter()) {
            for (a, b) in row_self.iter_mut().zip(row_m.iter()) {
                *a -= *b;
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
    pub fn mul_vec(&self, vec: &Vector<K>) -> Vector<K> {
        assert_eq!(
            self.shape().1,
            vec.size(),
            "matrix number of column must match vector size"
        );
        let mut result = Vector::zero(vec.size());

        for i in 0..vec.size() {
            let mut sum = K::zero();
            for (m_row, v) in self.data[i].iter().zip(vec.data.iter()) {
                sum += *v * *m_row
            }
            result.data[i] = sum;
        }
        result
    }
    pub fn mul_mat(&self, mat: &Matrix<K>) -> Matrix<K> {
        let shape_a = self.shape();
        let shape_b = mat.shape();
        assert_eq!(
            shape_a.1, shape_b.0,
            "first matrix number of column must match second matrix number of rows"
        );
        let mut result = vec![vec![K::zero(); shape_b.1]; shape_b.0];
        for i in 0..shape_a.0 {
            for j in 0..shape_b.1 {
                let mut sum = K::zero();
                for k in 0..shape_b.0 {
                    sum += self.data[i][k] * mat.data[k][j];
                }
                result[i][j] = sum;
            }
        }
        Matrix { data: result }
    }
    pub fn trace(&self) -> K {
        assert!(self.is_square(), "matrix must be square for this operation");
        let mut sum = K::zero();
        let size = self.shape().0;
        for i in 0..size {
            sum += self.data[i][i];
        }
        sum
    }
    pub fn transpose(&self) -> Matrix<K> {
        let shape = self.shape();

        let mut result = vec![vec![K::zero(); shape.0]; shape.1];

        for i in 0..shape.0 {
            for j in 0..shape.1 {
                result[j][i] = self.data[i][j];
            }
        }
        Matrix { data: result }
    }
    fn det2x2(&self) -> K {
        self.data[0][0] * self.data[1][1] - self.data[0][1] * self.data[0][1]
    }
    fn det3x3(&self) -> K {
        let d1 = self.data[0][0] * self.data[1][1] * self.data[2][2];
        let d2 = self.data[0][1] * self.data[1][2] * self.data[2][0];
        let d3 = self.data[0][2] * self.data[1][0] * self.data[2][1];
        let d4 = self.data[2][0] * self.data[1][1] * self.data[0][2];
        let d5 = self.data[2][1] * self.data[1][2] * self.data[0][0];
        let d6 = self.data[2][2] * self.data[1][0] * self.data[0][1];

        d1 + d2 + d3 - d4 - d5 - d6
    }
    fn det4x4(&self) -> K {
        let (row_nb, col_nb) = self.shape();
        let mut result = self.clone();
        let mut r_pivot = 0;
        let mut row_swap = K::one();
        let eps = 1e-12;
        for c_pivot in 0..col_nb {
            for i in r_pivot..row_nb {
                if result.data[i][c_pivot].abs().to_f64() > eps {
                    if i != r_pivot {
                        result.data.swap(r_pivot, i);
                        row_swap = -row_swap;
                    }
                    break;
                }
            }
            //set to 0 all the value below the pivot on pivot column
            let pivot = result.data[r_pivot][c_pivot];
            if pivot.abs().to_f64() <= eps {
                continue;
            }
            for i in (r_pivot + 1)..row_nb {
                let factor = result.data[i][c_pivot] / pivot;
                if factor.abs().to_f64() <= eps {
                    continue;
                }
                for j in c_pivot..col_nb {
                    result.data[i][j] = result.data[i][j] - factor * result.data[r_pivot][j];
                }
            }
            r_pivot += 1;
            if r_pivot >= row_nb {
                break;
            }
        }
        result.data[0][0] * result.data[1][1] * result.data[2][2] * result.data[3][3] * row_swap
    }
    //https://uel.unisciel.fr/physique/outils_nancy/outils_nancy_ch11/co/apprendre_ch11_15.html
    pub fn determinant(&self) -> K {
        assert!(
            self.is_square(),
            "matrix should be square to calculate the determinant"
        );
        let shape = self.shape();
        match shape {
            (2, 2) => self.det2x2(),
            (3, 3) => self.det3x3(),
            (4, 4) => self.det4x4(),
            _ => panic!("error you cant compute the determinant of a matrix superior to 4x4 "),
        }
    }
    //https://fr.wikipedia.org/wiki/%C3%89limination_de_Gauss-Jordan#Calcul_de_l'inverse_d'une_matrice_carr%C3%A9e
    pub fn inverse(&mut self) -> Result<Matrix<K>, MatrixError> {
        if self.is_square() == false {
            return Err(MatrixError::MatrixNotSquare);
        }
        if self.determinant() == K::zero() {
            return Err(MatrixError::SingularMatrix);
        }
        let shape = self.shape();
        let mut augmented = Matrix::from(vec![vec![K::zero(); shape.1 * 2]; shape.0]);
        for (a, b) in augmented.data.iter_mut().zip(self.data.iter()) {
            for (a1, b1) in a.iter_mut().zip(b.iter()) {
                *a1 = *b1;
            }
        }
        for i in 0..shape.0 {
            for j in shape.1..shape.1 * 2 {
                if i == (j - shape.1) {
                    augmented.data[i][j] = K::one();
                } else {
                    augmented.data[i][j] = K::zero()
                }
            }
        }
        let rref = augmented.reduce_row_echelon();

        for (a, b) in self.data.iter_mut().zip(rref.data.iter()) {
            for (a1, b1) in a.iter_mut().zip(b[shape.1..].iter()) {
                *a1 = *b1;
            }
        }
        Ok(self.clone())
    }
    //https://en.wikipedia.org/wiki/Gaussian_elimination
    //https://fr.wikipedia.org/wiki/%C3%89limination_de_Gauss-Jordan
    pub fn row_echelon(&self) -> Matrix<K> {
        // find first pivot by searching non nul value then swaping rows
        let (row_nb, col_nb) = self.shape();
        let mut result = self.clone();
        let mut r_pivot = 0;
        let eps = 1e-12;
        for c_pivot in 0..col_nb {
            for i in r_pivot..row_nb {
                if result.data[i][c_pivot].abs().to_f64() > eps {
                    if i != r_pivot {
                        result.data.swap(r_pivot, i);
                    }
                    break;
                }
            }
            //set to 0 all the value below the pivot on pivot column
            let pivot = result.data[r_pivot][c_pivot];
            if pivot.abs().to_f64() <= eps {
                continue;
            }
            for i in (r_pivot + 1)..row_nb {
                let factor = result.data[i][c_pivot] / pivot;
                if factor.abs().to_f64() <= eps {
                    continue;
                }
                for j in c_pivot..col_nb {
                    result.data[i][j] = result.data[i][j] - factor * result.data[r_pivot][j];
                }
            }
            r_pivot += 1;
            if r_pivot >= row_nb {
                break;
            }
        }
        result
    }
    pub fn reduce_row_echelon(&self) -> Matrix<K> {
        // find better first pivot by searching the max abs value then swaping rows
        let (row_nb, col_nb) = self.shape();
        let eps = 1e-12;
        let mut result = self.clone();
        let mut r_pivot = 0;
        for c_pivot in 0..col_nb {
            let mut max_row_index = r_pivot;
            let mut max_val = result.data[r_pivot][c_pivot].abs();
            for i in (r_pivot + 1)..row_nb {
                if result.data[i][c_pivot].abs() > max_val {
                    max_val = result.data[i][c_pivot].abs();
                    max_row_index = i;
                }
            }
            if max_val.to_f64() <= eps {
                continue;
            }
            if max_row_index != r_pivot {
                result.data.swap(r_pivot, max_row_index);
            }
            let pivot = result.data[r_pivot][c_pivot];
            if pivot.abs().to_f64() <= eps {
                continue;
            }
            //normalize the pivot line to set pivot to 1
            for a in result.data[r_pivot].iter_mut() {
                *a /= pivot;
            }
            //set to 0 all the value below the pivot on pivot column
            for i in 0..row_nb {
                if i == r_pivot {
                    continue;
                }
                let factor = result.data[i][c_pivot];
                for j in c_pivot..col_nb {
                    result.data[i][j] = result.data[i][j] - factor * result.data[r_pivot][j];
                }
            }
            r_pivot += 1;
            if r_pivot >= row_nb {
                break;
            }
        }
        result
    }
    pub fn rank(self) -> usize {
        if self.is_zero_matrix() {
            return 0;
        }
        let mut rank = 0usize;
        let row_echelon_form = self.row_echelon();
        for a in row_echelon_form.data.iter() {
            for b in a.iter() {
                if *b != K::zero() {
                    rank += 1;
                    break;
                }
            }
        }
        rank
    }
}

#[cfg(test)]
mod tests {
    use super::Matrix;

    #[test]
    fn test_determinant() {}
    #[test]
    fn test_matrix_shape() {
        let m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        assert_eq!(m.shape(), (3, 3));
        assert_eq!(m1.shape(), (3, 3));
    }
    #[test]
    fn test_matrix_add() {
        let mut m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m2 = Matrix {
            data: vec![vec![0, 2, 4], vec![0, 2, 4], vec![0, 2, 4]],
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
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m2 = Matrix {
            data: vec![vec![0, 2, 4], vec![0, 2, 4], vec![0, 2, 4]],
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
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 2, 4], vec![0, 2, 4], vec![0, 2, 4]],
        };
        let m2 = Matrix {
            data: vec![vec![0, -1, -2], vec![0, -1, -2], vec![0, -1, -2]],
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
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 2, 4], vec![0, 2, 4], vec![0, 2, 4]],
        };
        let m2 = Matrix {
            data: vec![vec![0, -1, -2], vec![0, -1, -2], vec![0, -1, -2]],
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
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 3, 6], vec![0, 3, 6], vec![0, 3, 6]],
        };
        m.scl(3);
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m1.data[i][j]);
            }
        }
    }

    #[test]
    fn test_matrix_scl_overload() {
        let mut m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 3, 6], vec![0, 3, 6], vec![0, 3, 6]],
        };
        m = m * 3;
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m1.data[i][j]);
            }
        }
    }

    #[test]
    fn test_matrix_product_overload() {
        let mut m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 3, 6], vec![0, 3, 6], vec![0, 3, 6]],
        };
        let m2 = Matrix {
            data: vec![vec![0, 9, 18], vec![0, 9, 18], vec![0, 9, 18]],
        };
        m = m * m1;
        println!("{}", m);
        println!("{}", m2);
        for i in 0..m.shape().0 {
            for j in 0..m.shape().1 {
                assert_eq!(m.data[i][j], m2.data[i][j]);
            }
        }
    }

    #[test]
    fn test_mul_mat() {
        let m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let m1 = Matrix {
            data: vec![vec![0, 3, 6], vec![0, 3, 6], vec![0, 3, 6]],
        };
        let res = Matrix {
            data: vec![vec![0, 9, 18], vec![0, 9, 18], vec![0, 9, 18]],
        };
        assert_eq!(m1.mul_mat(&m), res)
    }

    #[test]
    fn test_trace() {
        let m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        assert_eq!(m.trace(), 3);
        let m = Matrix {
            data: vec![vec![1, 3, 6], vec![0, 3, 6], vec![0, 3, 6]],
        };
        assert_eq!(m.trace(), 10);
        let m = Matrix {
            data: vec![vec![2, 9, 18], vec![0, 9, 18], vec![0, 9, 18]],
        };
        assert_eq!(m.trace(), 29);

    }
    
    #[test]
    fn test_transpose() {
        let m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let result = Matrix {
            data: vec![vec![0, 0, 0], vec![1, 1, 1], vec![2, 2, 2]],
        };
        assert_eq!(m.transpose(), result);
        
        let m = Matrix {
            data: vec![vec![12, 1, -5], vec![-6, 0, 13], vec![-48, 14, 2]],
        };
        let result = Matrix {
            data: vec![vec![12, -6, -48], vec![1, 0, 14], vec![-5, 13, 2]],
        };
        assert_eq!(m.transpose(), result);
    }
    #[test]
    fn test_row_echelon_form() {
        let m = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 1, 2], vec![0, 1, 2]],
        };
        let result = Matrix {
            data: vec![vec![0, 1, 2], vec![0, 0, 0], vec![0, 0, 0]],
        };
        assert_eq!(m.row_echelon(), result);
    }
}
