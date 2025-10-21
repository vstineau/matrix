use std::fmt;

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

