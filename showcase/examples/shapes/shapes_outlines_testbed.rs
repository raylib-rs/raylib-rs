/*******************************************************************************************
 *
 *   raylib [shapes] example - outlines testbed
 *
 *   Example complexity rating: [★★★☆] 3/4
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

const COLOR_FILLED: Color = Color::DARKBLUE;
const COLOR_OUTLINE: Color = Color::YELLOW;

const SHAPE_SPACING: f32 = 14.0;
const SHAPE_SIZE: f32 = 46.0;
const BOX_SPACING: f32 = 10.0;

const MOUSE_CAMERA_ZOOM_SPEED: f32 = 0.3;
const KEYBOARD_CAMERA_MOVE_SPEED: f32 = 10.0;
const KEYBOARD_CAMERA_ZOOM_SPEED: f32 = 0.1;

const CAMERA_ZOOM_MIN: f32 = 0.1;
const CAMERA_ZOOM_MAX: f32 = 1000.0;

// The shapes are ordered according to their order in this enum, left to right
// idiomatic: the C enum values are only used in float math, so they are f32 consts here
const ORDER_RECTANGLE: f32 = 0.0;
const ORDER_RECTANGLE_ROUNDED: f32 = 1.0;
const ORDER_CIRCLE: f32 = 2.0;
const ORDER_ELLIPSE: f32 = 3.0;
const ORDER_CIRCLE_SECTOR: f32 = 4.0;
const ORDER_RING: f32 = 5.0;
const ORDER_TRIANGLE: f32 = 6.0;
const ORDER_POLYGON: f32 = 7.0;
const COUNT_SHAPES: f32 = 8.0;

// The line style groups are ordered according to their order in this enum, top to bottom
const ORDER_LINES: f32 = 0.0;
const ORDER_LINES_EX_WORLD: f32 = 1.0;
const ORDER_LINES_EX_SCREEN: f32 = 2.0;

const BOX_WIDTH: f32 =
    SHAPE_SIZE * COUNT_SHAPES + SHAPE_SPACING * (COUNT_SHAPES - 1.0) + BOX_SPACING * 2.0;
const BOX_HEIGHT: f32 = SHAPE_SIZE + BOX_SPACING * 2.0;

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
        .title("raylib [shapes] example - outlines testbed")
        .build();

    let mut camera = Camera2D {
        zoom: 1.0,
        ..Default::default()
    };

    // User configurable options while running the program.
    let mut line_opacity: f32 = 130.0;
    let mut line_thickness: f32 = 4.0;
    let mut rectangle_roundness: f32 = 0.4;
    let mut rectangle_segments: f32 = 9.0;
    let mut ellipse_radius_y: f32 = 0.5;
    let mut circle_start_angle: f32 = 20.0;
    let mut circle_end_angle: f32 = 270.0;
    let mut circle_segments: f32 = 36.0;
    let mut ring_inner_radius_scale: f32 = 0.3;
    let mut polygon_sides: f32 = 6.0;

    let mut disable_mouse_control = false;

    let options_background = Rectangle::new(510.0, 0.0, 290.0, 450.0);

    let zoom_point = Vector2::new(
        (screen_width as f32 - options_background.width) / 2.0,
        screen_height as f32 / 2.0,
    );

    rl.gui_set_style(
        GuiControl::LABEL,
        GuiControlProperty::TEXT_COLOR_NORMAL,
        Color::WHITE.color_to_int(),
    );

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        let mouse_pos_screen = rl.get_mouse_position();
        let mouse_wheel_vec = rl.get_mouse_wheel_move_v();

        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && options_background.check_collision_point_rec(mouse_pos_screen)
        {
            disable_mouse_control = true;
        }

        if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT) {
            disable_mouse_control = false;
        }

        if !disable_mouse_control {
            if mouse_wheel_vec.y != 0.0 {
                let prev_world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);

                camera.zoom *= (MOUSE_CAMERA_ZOOM_SPEED * mouse_wheel_vec.y).exp2(); // Constant zoom rate
                camera.zoom = camera.zoom.clamp(CAMERA_ZOOM_MIN, CAMERA_ZOOM_MAX);

                let world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);
                camera.target += prev_world_zoom_point - world_zoom_point;
            }

            if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
                let mouse_delta = rl.get_mouse_delta();
                camera.target.x -= mouse_delta.x / camera.zoom;
                camera.target.y -= mouse_delta.y / camera.zoom;

                let mouse_max_x = options_background.x as i32;
                let mouse_max_y = screen_height;

                let mut new_x = mouse_pos_screen.x as i32;
                let mut new_y = mouse_pos_screen.y as i32;

                // In Rust, as in C, the '%' operator computes the remainder, we want the modulus
                new_x = new_x.rem_euclid(mouse_max_x);
                new_y = new_y.rem_euclid(mouse_max_y);

                if (new_x != mouse_pos_screen.x as i32) || (new_y != mouse_pos_screen.y as i32) {
                    rl.set_mouse_position(Vector2::new(new_x as f32, new_y as f32));
                }
            }
        }

        if rl.is_key_down(KeyboardKey::KEY_A) {
            camera.target.x -= KEYBOARD_CAMERA_MOVE_SPEED / camera.zoom;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) {
            camera.target.x += KEYBOARD_CAMERA_MOVE_SPEED / camera.zoom;
        }
        if rl.is_key_down(KeyboardKey::KEY_W) {
            camera.target.y -= KEYBOARD_CAMERA_MOVE_SPEED / camera.zoom;
        }
        if rl.is_key_down(KeyboardKey::KEY_S) {
            camera.target.y += KEYBOARD_CAMERA_MOVE_SPEED / camera.zoom;
        }

        if rl.is_key_down(KeyboardKey::KEY_UP) {
            let prev_world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);

            camera.zoom *= KEYBOARD_CAMERA_ZOOM_SPEED.exp2();
            camera.zoom = camera.zoom.clamp(CAMERA_ZOOM_MIN, CAMERA_ZOOM_MAX);

            let world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);
            camera.target += prev_world_zoom_point - world_zoom_point;
        }
        if rl.is_key_down(KeyboardKey::KEY_DOWN) {
            let prev_world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);

            camera.zoom *= (-KEYBOARD_CAMERA_ZOOM_SPEED).exp2();
            camera.zoom = camera.zoom.clamp(CAMERA_ZOOM_MIN, CAMERA_ZOOM_MAX);

            let world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);
            camera.target += prev_world_zoom_point - world_zoom_point;
        }

        if rl.is_key_pressed(KeyboardKey::KEY_Z) {
            let zoom_point = Vector2::new(
                (screen_width as f32 - options_background.width) / 2.0,
                screen_height as f32 / 2.0,
            );
            let prev_world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);

            camera.zoom = 1.0;

            let world_zoom_point = rl.get_screen_to_world2D(zoom_point, camera);
            camera.target += prev_world_zoom_point - world_zoom_point;
        }

        if rl.is_key_pressed(KeyboardKey::KEY_C) {
            camera.target = Vector2::zero();
        }
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::new(50, 50, 55, 255));

        let mut color_outline = COLOR_OUTLINE;
        color_outline.a = line_opacity as u8;

        {
            let mut m = d.begin_mode2D(camera);

            let shape_offset = BOX_SPACING * 2.0;
            let shape_padding_x = SHAPE_SIZE + SHAPE_SPACING;
            let shape_padding_y = SHAPE_SIZE + SHAPE_SPACING + BOX_SPACING * 2.0;

            let radius_x = SHAPE_SIZE / 2.0;
            let radius_y = radius_x * ellipse_radius_y;

            let ring_outer_radius = SHAPE_SIZE / 2.0;
            let ring_inner_radius = ring_outer_radius * ring_inner_radius_scale;

            let triangle_vertex0_offset = Vector2::new(0.0, SHAPE_SIZE * 0.8);
            let triangle_vertex1_offset = Vector2::new(SHAPE_SIZE * 0.6, SHAPE_SIZE);
            let triangle_vertex2_offset = Vector2::new(SHAPE_SIZE, 0.0);

            // ----------------------------------------
            // Draw*Lines()
            let mut pos_y = shape_offset + shape_padding_y * ORDER_LINES;

            // Rectangle
            let mut pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE;
            m.draw_rectangle_rec(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                COLOR_FILLED,
            );
            m.draw_rectangle_lines(
                pos_x as i32,
                pos_y as i32,
                SHAPE_SIZE as i32,
                SHAPE_SIZE as i32,
                color_outline,
            );

            // Rectangle Rounded
            pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE_ROUNDED;
            m.draw_rectangle_rounded(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_rectangle_rounded_lines(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                color_outline,
            );

            // Circle
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE;
            m.draw_circle_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                COLOR_FILLED,
            );
            m.draw_circle_lines_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                color_outline,
            );

            // Ellipse
            pos_x = shape_offset + shape_padding_x * ORDER_ELLIPSE;
            m.draw_ellipse_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                COLOR_FILLED,
            );
            m.draw_ellipse_lines_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                color_outline,
            );

            // Circle Sector
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE_SECTOR;
            m.draw_circle_sector(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_circle_sector_lines(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                color_outline,
            );

            // Ring
            pos_x = shape_offset + shape_padding_x * ORDER_RING;
            m.draw_ring(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_ring_lines(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                color_outline,
            );

            // Triangle
            pos_x = shape_offset + shape_padding_x * ORDER_TRIANGLE;
            m.draw_triangle(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                COLOR_FILLED,
            );
            m.draw_triangle_lines(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                color_outline,
            );

            // Polygon
            pos_x = shape_offset + shape_padding_x * ORDER_POLYGON;
            m.draw_poly(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                COLOR_FILLED,
            );
            m.draw_poly_lines(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                color_outline,
            );

            // Group the shapes
            m.gui_group_box(
                Rectangle::new(
                    shape_offset - BOX_SPACING,
                    pos_y - BOX_SPACING,
                    BOX_WIDTH,
                    BOX_HEIGHT,
                ),
                "Draw*Lines()",
            );
            // ----------------------------------------

            // ----------------------------------------
            // Draw*LinesEx() with world space pixel thickness
            pos_y = shape_offset + shape_padding_y * ORDER_LINES_EX_WORLD;

            // Rectangle
            pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE;
            m.draw_rectangle_rec(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                COLOR_FILLED,
            );
            m.draw_rectangle_lines_ex(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                line_thickness,
                color_outline,
            );

            // Rectangle Rounded
            pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE_ROUNDED;
            m.draw_rectangle_rounded(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_rectangle_rounded_lines_ex(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                line_thickness,
                color_outline,
            );

            // Circle
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE;
            m.draw_circle_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                COLOR_FILLED,
            );
            m.draw_circle_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                line_thickness,
                color_outline,
            );

            // Ellipse
            pos_x = shape_offset + shape_padding_x * ORDER_ELLIPSE;
            m.draw_ellipse_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                COLOR_FILLED,
            );
            m.draw_ellipse_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                line_thickness,
                color_outline,
            );

            // Circle Sector
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE_SECTOR;
            m.draw_circle_sector(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_circle_sector_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                line_thickness,
                color_outline,
            );

            // Ring
            pos_x = shape_offset + shape_padding_x * ORDER_RING;
            m.draw_ring(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_ring_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                line_thickness,
                color_outline,
            );

            // Triangle
            pos_x = shape_offset + shape_padding_x * ORDER_TRIANGLE;
            m.draw_triangle(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                COLOR_FILLED,
            );
            m.draw_triangle_lines_ex(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                line_thickness,
                color_outline,
            );

            // Polygon
            pos_x = shape_offset + shape_padding_x * ORDER_POLYGON;
            m.draw_poly(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                COLOR_FILLED,
            );
            m.draw_poly_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                line_thickness,
                color_outline,
            );

            // Group the shapes
            m.gui_group_box(
                Rectangle::new(
                    shape_offset - BOX_SPACING,
                    pos_y - BOX_SPACING,
                    BOX_WIDTH,
                    BOX_HEIGHT,
                ),
                "Draw*LinesEx() with *world space* pixel thickness",
            );
            // ----------------------------------------

            // ----------------------------------------
            // Draw*LinesEx() with screen space pixel thickness
            pos_y = shape_offset + shape_padding_y * ORDER_LINES_EX_SCREEN;

            let constant_thickness = line_thickness / camera.zoom;

            // Rectangle
            pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE;
            m.draw_rectangle_rec(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                COLOR_FILLED,
            );
            m.draw_rectangle_lines_ex(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                constant_thickness,
                color_outline,
            );

            // Rectangle Rounded
            pos_x = shape_offset + shape_padding_x * ORDER_RECTANGLE_ROUNDED;
            m.draw_rectangle_rounded(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_rectangle_rounded_lines_ex(
                Rectangle::new(pos_x, pos_y, SHAPE_SIZE, SHAPE_SIZE),
                rectangle_roundness,
                rectangle_segments as i32,
                constant_thickness,
                color_outline,
            );

            // Circle
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE;
            m.draw_circle_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                COLOR_FILLED,
            );
            m.draw_circle_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                constant_thickness,
                color_outline,
            );

            // Ellipse
            pos_x = shape_offset + shape_padding_x * ORDER_ELLIPSE;
            m.draw_ellipse_v(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                COLOR_FILLED,
            );
            m.draw_ellipse_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                radius_y,
                constant_thickness,
                color_outline,
            );

            // Circle Sector
            pos_x = shape_offset + shape_padding_x * ORDER_CIRCLE_SECTOR;
            m.draw_circle_sector(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_circle_sector_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                radius_x,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                constant_thickness,
                color_outline,
            );

            // Ring
            pos_x = shape_offset + shape_padding_x * ORDER_RING;
            m.draw_ring(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                COLOR_FILLED,
            );
            m.draw_ring_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                ring_inner_radius,
                ring_outer_radius,
                circle_start_angle,
                circle_end_angle,
                circle_segments as i32,
                constant_thickness,
                color_outline,
            );

            // Triangle
            pos_x = shape_offset + shape_padding_x * ORDER_TRIANGLE;
            m.draw_triangle(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                COLOR_FILLED,
            );
            m.draw_triangle_lines_ex(
                Vector2::new(
                    pos_x + triangle_vertex0_offset.x,
                    pos_y + triangle_vertex0_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex1_offset.x,
                    pos_y + triangle_vertex1_offset.y,
                ),
                Vector2::new(
                    pos_x + triangle_vertex2_offset.x,
                    pos_y + triangle_vertex2_offset.y,
                ),
                constant_thickness,
                color_outline,
            );

            // Polygon
            pos_x = shape_offset + shape_padding_x * ORDER_POLYGON;
            m.draw_poly(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                COLOR_FILLED,
            );
            m.draw_poly_lines_ex(
                Vector2::new(pos_x + SHAPE_SIZE / 2.0, pos_y + SHAPE_SIZE / 2.0),
                polygon_sides as i32,
                radius_x,
                0.0,
                constant_thickness,
                color_outline,
            );

            // Group the shapes
            m.gui_group_box(
                Rectangle::new(
                    shape_offset - BOX_SPACING,
                    pos_y - BOX_SPACING,
                    BOX_WIDTH,
                    BOX_HEIGHT,
                ),
                "Draw*LinesEx() with *screen space* pixel thickness",
            );
            // ----------------------------------------
        } // EndMode2D() is handled by RAII drop of `m`.

        d.draw_rectangle_rec(options_background, Color::DARKGRAY.alpha(0.75));

        d.draw_rectangle_rec(
            Rectangle::new(options_background.x, 360.0, options_background.width, 90.0),
            Color::BLACK.alpha(0.4),
        );
        d.draw_line_ex(
            Vector2::new(options_background.x, 360.0),
            Vector2::new(options_background.x + options_background.width, 360.0),
            1.0,
            Color::BLACK,
        );

        d.draw_text(
            "Move with the mouse or WASD keys",
            options_background.x as i32 + 10,
            370,
            10,
            Color::ORANGE,
        );
        d.draw_text(
            "Zoom with the mouse or UP and DOWN keys",
            options_background.x as i32 + 10,
            390,
            10,
            Color::ORANGE,
        );
        d.draw_text(
            "Press C to reset position",
            options_background.x as i32 + 10,
            410,
            10,
            Color::ORANGE,
        );
        d.draw_text(
            "Press Z to reset zoom",
            options_background.x as i32 + 10,
            430,
            10,
            Color::ORANGE,
        );

        d.draw_line_ex(
            Vector2::new(options_background.x, options_background.y),
            Vector2::new(
                options_background.x,
                options_background.y + options_background.height,
            ),
            1.0,
            Color::BLACK,
        );

        d.gui_slider_bar(
            Rectangle::new(605.0, 10.0, 150.0, 25.0),
            "Line Opacity",
            format!("{}", line_opacity as i32),
            &mut line_opacity,
            0.0,
            255.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 45.0, 150.0, 25.0),
            "Thickness",
            format!("{:.2}", line_thickness),
            &mut line_thickness,
            -20.0,
            40.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 80.0, 150.0, 25.0),
            "Rect Roundness",
            format!("{:.2}", rectangle_roundness),
            &mut rectangle_roundness,
            -1.0,
            2.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 115.0, 150.0, 25.0),
            "Rect Segments",
            format!("{}", rectangle_segments as i32),
            &mut rectangle_segments,
            -1.0,
            100.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 150.0, 150.0, 25.0),
            "Ellipse Radius Y",
            format!("{:.2}", ellipse_radius_y),
            &mut ellipse_radius_y,
            0.0,
            1.25,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 185.0, 150.0, 25.0),
            "Start Angle",
            format!("{:.2}", circle_start_angle),
            &mut circle_start_angle,
            -360.0,
            360.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 220.0, 150.0, 25.0),
            "End Angle",
            format!("{:.2}", circle_end_angle),
            &mut circle_end_angle,
            -360.0,
            360.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 255.0, 150.0, 25.0),
            "Circle Segments",
            format!("{}", circle_segments as i32),
            &mut circle_segments,
            -1.0,
            100.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 290.0, 150.0, 25.0),
            "Ring Radius",
            format!("{:.2}", ring_inner_radius_scale),
            &mut ring_inner_radius_scale,
            -1.0,
            2.0,
        );
        d.gui_slider_bar(
            Rectangle::new(605.0, 325.0, 150.0, 25.0),
            "Poly Sides",
            format!("{}", polygon_sides as i32),
            &mut polygon_sides,
            -1.0,
            100.0,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
