use glam::*;
use crate::object::{Object3D, Vertex};

pub fn sphere(radius: f32, position: Vec3, scale: Vec3, color: Vec3, stacks: usize, slices: usize) -> Object3D {
    //not my code!
    let mut vertices = Vec::with_capacity((stacks + 1) * (slices + 1));
    let mut indices  = Vec::with_capacity(stacks * slices * 6);

    for i in 0..=stacks {
        let theta = std::f32::consts::PI * (i as f32 / stacks as f32);
        let y= radius * (theta.cos());
        let r= radius * (theta.sin());

        for j in 0..=slices {
            let phi = 2.0 * std::f32::consts::PI * (j as f32 / slices as f32);
            let x= r * phi.cos();
            let z= r * phi.sin();

            vertices.push(Vertex {
                pos: Vec4::new(x, y, z, 1.0),
                color,
            });
        }
    }

    let row_len = slices + 1;
    for i in 0..stacks {
        for j in 0..slices {
            let a = i * row_len + j;
            let b = (i + 1) * row_len + j;
            let c = a + 1;
            let d = b + 1;

            indices.push(a);
            indices.push(b);
            indices.push(c);

            indices.push(b);
            indices.push(d);
            indices.push(c);
        }
    }
    Object3D {
        vertices,
        indices,
        position,
        rotation: Quat::IDENTITY,
        scale,
    }
}