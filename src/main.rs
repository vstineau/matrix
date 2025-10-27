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

    let vec = Vector {
        data: vec![1, 2, 3]
    };
    let vec1 = Vector {
        data: vec![1, 2, 3]
    };
    println!("{}", vec);
    println!("{}", vec.size());
    vec::add(vec1);
    println!("{}", vec.size());
}
