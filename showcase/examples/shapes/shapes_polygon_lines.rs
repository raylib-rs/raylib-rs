/*******************************************************************************************
 *
 *   raylib [shapes] example - polygon lines
 *
 *   Example complexity rating: [★★☆☆] 2/4
 *
 *   Example originally created with raylib 6.1, last time updated with raylib 6.1
 *
 *   Example contributed by Matthew Roush (@MatthewRoush) and reviewed by Ramon Santamaria (@raysan5)
 *
 *   Example licensed under an unmodified zlib/libpng license, which is an OSI-certified,
 *   BSD-like license that allows static linking with closed source software
 *
 *   Copyright (c) 2026 Matthew Roush (@MatthewRoush)
 *
 ********************************************************************************************/

use raylib::prelude::*;
use raylib_showcase::SourceViewer;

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
        .title("raylib [shapes] example - polygon lines")
        .build();

    let mut thick: i32 = 2;
    let mut rotation: f32 = 0.0;

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        if rl.is_key_pressed(KeyboardKey::KEY_UP) {
            thick += 1;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_DOWN) {
            thick -= 1;
        }

        thick = thick.clamp(1, 60); // idiomatic: clamp() replaces the nested C ternary

        rotation += (360.0 / 10.0) * rl.get_frame_time();
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        d.draw_text(&format!("thick = {}", thick), 10, 280, 20, Color::LIME);

        // The square and circle outlines in the top left should match
        // The fist pair of outlines are drawn using `DrawRectangleLinesEx()` and `DrawCircleLinesEx()`
        // The second pair are drawn using `DrawPolyLinesEx()` with parameters that should visually match the first pair

        d.draw_text("These should look identical!", 10, 10, 20, Color::MAROON);

        // Outline pair 1
        d.draw_rectangle(10, 40, 50, 50, Color::LIGHTGRAY);
        d.draw_rectangle_lines_ex(
            Rectangle::new(10.0, 40.0, 50.0, 50.0),
            thick as f32,
            Color::RED,
        );

        d.draw_circle(95, 65, 25.0, Color::LIGHTGRAY);
        d.draw_circle_lines_ex(Vector2::new(95.0, 65.0), 25.0, thick as f32, Color::RED);

        d.draw_text(
            "DrawRectangleLinesEx() and DrawCircleLinesEx()",
            130,
            60,
            10,
            Color::BLACK,
        );

        // Outline pair 2
        d.draw_poly(Vector2::new(35.0, 125.0), 4, 35.355, 45.0, Color::LIGHTGRAY);
        d.draw_poly_lines_ex(
            Vector2::new(35.0, 125.0),
            4,
            35.355,
            45.0,
            thick as f32,
            Color::RED,
        );

        d.draw_poly(Vector2::new(95.0, 125.0), 36, 25.0, 0.0, Color::LIGHTGRAY);
        d.draw_poly_lines_ex(
            Vector2::new(95.0, 125.0),
            36,
            25.0,
            0.0,
            thick as f32,
            Color::RED,
        );

        d.draw_text("DrawPolyLinesEx()", 130, 120, 10, Color::BLACK);

        // Some other shapes, all of these outlines should have the same looking thickness
        d.draw_poly(
            Vector2::new(290.0, 220.0),
            3,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(290.0, 220.0),
            3,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(430.0, 220.0),
            4,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(430.0, 220.0),
            4,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(570.0, 220.0),
            5,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(570.0, 220.0),
            5,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(710.0, 220.0),
            6,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(710.0, 220.0),
            6,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(290.0, 360.0),
            7,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(290.0, 360.0),
            7,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(430.0, 360.0),
            8,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(430.0, 360.0),
            8,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(570.0, 360.0),
            9,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(570.0, 360.0),
            9,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        d.draw_poly(
            Vector2::new(710.0, 360.0),
            10,
            60.0,
            rotation,
            Color::LIGHTGRAY,
        );
        d.draw_poly_lines_ex(
            Vector2::new(710.0, 360.0),
            10,
            60.0,
            rotation,
            thick as f32,
            Color::BLUE,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
