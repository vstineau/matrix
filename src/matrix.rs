use std::fmt;

#[derive(Clone, Debug)]
pub struct Matrix<K> {
    pub data: Vec<Vec<K>>
}

impl <K: fmt:: Display> fmt::Display for Matrix<K> {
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

impl<K> Matrix<K> {
pub fn shape(& self) -> (usize, usize) {
        return (self.data.len(), self.data[0].len())
    }
pub fn is_square(& self) -> bool {
        return self.data[0].len() == self.data.len()
    }
fn add(&mut self, v: &Matrix<K>) {
    todo!();
    }
fn sub(&mut self, v: &Matrix<K>) {
    todo!();
    }
fn scl(&mut self, a: K) {
    todo!();
    }
}

