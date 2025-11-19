use crate::Numb;
use crate::Vector;

// if result 1 the vecor have the same direction
// if result -1 the vecor have the opposite direction
// if result 0 the vecor are orthonormal
pub fn angle_cos<K>(u: &Vector<K>, v: &Vector<K>) -> f32
where
    K: Numb,
{
    let dot_product = u.dot(v);
    let magnitude_u = u.norm();
    let magnitude_v = v.norm();
    assert!(
        (magnitude_v != 0. && magnitude_u != 0.),
        "cant proccess division by 0"
    );
    let mut result = dot_product.to_f32() / (magnitude_u * magnitude_v);
    if result > 1. || result < -1. {
        result = result.trunc();
    }
    result
}

#[cfg(test)]
mod test {
    use crate::{cosine::angle_cos, Vector};

    #[test]
    fn test_angle_cos() {
        let v1 = Vector::from([1, 1]);
        let v2 = Vector::from([2, 2]);

        assert_eq!(angle_cos(&v1, &v2), 1.);
        let v1 = Vector::from([1, 0]);
        let v2 = Vector::from([0, 1]);

        assert_eq!(angle_cos(&v1, &v2), 0.);
        let v1 = Vector::from([1, 1]);
        let v2 = Vector::from([-2, -2]);

        assert_eq!(angle_cos(&v1, &v2), -1.);
    }
}
