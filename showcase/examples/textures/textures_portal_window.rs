/*******************************************************************************************
 *
 *   raylib [textures] example - portal window
 *
 *   Example demonstrates rendering a second scene to a texture and projecting it onto a
 *   quad to create the illusion of a portal window looking into another place. The second
 *   scene is rendered with an off-axis ("oblique frustum") projection matched to the
 *   viewer's actual position relative to the window, so the illusion holds up correctly
 *   as the player moves and looks around, rather than only looking right from one spot
 *
 *   Example complexity rating: [★★★★] 4/4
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

use raylib::ffi; // rlgl calls with no fitting safe wrapper (see the SAFETY notes below)
use std::f32::consts::PI;
use std::marker::PhantomData;

//------------------------------------------------------------------------------------
// Module Functions Declaration
//------------------------------------------------------------------------------------
// Begin portal mode 3D view
// NOTE: begin_portal_mode_3d() returns this guard; like RaylibMode3D, it allows 3D drawing
struct PortalMode3D<'a, T>(PhantomData<&'a mut T>);
impl<T> RaylibDraw for PortalMode3D<'_, T> {}
impl<T> RaylibDraw3D for PortalMode3D<'_, T> {}
// End portal 3D mode and returns to default 2D orthographic mode
// NOTE: EndPortalMode3D() runs when the guard drops (see its Drop impl below)

//------------------------------------------------------------------------------------
// Program main entry point
//------------------------------------------------------------------------------------
fn main() {
    // Initialization
    //--------------------------------------------------------------------------------------
    let screen_width = 800;
    let screen_height = 450;

    let (mut rl, thread) = raylib::init()
        .size(screen_width, screen_height)
        .title("raylib [textures] example - portal window")
        .build();

    // Camera to navigate the "real world" (Dimension A)
    let mut camera = Camera3D::perspective(
        Vector3::new(0.0, 2.5, 7.0), // camera.position
        Vector3::new(0.0, 1.8, 0.0), // camera.target
        Vector3::new(0.0, 1.0, 0.0), // camera.up
        45.0,                        // camera.fovy
    );

    // The archway opening, in Dimension A world space (used both to draw the frame and
    // as the window rectangle the oblique projection is built from)
    let arch_bottom_left = Vector3::new(-1.5, 0.0, 0.0);
    let arch_bottom_right = Vector3::new(1.5, 0.0, 0.0);
    let arch_top_left = Vector3::new(-1.5, 4.0, 0.0);

    // The archway sits at portalA and looks out onto portalB, far away in world space.
    // Every frame, Dimension B gets rendered to a texture using the same relative eye
    // and window position, shifted by the offset between the two portals
    let portal_a = Vector3::new(0.0, 0.0, 0.0);
    let portal_b = Vector3::new(0.0, 0.0, -60.0);
    let mut portal_view = rl.load_render_texture(&thread, 480, 640).unwrap();

    rl.disable_cursor(); // Lock cursor for first-person free camera controls
    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        camera.update_camera(CameraMode::CAMERA_FREE);
        let time = rl.get_time() as f32;

        // Eye and window corners, shifted into Dimension B so they match the player's
        // actual position and viewing angle relative to the archway
        let offset = portal_b - portal_a;
        let eye_in_b = camera.position + offset;
        let bl_in_b = arch_bottom_left + offset;
        let br_in_b = arch_bottom_right + offset;
        let tl_in_b = arch_top_left + offset;
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        // Render Dimension B into an offscreen texture, using an oblique projection so
        // its perspective lines up with the archway exactly as the real camera sees it
        {
            let mut t = rl.begin_texture_mode(&thread, &mut portal_view);

            t.clear_background(Color::new(10, 5, 20, 255));

            {
                let mut p =
                    begin_portal_mode_3d(&mut t, eye_in_b, bl_in_b, br_in_b, tl_in_b, 0.05, 100.0);

                p.draw_grid(30, 0.8);

                // Floating pulsing core sphere
                let core_pos = portal_b + Vector3::new(0.0, 2.0 + (time * 2.5).sin() * 0.4, -4.0);
                p.draw_sphere(core_pos, 1.2, Color::PURPLE);
                p.draw_sphere_wires(core_pos, 1.25, 16, 16, Color::MAGENTA);

                // Orbiting cubes
                for i in 0..4 {
                    let angle = time * 1.5 + i as f32 * (PI / 2.0);
                    let pos = portal_b
                        + Vector3::new(
                            angle.sin() * 2.5,
                            2.0 + (time * 3.0 + i as f32).cos() * 0.5,
                            -4.0 + angle.cos() * 2.5,
                        );

                    p.draw_cube(pos, 0.5, 0.5, 0.5, Color::LIME);
                    p.draw_cube_wires(pos, 0.52, 0.52, 0.52, Color::DARKGREEN);
                }
            } // EndPortalMode3D() runs as `p` drops
        } // EndTextureMode() runs as `t` drops

        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        {
            let mut c = d.begin_mode3D(camera);

            c.draw_grid(20, 1.0);

            // Side pillars
            c.draw_cube(Vector3::new(-3.5, 2.0, 0.0), 0.8, 4.0, 0.8, Color::DARKGRAY);
            c.draw_cube_wires(Vector3::new(-3.5, 2.0, 0.0), 0.8, 4.0, 0.8, Color::ORANGE);
            c.draw_cube(Vector3::new(3.5, 2.0, 0.0), 0.8, 4.0, 0.8, Color::DARKGRAY);
            c.draw_cube_wires(Vector3::new(3.5, 2.0, 0.0), 0.8, 4.0, 0.8, Color::ORANGE);

            // Golden archway frame and solid base
            c.draw_cube_wires(Vector3::new(0.0, 2.0, 0.0), 3.2, 4.2, 0.2, Color::GOLD);
            c.draw_cube(Vector3::new(0.0, 0.05, 0.0), 3.4, 0.1, 0.6, Color::MAROON);

            // Solid backing wall, only ever seen if looking at the archway from behind
            c.draw_cube(Vector3::new(0.0, 2.0, -0.05), 3.1, 4.1, 0.05, Color::MAROON);

            // The portal opening itself: a plain quad textured with the Dimension B
            // render, filling the archway exactly, so nothing "leaks" outside its shape
            // SAFETY: portal_view owns a live GPU texture id that outlives this frame.
            unsafe { ffi::rlSetTexture(portal_view.texture.id) };
            {
                let mut v = c.rl_begin(DrawMode::Quads);
                v.color4ub(Color::new(255, 255, 255, 255));
                v.normal3f(0.0, 0.0, 1.0);
                v.texcoord2f(0.0, 0.0);
                v.vertex3f(arch_bottom_left.x, arch_bottom_left.y, arch_bottom_left.z);
                v.texcoord2f(1.0, 0.0);
                v.vertex3f(
                    arch_bottom_right.x,
                    arch_bottom_right.y,
                    arch_bottom_right.z,
                );
                v.texcoord2f(1.0, 1.0);
                v.vertex3f(arch_bottom_right.x, 4.0, arch_bottom_right.z);
                v.texcoord2f(0.0, 1.0);
                v.vertex3f(arch_top_left.x, arch_top_left.y, arch_top_left.z);
            } // rlEnd() runs as `v` drops
            // SAFETY: id 0 resets to the default texture; pairs with the rlSetTexture above.
            unsafe { ffi::rlSetTexture(0) };
        }

        // HUD overlay
        d.draw_rectangle(15, 15, 520, 100, Color::BLACK.alpha(0.75));
        d.draw_rectangle_lines(15, 15, 520, 100, Color::GOLD);
        d.draw_text("PORTAL WINDOW", 28, 25, 20, Color::GOLD);
        d.draw_text(
            "Look through the golden arch into Dimension B",
            28,
            52,
            20,
            Color::RAYWHITE,
        );
        d.draw_text(
            "Controls: Mouse to look | WASD to move",
            28,
            80,
            20,
            Color::GRAY,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // UnloadRenderTexture(portalView) is handled by RAII drop of `portal_view`.

    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}

//----------------------------------------------------------------------------------
// Module Functions Definition
//----------------------------------------------------------------------------------

// Starts a 3D mode using an off-axis ("oblique frustum") projection, built directly from
// an eye point and 3 corners of a rectangular window, instead of a fovy centered straight
// ahead of the camera. This is the standard technique for rendering a scene as seen through
// a window that isn't necessarily faced head-on (also used for multi-monitor and VR
// rendering) - the key difference from a normal Camera3D is that the frustum is allowed
// to be asymmetric, so perspective lines through the window line up correctly from any
// eye position, instead of behaving like a flat image pasted onto the window
fn begin_portal_mode_3d<T: RaylibDraw>(
    d: &mut T,
    eye: Vector3,
    bottom_left: Vector3,
    bottom_right: Vector3,
    top_left: Vector3,
    near_plane: f32,
    far_plane: f32,
) -> PortalMode3D<'_, T> {
    let right = (bottom_right - bottom_left).normalize();
    let up = (top_left - bottom_left).normalize();
    let normal = right.cross(up).normalize();

    // Vectors from the eye to 3 corners of the window, used to project the window onto
    // the near plane and read off how far it extends left/right/bottom/top of the eye
    let to_bl = bottom_left - eye;
    let to_br = bottom_right - eye;
    let to_tl = top_left - eye;

    let mut dist = -to_bl.dot(normal);
    if dist < 0.01 {
        dist = 0.01; // Keep the eye from crossing the window plane
    }

    let scale = near_plane / dist;

    // SAFETY: flushes rlgl's internal render batch; valid inside an active drawing scope.
    unsafe { ffi::rlDrawRenderBatchActive() };

    d.rl_matrix_mode(MatrixMode::Projection);
    // SAFETY: pushes the projection matrix; the PortalMode3D Drop pops it.
    unsafe { ffi::rlPushMatrix() };
    d.rl_set_matrix_projection(Matrix::frustum(
        (right.dot(to_bl) * scale) as f64,
        (right.dot(to_br) * scale) as f64,
        (up.dot(to_bl) * scale) as f64,
        (up.dot(to_tl) * scale) as f64,
        near_plane as f64,
        far_plane as f64,
    ));

    // View orientation is fixed to the window's own plane (looking straight through it
    // along its normal), NOT aimed at any target - that's what the asymmetric frustum
    // above is for, and is what lets the eye move off to one side without distorting
    d.rl_matrix_mode(MatrixMode::ModelView);
    d.rl_load_identity();
    // NOTE: raw rlMultMatrixf(MatrixToFloat(...)): the safe rl_mult_matrixf() passes the
    // Matrix struct memory (m0, m4, m8, ...), which rlMultMatrixf() reads as the transpose
    // SAFETY: to_float_array() is raymath MatrixToFloatV(); its 16 floats outlive the call.
    unsafe {
        ffi::rlMultMatrixf(
            Matrix::look_at(eye, eye - normal, up)
                .to_float_array()
                .v
                .as_ptr(),
        )
    };

    d.rl_enable_depth_test();

    PortalMode3D(PhantomData)
}

// End portal 3D mode and returns to default 2D orthographic mode
// NOTE: Similar implementation to EndMode3D()
impl<T> Drop for PortalMode3D<'_, T> {
    fn drop(&mut self) {
        // SAFETY: flushes rlgl's internal render batch; valid inside an active drawing scope.
        unsafe { ffi::rlDrawRenderBatchActive() }; // Update and draw internal render batch

        self.rl_matrix_mode(MatrixMode::Projection); // Switch to projection matrix
        // SAFETY: pops the projection matrix that begin_portal_mode_3d() pushed.
        unsafe { ffi::rlPopMatrix() }; // Restore previous matrix (projection) from matrix stack

        self.rl_matrix_mode(MatrixMode::ModelView); // Switch back to modelview matrix
        self.rl_load_identity(); // Reset current matrix (modelview)

        self.rl_disable_depth_test(); // Disable DEPTH_TEST for 2D
    }
}
