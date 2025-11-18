use crate::Vector;
use crate::Numb;


pub fn angle_cos<K>(u: &Vector::<K>, v: &Vector::<K>) -> f32 
where K : Numb,
{
    let dot_product = u.dot(v.clone());
    let magnitude_u  = u.norm();
    let magnitude_v  = v.norm();
    println!("d = {}  u = {} v = {}", dot_product, magnitude_u, magnitude_v);

    let result  = dot_product.to_f32() / (magnitude_u * magnitude_v);
    result
}
