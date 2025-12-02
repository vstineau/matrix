use crate::Numb;
use crate::Vector;

pub fn cross_product<K>(u: &Vector<K>, v: &Vector<K>) -> Vector<K>
where
    K: Numb,
{
    assert!(
        u.size() == 3 && v.size() == 3,
        "both vectors has to be vector of size 3"
    );
    let mut res = Vector::zero(3);
    res.data[0] = u.data[1] * v.data[2] - v.data[1] * u.data[2];
    res.data[1] = u.data[2] * v.data[0] - v.data[2] * u.data[0];
    res.data[2] = u.data[0] * v.data[1] - v.data[0] * u.data[1];
    res
}

#[cfg(test)]
mod test {
    use crate::cross_product::cross_product;
    use crate::Vector;

    #[test]
    fn test_cross_product() {
        let v1 = Vector::from([0, 0, 2]);
        let v2 = Vector::from([0, 2, 0]);
        let res = Vector::from([-4, 0, 0]);

        assert_eq!(cross_product(&v1, &v2), res);

        let v1 = Vector::from([1, 2, 3]);
        let v2 = Vector::from([4, 5, 6]);
        let res = Vector::from([-3, 6, -3]);

        assert_eq!(cross_product(&v1, &v2), res);

        let v1 = Vector::from([1, 0, 0]);
        let v2 = Vector::from([0, 1, 0]);
        let res = Vector::from([0, 0, 1]);

        assert_eq!(cross_product(&v1, &v2), res);
    }
}
