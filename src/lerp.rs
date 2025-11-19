use std::ops::{AddAssign, MulAssign, SubAssign};

//if t = 0 lerp = u
//if t = 1 lerp = v
//if t = 0.5 lerp return value at the exact middle in between v and u
// else lerp  =  u + t * (v - u)
pub fn lerp<V>(u: V, v: V, t: f32) -> V
where
    V: Clone + AddAssign + SubAssign + MulAssign<f32>,
{
    assert!((0.0..=1.0).contains(&t), "t must be in range [0:1]");
    let mut u1 = u.clone();
    let mut v1 = v.clone();
    v1 -= u;
    v1 *= t;
    u1 += v1;
    u1
}

#[cfg(test)]
mod tests {
    use super::lerp;
    use crate::{Matrix, Vector};

    #[test]
    fn test_lerp_0() {
        let m = lerp(
            Matrix::from([[2., 2.], [2., 2.]]),
            Matrix::from([[1., 1.], [1., 1.]]),
            0.,
        );
        let res_m = Matrix::from([[2., 2.], [2., 2.]]);
        assert_eq!(m, res_m);

        let v = lerp(
            Vector::from([1., 1., 1., 1.]),
            Vector::from([2., 2., 2., 2.]),
            0.,
        );
        let res_v = Vector::from([1., 1., 1., 1.]);
        assert_eq!(v, res_v);

        let f = lerp(1.5, 2.6, 0.);
        let res_f = 1.5;
        assert_eq!(f, res_f);
    }

    #[test]
    fn test_lerp_1() {
        let m = lerp(
            Matrix::from([[2., 2.], [2., 2.]]),
            Matrix::from([[1., 1.], [1., 1.]]),
            1.,
        );
        let res_m = Matrix::from([[1., 1.], [1., 1.]]);
        assert_eq!(m, res_m);

        let v = lerp(
            Vector::from([1., 1., 1., 1.]),
            Vector::from([2., 2., 2., 2.]),
            1.,
        );
        let res_v = Vector::from([2., 2., 2., 2.]);
        assert_eq!(v, res_v);

        let f = lerp(1.5, 2.6, 1.);
        let res_f = 2.6;
        assert_eq!(f, res_f);
    }

    #[test]
    fn test_lerp_2() {
        let m = lerp(
            Matrix::from([[2., 1.], [3., 4.]]),
            Matrix::from([[20., 10.], [30., 40.]]),
            0.5,
        );
        let res_m = Matrix::from([[11., 5.5], [16.5, 22.]]);
        assert_eq!(m, res_m);

        let v = lerp(
            Vector::from([1., 1., 1., 1.]),
            Vector::from([2., 2., 2., 2.]),
            1.,
        );
        let res_v = Vector::from([2., 2., 2., 2.]);
        assert_eq!(v, res_v);

        let f = lerp(1., 2., 0.5);
        let res_f = 1.5;
        assert_eq!(f, res_f);
    }
}
