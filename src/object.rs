use glam::Vec4Swizzles;

pub struct Camera {
    pub eye: glam::Vec3,
    pub forward: glam::Vec3,
    pub up: glam::Vec3,
    pub fov_y: f32,
    pub aspect: f32,
    pub z_near: f32,
    pub z_far: f32,

    pub rot_h: f32,
    pub rot_v: f32,
}

impl Camera {
    pub fn rotate(&mut self) {
        let c_v = self.rot_v.cos();
        self.forward = glam::Vec3::new(self.rot_h.sin() * c_v, self.rot_v.sin(), self.rot_h.cos() * c_v );
    }
    
    pub fn view(&self) -> glam::Mat4 {
        glam::Mat4::look_to_lh(self.eye, self.forward, self.up)
    }

    pub fn projection(&self) -> glam::Mat4 {
        glam::Mat4::perspective_lh(self.fov_y, self.aspect, self.z_near, self.z_far)
    }
    }
    
#[derive(Copy, Clone)]
pub struct Vertex {
    pub pos: glam::Vec4,
    // pub normal: glam::Vec3,
    pub color: glam::Vec3,
    // pub uv: glam::Vec2,
}

#[derive(Clone)]
pub struct Object3D {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<usize>,

    pub position: glam::Vec3,
    pub rotation: glam::Quat,
    pub scale: glam::Vec3,
}

impl Object3D {
    pub fn model_matrix(&self) -> glam::Mat4 {
        glam::Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
    //types to add: sphere, aabb, obb?
    pub fn bounding_sphere(&self) -> (glam::Vec3, f32) {
        let mut center = glam::Vec3::ZERO;
        for vertex in &self.vertices {
            center += vertex.pos.xyz();
        }
        center /= self.vertices.len() as f32;
        let mut radius = 0.0f32;
        for vertex in &self.vertices {
            radius = radius.max(center.distance(vertex.pos.xyz()));
        }
        (center, radius)
    }
}