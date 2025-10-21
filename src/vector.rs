use std::fmt;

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

impl<K> Vector<K> {
fn add(&mut self, v: &Vector<K>) {
        todo!();
    }
fn sub(&mut self, v: &Vector<K>) {
        todo!();
    }
fn scl(&mut self, a: K) {
        todo!();
    }
}
