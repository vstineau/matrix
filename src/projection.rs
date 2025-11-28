use crate::Matrix;

//https://lappweb.in2p3.fr/~paubert/introductioncplusplus/7-0-6-1-0_3353.html
pub fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32> {

    let fov_rad = fov.to_radians();
    let t = (fov_rad / 2.).tan();
    let f = 1.0 / t;
    let mut mat_proj = Matrix::from([[0., 0., 0., 0.], [0., 0., 0., 0.], [0., 0., 0., 0.], [0., 0., 0., 0.]]);
    mat_proj.data[0][0] = f * ratio;
    mat_proj.data[1][1] = f;
    mat_proj.data[2][2] = (near + far) / (near - far);
    mat_proj.data[2][3] = (2. * near * far) / (near - far);
    mat_proj.data[3][2] = -1.;
    mat_proj
}
