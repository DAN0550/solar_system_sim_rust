#![windows_subsystem = "windows"]
mod object;
mod render;
mod shapemaker;
mod space;

use glam::{vec3, Vec3};
use crate::object::Camera;
use minifb::{Key, Window, WindowOptions};
use crate::render::render_object;
use crate::space::{update_space_objects, SpaceObject};

const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;
const FPS: usize = 120;
const TURN_SENS: f32 = 0.8 / FPS as f32;
const MOVE_SPEED: f32 = 1.0 / FPS as f32;
fn main() {

    let mut sun_model = shapemaker::sphere(
        // 4.65046726e-3,
        5.0*4.65e-2,
        vec3(-4.577E-03, -5.347E-03,1.598E-04),
        Vec3::ONE,
        glam::Vec3::new(0.95, 0.95, 0.0),
        16,
        32,
    );

    let mut sun = SpaceObject {
        mass: 1.98841e30,
        velocity: glam::vec3(7.285E-06, -1.968E-06, -1.296E-07),
        model: &mut sun_model
    };

    let mut mercury_model = shapemaker::sphere(
        // 1.6306382e-5,
        1.631e-2,
        vec3(-0.2087,0.249,0.03967),
        Vec3::ONE,
        glam::Vec3::new(0.8, 0.5, 0.0),
        16,
        32,
    );

    let mut mercury = SpaceObject {
        mass: 3.302e23,
        velocity: glam::vec3(-2.763E-02, -1.65E-02, 1.186E-03),
        model: &mut mercury_model
    };

    let mut venus_model = shapemaker::sphere(
        // 4.04540517e-5,
        4.045e-2,
        vec3(4.290E-01, -5.895E-01, -3.288E-02),
        Vec3::ONE,
        glam::Vec3::new(0.7, 0.6, 0.0),
        16,
        32,
    );

    let mut venus = SpaceObject {
        mass: 4.8685e24,
        velocity: glam::vec3(1.611E-02, 1.198E-02, -7.648E-04),
        model: &mut venus_model
    };

    let mut earth_model = shapemaker::sphere(
        // 4.25875e-5,
        4.259e-2,
        vec3(-2.142E-01, -9.985E-01,  2.225E-04),
        Vec3::ONE,
        glam::Vec3::new(0.0, 1.0, 0.0),
        16,
        32,
    );

    let mut earth = SpaceObject {
        mass: 5.97219e24,
        velocity: glam::vec3(1.656E-02, -3.616E-03,  2.931E-07),
        model: &mut earth_model
    };

    // let mut moon_model = shapemaker::sphere(
    //     // 1.16146707e-5,
    //     0.2*1.161e-2,
    //     vec3(-2.1589E-01, -1.0, 2.019E-05),
    //     Vec3::ONE,
    //     glam::Vec3::new(0.77, 0.77, 0.77),
    //     16,
    //     32,
    // );
    // 
    // let mut moon = SpaceObject {
    //     mass: 7.349e22,
    //     velocity: glam::vec3(1.701E-02,  -3.952E-03,  -2.427E-05),
    //     model: &mut moon_model
    // };
    
    let mut mars_model = shapemaker::sphere(
        // 2.26541e-5,
        2.265e-2,
        vec3(-1.656, 1.017E-2,  4.099E-2),
        Vec3::ONE,
        glam::Vec3::new(1.0, 0.0, 0.0),
        16,
        32,
    );

    let mut mars = SpaceObject {
        mass: 6.4171e23,
        velocity: glam::vec3(3.98E-4, -1.28E-2,  -2.779E-4),
        model: &mut mars_model
    };

    let mut jupiter_model = shapemaker::sphere(
        // 4.6732617e-4,
        4.6732617e-2,
        vec3(-1.558E-01,  5.13, -1.779E-02),
        Vec3::ONE,
        glam::Vec3::new(0.7, 0.4, 0.0),
        16,
        32,
    );

    let mut jupiter = SpaceObject {
        mass: 18.9819e26,
        velocity: glam::vec3(-7.63E-03,  1.301E-04,  1.702E-04),
        model: &mut jupiter_model
    };










    let mut window = Window::new(
        "| MOVE: WASD | UP: E | DOWN: Q | ROTATE: IJKL | NUM_1: PAUSE | NUM_2: 1 Day/s | NUM_3: 30 Days/s | NUM_4: 365 Days/s | NUM_5: 3650 Days/s | NUM_6: 36500 Days/s |",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
        .unwrap_or_else(|e| {
            panic!("{}", e);
        });

    let mut frame_buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    let mut z_buffer: Vec<f32> = vec![f32::INFINITY; WIDTH * HEIGHT];
    
    let mut dt = 0.0f32;
    



    let mut space_objs = [sun, mercury, venus, earth, mars, jupiter];
    update_space_objects(space_objs.as_mut(), 0.0);
    
    let mut camera = Camera {
        eye: glam::Vec3::new(0.0, 0.0, -3.0),
        forward: glam::Vec3::new(0.0, 0.0, 1.0),
        up: glam::Vec3::Y,
        fov_y: 80f32.to_radians(),
        aspect: WIDTH as f32 / HEIGHT as f32,
        z_near: 0.1,
        z_far: 100.0,
        rot_h: 0.0,
        rot_v: 0.0,
    };
    let mut view_mat = camera.view();
    let proj_mat = camera.projection();
    let mut vp_mat = proj_mat * view_mat;

    window.set_target_fps(FPS);

    while window.is_open() && !window.is_key_down(Key::Escape) {

        if !window.get_keys().is_empty() {
            let mut move_x = 0.0f32;
            let mut move_y = 0.0f32;
            let mut move_z = 0.0f32;
            let mut cam_rotated = false;
            window.get_keys().iter().for_each(|key|
                match key {
                    Key::W => move_z += MOVE_SPEED,
                    Key::A => move_x += MOVE_SPEED,
                    Key::S => move_z -= MOVE_SPEED,
                    Key::D => move_x -= MOVE_SPEED,
                    Key::Q => move_y += MOVE_SPEED,
                    Key::E => move_y -= MOVE_SPEED,
                    Key::I => { camera.rot_v -= TURN_SENS; cam_rotated = true; },
                    Key::K => { camera.rot_v += TURN_SENS; cam_rotated = true; },
                    Key::J => { camera.rot_h -= TURN_SENS; cam_rotated = true; },
                    Key::L => { camera.rot_h += TURN_SENS; cam_rotated = true; },
                    Key::Key1 => dt = 0.0,
                    Key::Key2 => dt = 1.0/FPS as f32,
                    Key::Key3 => dt = 30.0/FPS as f32,
                    Key::Key4 => dt = 365.25/FPS as f32,
                    Key::Key5 => dt = 3652.5/FPS as f32,
                    Key::Key6 => dt = 36525.0/FPS as f32,
                    Key::Key7 => dt = 365250.0/FPS as f32,
                    Key::Key8 => dt = 3652500.0/FPS as f32,
                    Key::Key9 => dt = 36525000.0/FPS as f32,
                    _ => (),
                }
            );
            if cam_rotated { camera.rotate(); }
            let cam_moved = move_x != 0.0 || move_y != 0.0 || move_z != 0.0;
            if cam_moved {
                camera.eye +=
                    move_x * camera.forward.cross(camera.up).normalize()
                    + move_y * camera.up
                    + move_z * camera.forward.with_y(0.0).normalize();
            }
            if cam_rotated || cam_moved {
                view_mat = camera.view();
                vp_mat = proj_mat * view_mat;

            }
        }
        frame_buffer.fill(0);

        update_space_objects(space_objs.as_mut(), dt);
        
        z_buffer.fill(f32::INFINITY);
        for space_obj in space_objs.iter() {
            render_object(
                space_obj.model,
                vp_mat,
                &mut frame_buffer,
                &mut z_buffer,
            );
        }
        
        
        
        
        
        
        window
            .update_with_buffer(&frame_buffer, WIDTH, HEIGHT)
            .unwrap();
        }

}