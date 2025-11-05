use crate::Vector;
use crate::numb::Numb;


fn linear_combination<K:Numb>(u: &[Vector<K>], coefs: &[K]) -> Vector<K> {
    assert_eq!(u.len(), coefs.len(), "vector list size and coef list size differ");
    let mut v = Vector::zero();
    for (a, c) in u.iter().zip(coefs.iter())
    {
        v = a.scl(*c);
    }
    v
}

