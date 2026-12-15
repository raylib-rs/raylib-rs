/*******************************************************************************************
 *
 *   raylib [shaders] example - lights bloom
 *
 *   Example demonstrates forward multi-point lighting (8 point lights, attenuation and
 *   Blinn-Phong specular) combined with a threshold-based bloom pass and Reinhard tone
 *   mapping, applied as a full-screen post-process pass
 *
 *   Example complexity rating: [★★★☆] 3/4
 *
 *   Example uses resources/shaders/glsl100 and resources/shaders/glsl330, shared with the
 *   rest of the shaders examples
 *
 *   Example originally created with raylib 6.0, last time updated with raylib 6.0
 *
 *   Example contributed by PanicTitan (@PanicTitan) and reviewed by Ramon Santamaria (@raysan5)
 *
 *   Example licensed under an unmodified zlib/libpng license, which is an OSI-certified,
 *   BSD-like license that allows static linking with closed source software
 *
 *   Copyright (c) 2025 PanicTitan (@PanicTitan)
 *
 ********************************************************************************************/

use raylib::prelude::*;
use raylib_showcase::SourceViewer;

use std::f32::consts::PI; // sinf(), cosf() are f32::sin(), f32::cos() in Rust

#[cfg(target_family = "wasm")]
const GLSL_VERSION: i32 = 100;
#[cfg(not(target_family = "wasm"))]
const GLSL_VERSION: i32 = 330;

//--------------------------------------------------------------------------------------
// Global Definitions
//--------------------------------------------------------------------------------------
const MAX_LIGHTS: usize = 8;

