use std::fmt;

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

impl<K:Clone + Copy > Vector<K> {
pub fn size(& self) -> usize {
        return self.data.len()
    }
pub fn add(&mut self, v: &Vector<K>) {
        if (self.data.len() != v.data.len()) {
            panic!("you can only add vector of same size");
        }
        for (i, v2) in v.data.iter().enumerate() {
            self.data[i] += *v2;    
        }
    }
fn sub(&mut self, v: &Vector<K>) -> Vector<K> {
        todo!();
    }
fn scl(&mut self, a: K) -> Vector<K> {
        todo!();
    }
}
