#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

use matrix::Matrix;
use matrix::Vector;


fn main() {
    let mat = Matrix {
        data: vec![
            vec![1, 2, 3],
            vec![1, 2, 3],
            vec![1, 2, 3]
        ]
    };
    println!("{}", mat);
    println!("{}", mat.is_square());
    println!("{:?}", mat.shape());

    let mut vec = Vector {
        data: vec![1, 2, 3]
    };
    let vec1 = Vector {
        data: vec![1, 2, 3]
    };
    let vec2 = Vector {
        data: vec![1, 2, 3]
    };
    let vec4 = Vector {
        data: vec![2, 3, 4]
    };
    println!("{}", vec);
    println!("{}", vec.size());
    vec.add(&vec1);
    println!("{}", vec);
    let vec3 = vec + vec1;
    println!("{}", vec3);
    let vec5 = vec2 - vec4;
    println!("{}", vec5);
}
