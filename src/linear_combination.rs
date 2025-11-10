use crate::numb::Numb;
use crate::Vector;

pub fn linear_combination<K: Numb>(u: &[Vector<K>], coefs: &[K]) -> Vector<K> {
    assert_eq!(
        u.len(),
        coefs.len(),
        "vector list size and coef list size differ"
    );
    let mut result = Vector::zero(u[0].size());
    for (v, c) in u.iter().zip(coefs.iter()) {
        for (res, &a) in result.data.iter_mut().zip(v.data.iter()) {
            *res = K::fma(*c, a, *res);
        }
    }
    result
}

#[cfg(test)]
mod test {
    use super::linear_combination;
    use super::Vector;

    #[test]
    fn test_linear_combination() {
        let e1 = Vector::from([0, 1, 2]);
        let e2 = Vector::from([0, 1, 2]);
        let e3 = Vector::from([0, 1, 2]);
        let e4 = Vector::from([0, 1, 2]);
        let v1 = Vector::from([1., 1., 1., 1.]);
        let v2 = Vector::from([1., 1., 1., 1.]);
        let v3 = Vector::from([1., 1., 1., 1.]);
        let v4 = Vector::from([1., 1., 1., 1.]);

        let v_lc = linear_combination::<f32>(&[v1, v2, v3, v4], &[0.4, 1.5, 2., 5.2]);
        let e_lc = linear_combination::<i32>(&[e1, e2, e3, e4], &[3, 4, 5, 8]);
        let result_v = Vector::from([9.1, 9.1, 9.1, 9.1]);
        let result_e = Vector::from([0, 20, 40]);
        for i in 0..v_lc.size() {
            assert_eq!(result_v.data[i], v_lc.data[i]);
        }
        for i in 0..e_lc.size() {
            assert_eq!(result_e.data[i], e_lc.data[i]);
        }
    }
}
