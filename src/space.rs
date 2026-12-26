use glam::Vec3;
use crate::object::Object3D;

const G: f32 = 6.6743e-11;
const G_AU_DAY: f32 = 1.4882e-34;
const AU: f32 = 149597870700.0;
pub struct SpaceObject<'a> {
    pub mass: f32,
    pub velocity: Vec3,
    pub model: &'a mut Object3D,
}

pub fn update_space_objects(space_objects: &mut [SpaceObject], dt: f32) {
    for i in 0..space_objects.len() {
        let (left, right) = space_objects.split_at_mut(i+1);
        
        let body1 = &mut left[i];
        
        for body2 in right.iter_mut() {
            let (dir, dist) = (body2.model.position - body1.model.position).normalize_and_length();
            let t_mul = dt * (G_AU_DAY / (dist * dist + f32::EPSILON)) * dir;
            body1.velocity += body2.mass * t_mul;
            body2.velocity -= body1.mass * t_mul;
        }
    }
    for obj in space_objects {
        let t_v = obj.velocity * dt;
        obj.model.position += t_v;
    }
}