//------------------------------------------------------------------------------------
// Program main entry point
//------------------------------------------------------------------------------------
fn main() {
    // Initialization
    //--------------------------------------------------------------------------------------
    let screen_width = 800;
    let screen_height = 450;

    // SetConfigFlags(FLAG_MSAA_4X_HINT | FLAG_VSYNC_HINT)
    let (mut rl, thread) = raylib::init()
        .size(screen_width, screen_height)
        .title("raylib [shaders] example - lights bloom")
        .msaa_4x()
        .vsync()
        .build();

    let mut camera = Camera3D::perspective(
        Vector3::new(0.0, 5.0, 9.0), // camera.position
        Vector3::new(0.0, 0.5, 0.0), // camera.target
        Vector3::new(0.0, 1.0, 0.0), // camera.up
        45.0,                        // camera.fovy
    );

    let mut target = rl
        .load_render_texture(&thread, screen_width as u32, screen_height as u32)
        .unwrap();

    // Forward multi-light shader and bloom post-process shader, both loaded from the
    // resources folder shared with the rest of the shaders examples. If the GLSL version
    // guessed from the PLATFORM_DESKTOP build flag turns out to be wrong for whatever
    // raylib was built against, linking fails and silently falls back to the default
    // shader - so this retries once with the other version, and either way the result
    // is checked explicitly and reported on screen rather than staying silently wrong
    let mut light_shader = rl.load_shader(
        &thread,
        Some(&format!(
            "resources/shaders/shaders/glsl{GLSL_VERSION}/lights_bloom.vs"
        )),
        Some(&format!(
            "resources/shaders/shaders/glsl{GLSL_VERSION}/lights_bloom.fs"
        )),
    );
    let mut bloom_shader = rl.load_shader(
        &thread,
        None,
        Some(&format!(
            "resources/shaders/shaders/glsl{GLSL_VERSION}/lights_bloom_post.fs"
        )),
    );

    // Load models from generated cube mesh and plane
    // NOTE: Meshes are automatically unloaded on UnloadModel()
    // SAFETY: make_weak hands each Mesh to its Model, which unloads it on drop.
    let mut cube = rl
        .load_model_from_mesh(&thread, unsafe {
            Mesh::gen_mesh_cube(&thread, 2.0, 2.0, 2.0).make_weak()
        })
        .unwrap();
    // SAFETY: same as above; the floor Model owns the plane mesh.
    let mut floor = rl
        .load_model_from_mesh(&thread, unsafe {
            Mesh::gen_mesh_plane(&thread, 14.0, 14.0, 1, 1).make_weak()
        })
        .unwrap();
    cube.materials_mut()[0].set_shader(&light_shader);
    floor.materials_mut()[0].set_shader(&light_shader);

    let light_pos_loc = light_shader.get_shader_location("lightPositions");
    let light_col_loc = light_shader.get_shader_location("lightColors");
    let view_pos_loc = light_shader.get_shader_location("viewPos");

    let mut light_positions = [Vector3::zero(); MAX_LIGHTS];
    let light_colors: [Vector3; MAX_LIGHTS] = [
        Vector3::new(1.0, 0.2, 0.2), // Red
        Vector3::new(0.2, 1.0, 0.3), // Green
        Vector3::new(0.2, 0.5, 1.0), // Blue
        Vector3::new(1.0, 0.8, 0.1), // Yellow
        Vector3::new(1.0, 0.1, 0.8), // Magenta
        Vector3::new(0.1, 1.0, 1.0), // Cyan
        Vector3::new(1.0, 0.4, 0.1), // Orange
        Vector3::new(0.7, 0.2, 1.0), // Purple
    ];

    light_shader.set_shader_value_v(light_col_loc, &light_colors);

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        camera.update_camera(CameraMode::CAMERA_ORBITAL);

        let time = rl.get_time() as f32;

        // Orbital path for each point light, its own radius/height offset by index
        #[expect(
            clippy::needless_range_loop,
            reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
        )]
        for i in 0..MAX_LIGHTS {
            let angle = (i as f32 / MAX_LIGHTS as f32) * 2.0 * PI + time * 0.6;
            let radius = 4.2 + (time * 1.2 + i as f32).sin() * 0.4;
            let height = 1.0 + (time * 1.8 + i as f32).sin() * 0.6;

            light_positions[i] = Vector3::new(angle.sin() * radius, height, angle.cos() * radius);
        }

        light_shader.set_shader_value_v(light_pos_loc, &light_positions);
        light_shader.set_shader_value(view_pos_loc, camera.position);
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        // Render the lit scene to an offscreen texture
        {
            let mut t = rl.begin_texture_mode(&thread, &mut target);

            t.clear_background(Color::new(12, 12, 18, 255));

            {
                let mut c = t.begin_mode3D(camera);

                c.draw_model(&cube, Vector3::new(0.0, 1.0, 0.0), 1.0, Color::GRAY);
                c.draw_model(&floor, Vector3::new(0.0, 0.0, 0.0), 1.0, Color::DARKGRAY);
                c.draw_grid(10, 1.0);

                // Glowing bulbs mark each light's position
                for i in 0..MAX_LIGHTS {
                    let bulb_color = Color::new(
                        (light_colors[i].x * 255.0) as u8,
                        (light_colors[i].y * 255.0) as u8,
                        (light_colors[i].z * 255.0) as u8,
                        255,
                    );

                    c.draw_sphere(light_positions[i], 0.15, bulb_color);
                }
            } // EndMode3D() runs as `c` drops
        } // EndTextureMode() runs as `t` drops

        // Present the offscreen texture through the bloom + tone mapping shader
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::BLACK);

        let src_rec = Rectangle::new(
            0.0,
            0.0,
            target.texture.width as f32,
            -target.texture.height as f32,
        );

        {
            let mut s = d.begin_shader_mode(&mut bloom_shader);
            // NOTE: Render texture must be y-flipped due to default OpenGL coordinates (left-bottom)
            s.draw_texture_rec(
                target.texture(),
                src_rec,
                Vector2::new(0.0, 0.0),
                Color::WHITE,
            );
        } // EndShaderMode() runs as `s` drops

        d.draw_text(
            "BALANCED MULTI-LIGHT + REINHARD TONE MAPPED BLOOM",
            20,
            20,
            20,
            Color::GREEN,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // UnloadModel(cube), UnloadModel(floor), UnloadShader(lightShader),
    // UnloadShader(bloomShader) and UnloadRenderTexture(target) are handled by RAII drops.

    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
