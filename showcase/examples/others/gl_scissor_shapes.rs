/*******************************************************************************************
 *
 *   raylib [others] example - scissor shapes
 *
 *   Example complexity rating: [★★★☆] 3/4
 *
 *   Example originally created with raylib 6.0
 *
 *   Example contributed by David Buzatto (@davidbuzatto) and reviewed by Ramon Santamaria (@raysan5)
 *
 *   Example licensed under an unmodified zlib/libpng license, which is an OSI-certified,
 *   BSD-like license that allows static linking with closed source software
 *
 *   Copyright (c) 2026 David Buzatto (@davidbuzatto)
 *
 ********************************************************************************************/

use raylib::ffi;
use raylib::prelude::*;
use raylib_showcase::SourceViewer;

// BeginScissorMode() only clips to an axis-aligned rectangle, since it maps
// directly to glScissor. Clipping to an arbitrary shape (the same idea as
// Graphics2D.setClip(Shape) in Java2D) needs the stencil buffer instead:
// the clip shape is rasterized into the stencil buffer first, then further
// draws are only let through where the stencil was written.
//
// rlgl has no stencil wrapper (see raysan5/raylib discussion #2964), so this
// example calls the handful of OpenGL 1.0 stencil functions directly - they
// don't need glad/extension loading, same as glScissor doesn't.
// idiomatic: raylib-sys does not bind <GL/gl.h>, so the few GL 1.0 symbols are declared
// here and linked against the platform GL library, as in raylib_opengl_interop. On
// emscripten no link directive is needed: the WebGL library provides these symbols.
const GL_STENCIL_BUFFER_BIT: u32 = 0x0000_0400;
const GL_STENCIL_TEST: u32 = 0x0B90;
const GL_ALWAYS: u32 = 0x0207;
const GL_EQUAL: u32 = 0x0202;
const GL_KEEP: u32 = 0x1E00;
const GL_REPLACE: u32 = 0x1E01;

#[cfg_attr(windows, link(name = "opengl32"))]
#[cfg_attr(
    all(
        unix,
        not(target_os = "macos"),
        not(target_os = "android"),
        not(target_os = "emscripten")
    ),
    link(name = "GL")
)]
#[cfg_attr(target_os = "macos", link(name = "OpenGL", kind = "framework"))]
unsafe extern "system" {
    fn glClear(mask: u32);
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glStencilMask(mask: u32);
    fn glStencilFunc(func: u32, reference: i32, mask: u32);
    fn glStencilOp(sfail: u32, dpfail: u32, dppass: u32);
}

// mask is a callback instead of a fixed shape, so the clip region can be any
// combination of Draw* calls (circle, polygon, text, several shapes together)
// idiomatic: the C `void *userData` becomes a typed `&T`, and the draw handle is passed in
type ScissorMaskDrawFunc<T> = fn(&mut RaylibDrawHandle<'_>, &T);

fn begin_scissor_mode_shape<T>(
    d: &mut RaylibDrawHandle<'_>,
    mask: ScissorMaskDrawFunc<T>,
    user_data: &T,
) {
    // SAFETY: GL 1.0 state calls with valid enum args on raylib's current GL context; the
    // `&mut RaylibDrawHandle` proves the window is open and a frame is active, and the rlgl
    // batch is flushed before and after the stencil state changes.
    unsafe {
        ffi::rlDrawRenderBatchActive(); // Flush before touching stencil state
        glClear(GL_STENCIL_BUFFER_BIT);
        glEnable(GL_STENCIL_TEST);
        glStencilMask(0xFF);

        // Pass 1: rasterize the mask into the stencil buffer only, no color write
        ffi::rlColorMask(false, false, false, false);
        glStencilFunc(GL_ALWAYS, 1, 0xFF);
        glStencilOp(GL_REPLACE, GL_REPLACE, GL_REPLACE);
        mask(d, user_data);
        ffi::rlDrawRenderBatchActive(); // Flush the mask draw

        // Pass 2: subsequent draws only survive where the stencil was written
        ffi::rlColorMask(true, true, true, true);
        glStencilFunc(GL_EQUAL, 1, 0xFF);
        glStencilOp(GL_KEEP, GL_KEEP, GL_KEEP);
    }
}

// idiomatic: takes the draw handle only as proof that a frame is active
fn end_scissor_mode_shape(_d: &mut RaylibDrawHandle<'_>) {
    // SAFETY: same contract as begin_scissor_mode_shape: flush the rlgl batch, then a GL 1.0
    // state call with a valid enum on raylib's current GL context during an active frame.
    unsafe {
        ffi::rlDrawRenderBatchActive();
        glDisable(GL_STENCIL_TEST);
    }
}

// Two example mask shapes, drawn in WHITE (the color is irrelevant here,
// only the stencil write from pass 1 matters)
struct CircleMask {
    center: Vector2,
    radius: f32,
}
fn draw_circle_mask(d: &mut RaylibDrawHandle<'_>, m: &CircleMask) {
    d.draw_circle_v(m.center, m.radius, Color::WHITE);
}

struct PolyMask {
    center: Vector2,
    radius: f32,
    sides: i32,
}
fn draw_poly_mask(d: &mut RaylibDrawHandle<'_>, m: &PolyMask) {
    d.draw_poly(m.center, m.sides, m.radius, 0.0, Color::WHITE);
}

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
        .title("raylib [others] example - scissor shapes")
        .build();

    let mut circle_center = Vector2::new(
        screen_width as f32 / 2.0 - 120.0,
        screen_height as f32 / 2.0,
    );
    let hex_center = Vector2::new(
        screen_width as f32 / 2.0 + 120.0,
        screen_height as f32 / 2.0,
    );
    let mask_radius = 100.0;

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        circle_center.y = screen_height as f32 / 2.0 + (rl.get_time() as f32).sin() * 40.0;
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        // Circle-shaped clip: the full-screen rectangle only shows inside the circle
        let circle_mask = CircleMask {
            center: circle_center,
            radius: mask_radius,
        };
        begin_scissor_mode_shape(&mut d, draw_circle_mask, &circle_mask);
        d.draw_rectangle(0, 0, screen_width, screen_height, Color::BLUE);
        end_scissor_mode_shape(&mut d);

        // Hexagon-shaped clip: same mechanism, a different mask shape
        let hex_mask = PolyMask {
            center: hex_center,
            radius: mask_radius,
            sides: 6,
        };
        begin_scissor_mode_shape(&mut d, draw_poly_mask, &hex_mask);
        d.draw_rectangle(0, 0, screen_width, screen_height, Color::ORANGE);
        end_scissor_mode_shape(&mut d);

        d.draw_text(
            "BeginScissorMode() only clips to a rectangle (glScissor)",
            10,
            10,
            10,
            Color::DARKGRAY,
        );
        d.draw_text(
            "This clips to arbitrary shapes instead, using the stencil buffer",
            10,
            25,
            10,
            Color::DARKGRAY,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
