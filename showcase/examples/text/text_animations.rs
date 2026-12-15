/*******************************************************************************************
 *
 *   raylib [text] example - animations
 *
 *   Example complexity rating: [★☆☆☆] 1/4
 *
 *   Example originally created with raylib 6.0, last time updated with raylib 6.0
 *
 *   Example contributed by Gabriel Piangers (@gabriel-piangers) and reviewed by Ramon Santamaria (@raysan5)
 *
 *   Example licensed under an unmodified zlib/libpng license, which is an OSI-certified,
 *   BSD-like license that allows static linking with closed source software
 *
 *   Copyright (c) 2026 Gabriel Piangers (@gabriel-piangers)
 *
 ********************************************************************************************/

use raylib::ease; // Required for: Easing functions
use raylib::prelude::*;
use raylib_showcase::SourceViewer;
// NOTE: raymath Clamp() is std f32::clamp() in Rust

const MAX_TEXT_LENGTH: usize = 64;
const TEXT_SPACING: i32 = 4;

// Animated text type
struct AnimatedText {
    str: &'static str, // Text to animate
    position: Vector2, // Text position on screen
    delta: f32,        // Intensity of the effect (does not apply for flashing)
    offset: f32,       // Time offset (in frames) between each char
    duration: f32,     // Time duration (in frames) of the animation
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
        .title("raylib [text] example - animations")
        .build();

    let animations = ["Waving", "Flashing", "Shaking"];
    let animations_size = animations.len();
    let mut current_animation = 0;

    let mut text = AnimatedText {
        str: "This is an animated text!",
        position: Vector2::new(200.0, 250.0),
        delta: 24.0,
        offset: 6.0,
        duration: 60.0,
    };
    let mut frame_count = 0;

    let mut glyph_position = [Vector2::zero(); MAX_TEXT_LENGTH];
    let mut glyph_alpha = [0u8; MAX_TEXT_LENGTH];

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        frame_count += 1;

        if rl.is_key_pressed(KeyboardKey::KEY_S) {
            text.delta = (text.delta - 2.0).clamp(10.0, 60.0);
        } else if rl.is_key_pressed(KeyboardKey::KEY_W) {
            text.delta = (text.delta + 2.0).clamp(10.0, 60.0);
        }
        if rl.is_key_pressed(KeyboardKey::KEY_A) {
            text.duration = (text.duration - 5.0).clamp(20.0, 120.0) as i32 as f32;
        } else if rl.is_key_pressed(KeyboardKey::KEY_D) {
            text.duration = (text.duration + 5.0).clamp(20.0, 120.0) as i32 as f32;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_Z) {
            text.offset = (text.offset - 1.0).clamp(0.0, 15.0);
        } else if rl.is_key_pressed(KeyboardKey::KEY_X) {
            text.offset = (text.offset + 1.0).clamp(0.0, 15.0);
        }
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            current_animation = if current_animation != 0 {
                current_animation - 1
            } else {
                animations_size - 1
            };
        } else if rl.is_key_pressed(KeyboardKey::KEY_E) {
            current_animation = (current_animation + 1) % animations_size;
        }

        let mut offset_x = 0;
        for i in 0..text.str.len() {
            // NOTE: Calculating every glyph position by its width
            glyph_position[i] = Vector2::new(text.position.x + offset_x as f32, text.position.y);
            glyph_alpha[i] = 255;

            offset_x += rl.measure_text(&text.str[i..i + 1], 30) + TEXT_SPACING;
        }

        match current_animation {
            0 => {
                // Waving animation
                #[expect(
                    clippy::needless_range_loop,
                    reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
                )]
                for i in 0..text.str.len() {
                    let time = ((frame_count as f32 + i as f32 * text.offset) as i32
                        % text.duration as i32) as f32;

                    if time < text.duration / 2.0 {
                        glyph_position[i].y =
                            ease::sine_in(time, text.position.y, text.delta, text.duration);
                    } else {
                        glyph_position[i].y = ease::sine_out(
                            time,
                            text.position.y + text.delta,
                            -text.delta,
                            text.duration,
                        );
                    }
                }
            }
            1 => {
                // Flashing animation
                #[expect(
                    clippy::needless_range_loop,
                    reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
                )]
                for i in 0..text.str.len() {
                    let time = ((frame_count as f32 + i as f32 * text.offset) as i32
                        % text.duration as i32) as f32;
                    glyph_alpha[i] = ease::sine_in_out(time, 255.0, -255.0, text.duration) as u8;
                }
            }
            2 => {
                // Shaking animation
                #[expect(
                    clippy::needless_range_loop,
                    reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
                )]
                for i in 0..text.str.len() {
                    let time = ((frame_count as f32 + i as f32 * text.offset) as i32
                        % text.duration as i32) as f32;
                    let delta_x = rl.get_random_value::<i32>(
                        (-text.delta / 10.0) as i32..=(text.delta / 10.0) as i32,
                    ) as f32;
                    let delta_y = rl.get_random_value::<i32>(
                        (-text.delta / 10.0) as i32..=(text.delta / 10.0) as i32,
                    ) as f32;

                    if time < (text.duration / 2.0) {
                        glyph_position[i].x = ease::linear_none(
                            time,
                            glyph_position[i].x,
                            delta_x,
                            text.duration / 2.0,
                        );
                        glyph_position[i].y =
                            ease::linear_none(time, text.position.y, delta_y, text.duration / 2.0);
                    } else {
                        glyph_position[i].x = ease::linear_none(
                            time - text.duration / 2.0,
                            glyph_position[i].x + delta_x,
                            -delta_x,
                            text.duration / 2.0,
                        );
                        glyph_position[i].y = ease::linear_none(
                            time - text.duration / 2.0,
                            text.position.y + delta_y,
                            -delta_y,
                            text.duration / 2.0,
                        );
                    }
                }
            }
            _ => {}
        }

        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        d.draw_text(
            &format!("Duration (A | D): {}", text.duration as i32),
            20,
            20,
            20,
            Color::GRAY,
        );
        d.draw_text(
            &format!("Delta (W | S): {:.1}", text.delta),
            20,
            50,
            20,
            Color::GRAY,
        );
        d.draw_text(
            &format!("Offset (Z | X): {:.1}", text.offset),
            20,
            80,
            20,
            Color::GRAY,
        );
        d.draw_text(
            &format!(
                "Curent Animation (Q | E): {}",
                animations[current_animation]
            ),
            20,
            110,
            20,
            Color::GRAY,
        );

        for i in 0..text.str.len() {
            // NOTE: Drawing text glyph by glyph, so, spacing is actually not used
            d.draw_text_ex(
                d.get_font_default(),
                &text.str[i..i + 1],
                glyph_position[i],
                d.get_font_default().base_size() as f32 * 3.0,
                0.0,
                Color::new(200, 122, 255, glyph_alpha[i]),
            );
        }

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
