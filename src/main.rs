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
