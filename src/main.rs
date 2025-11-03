#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

use matrix::Matrix;
use matrix::Vector;

//fn main() {
//    let mut u = Vector::from([2., 3.]);
//    let v = Vector::from([5., 7.]);
//    u.add(&v);
//    println!("{}", u);
//    // [7.0]
//    // [10.0]
//    let mut u = Vector::from([2., 3.]);
//    let v = Vector::from([5., 7.]);
//    u.sub(&v);
//    println!("{}", u);
//    // [-3.0]
//    // [-4.0]
//    let mut u = Vector::from([2., 3.]);
//    u.scl(2.);
//    println!("{}", u);
//    // [4.0]
//    // [6.0]
//    let mut u = Matrix::from([
//    1., 2.
//    3., 4.
//    ]);
//    let v = Matrix::from([
//    7., 4.
//    -2., 2.
//    ]);
//    u.add(v);
//    println!("{}", u);
//    // [8.0, 6.0]
//    // [1.0, 6.0]
//    let mut u = Matrix::from([
//    1., 2.
//    3., 4.
//    ]);
//    let v = Matrix::from([
//    7., 4.
//    -2., 2.
//    ]);
//    u.sub(v);
//    println!("{}", u);
//    // [-6.0, -2.0]
//    // [5.0, 2.0]
//    let mut u = Matrix::from([
//    1., 2.
//    3., 4.
//    ]);
//    u.scl(2.);
//    println!("{}", u);
//    // [2.0, 4.0]
//    // [6.0, 8.0]
//}

//fn main() {
//    let mat = Matrix {
//        data: vec![
//            vec![1, 2, 3],
//            vec![1, 2, 3],
//            vec![1, 2, 3]
//        ]
//    };
//    println!("{}", mat);
//    println!("{}", mat.is_square());
//    println!("{:?}", mat.shape());
//
//    let mut vec = Vector {
//        data: vec![1, 2, 3]
//    };
//    let vec1 = Vector {
//        data: vec![1, 2, 3]
//    };
//    let vec2 = Vector {
//        data: vec![1, 2, 3]
//    };
//    let vec4 = Vector {
//        data: vec![2, 3, 4]
//    };
//    println!("{}", vec);
//    println!("{}", vec.size());
//    vec.add(&vec1);
//    println!("{}", vec);
//    let vec3 = vec + vec1;
//    println!("{}", vec3);
//    let vec5 = vec2 - vec4;
//    println!("{}", vec5);
//}
