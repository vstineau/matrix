use crate::Numb;

//if t = 0 lerp = u
//if t = 1 lerp = v
//if t = 0.5 lerp return value at the exact middle in between v and u
// else lerp  =  u + t * (v - u)
//pub fn lerp<V>(u: V, v: V, t: f32) -> V {
//    assert!((0.0..1.).contains(&t), "t must be in range [0:1]");
//
//    match t {
//        0. => u,
//        1. => v,
//        0.5 => todo!(),
//        _ => u + (t * (v - u)),
//    }
//}
