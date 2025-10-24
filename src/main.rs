#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]
//#![deny()]

use matrix::Matrix;
use matrix::Vector;


fn main() {
    let mat = Matrix {
        data: vec![
            vec![1, 2, 3],
            vec![1, 2, 3]
        ]
    };
    println!("{}", mat);

    let vec = Vector {
        data: vec![1, 2, 3]
    };
    println!("{}", vec);
}
