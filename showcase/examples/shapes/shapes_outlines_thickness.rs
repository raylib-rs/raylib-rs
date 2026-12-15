/*******************************************************************************************
 *
 *   raylib [shapes] example - outlines thickness
 *
 *   Example complexity rating: [★☆☆☆] 1/4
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
        .title("raylib [shapes] example - outlines thickness")
        .build();

    let mut thick = 5.0;

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        // TODO: Update variables / Implement example logic at this point
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        d.gui_slider_bar(
            Rectangle::new(290.0, 50.0, 220.0, 24.0),
            "Thickness",
            format!("{:.2}", thick),
            &mut thick,
            -30.0,
            30.0,
        );

        d.draw_rectangle(35, 180, 220, 220, Color::LIGHTGRAY);
        d.draw_rectangle_lines_ex(
            Rectangle::new(35.0, 180.0, 220.0, 220.0),
            thick,
            Color::BLUE,
        );
        d.draw_text("DrawRectangleLinesEx()", 35, 160, 10, Color::BLACK);

        d.draw_rectangle_rounded(
            Rectangle::new(290.0, 180.0, 220.0, 220.0),
            0.2,
            9,
            Color::LIGHTGRAY,
        );
        d.draw_rectangle_rounded_lines_ex(
            Rectangle::new(290.0, 180.0, 220.0, 220.0),
            0.2,
            9,
            thick,
            Color::BLUE,
        );
        d.draw_text("DrawRectangleRoundedLinesEx()", 290, 160, 10, Color::BLACK);

        d.draw_circle(655, 290, 110.0, Color::LIGHTGRAY);
        d.draw_circle_lines_ex(Vector2::new(655.0, 290.0), 110.0, thick, Color::BLUE);
        d.draw_text("DrawCircleLinesEx()", 545, 160, 10, Color::BLACK);

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
