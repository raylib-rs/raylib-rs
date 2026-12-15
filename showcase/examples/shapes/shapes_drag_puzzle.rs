/*******************************************************************************************
 *
 *   raylib [shapes] example - drag puzzle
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

use raylib::prelude::*;
use raylib_showcase::SourceViewer;

//----------------------------------------------------------------------------------
// Types and Structures Definition
//----------------------------------------------------------------------------------
struct Circle {
    center: Vector2,
    radius: f32,
}

struct Triangle {
    v1: Vector2,
    v2: Vector2,
    v3: Vector2,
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
        .title("raylib [shapes] example - drag puzzle")
        .build();

    // Rectangle
    let mut rec = Rectangle::new(
        (screen_width / 2 - 250) as f32,
        (screen_height / 2 + 50) as f32,
        100.0,
        100.0,
    );
    let rec_area = Rectangle::new(
        (screen_width / 2 - 60) as f32,
        (screen_height / 2 - 110) as f32,
        110.0,
        110.0,
    );
    let mut rec_picked_up = false;

    // Circle
    let mut circ = Circle {
        center: Vector2::new((screen_width / 2) as f32, (screen_height / 2 + 100) as f32),
        radius: 50.0,
    };
    let circ_area = Circle {
        center: Vector2::new(
            (screen_width / 2 - 195) as f32,
            (screen_height / 2 - 55) as f32,
        ),
        radius: 55.0,
    };
    let mut circ_picked_up = false;

    // Triangle
    let mut tri = Triangle {
        v1: Vector2::new(600.0, 282.0),
        v2: Vector2::new(550.0, 369.0),
        v3: Vector2::new(650.0, 369.0),
    };
    let tri_area = Triangle {
        v1: Vector2::new(600.0, 115.0),
        v2: Vector2::new(540.0, 222.0),
        v3: Vector2::new(660.0, 222.0),
    };
    let mut tri_picked_up = false;

    let mut mouse_offset = Vector2::new(0.0, 0.0); // Stores the offset of the mouse relative to the object's pivot point

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        let mouse_position = rl.get_mouse_position();
        let mut rec_placed = false;
        let mut circ_placed = false;
        let mut tri_placed = false;

        // Detect object pickup input
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && rec.check_collision_point_rec(mouse_position)
        {
            rec_picked_up = true;
            mouse_offset = Vector2::new(rec.x - mouse_position.x, rec.y - mouse_position.y);
        } else if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && check_collision_point_circle(mouse_position, circ.center, circ.radius)
        {
            circ_picked_up = true;
            mouse_offset = Vector2::new(
                circ.center.x - mouse_position.x,
                circ.center.y - mouse_position.y,
            );
        } else if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && check_collision_point_triangle(mouse_position, tri.v1, tri.v2, tri.v3)
        {
            tri_picked_up = true;
            mouse_offset = Vector2::new(tri.v1.x - mouse_position.x, tri.v1.y - mouse_position.y); // Uses v1 as the pivot point
        }

        // Detect object drop input
        if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT) && rec_picked_up {
            rec_picked_up = false;
        } else if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT) && circ_picked_up {
            circ_picked_up = false;
        } else if rl.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT) && tri_picked_up {
            tri_picked_up = false;
        }

        // Rectangle update
        if rec_picked_up {
            rec.x = mouse_position.x + mouse_offset.x;
            rec.y = mouse_position.y + mouse_offset.y;
        }
        // idiomatic: get_collision_rec() returns None without overlap; C returns an empty rectangle
        let rec_col = rec_area.get_collision_rec(rec).unwrap_or_default();
        if rec_col.width == rec.width && rec_col.height == rec.height {
            rec_placed = true;
        }

        // Circle update
        if circ_picked_up {
            circ.center.x = mouse_position.x + mouse_offset.x;
            circ.center.y = mouse_position.y + mouse_offset.y;
        }
        if circ.center.distance(circ_area.center) < circ_area.radius - circ.radius {
            circ_placed = true;
        }

        // Triangle update
        if tri_picked_up {
            let v2_offset = Vector2::new(tri.v2.x - tri.v1.x, tri.v2.y - tri.v1.y);
            let v3_offset = Vector2::new(tri.v3.x - tri.v1.x, tri.v3.y - tri.v1.y);

            tri.v1 = Vector2::new(
                mouse_position.x + mouse_offset.x,
                mouse_position.y + mouse_offset.y,
            );
            tri.v2 = Vector2::new(tri.v1.x + v2_offset.x, tri.v1.y + v2_offset.y);
            tri.v3 = Vector2::new(tri.v1.x + v3_offset.x, tri.v1.y + v3_offset.y);
        }
        // NOTE: the upstream C tests v2 twice and never v3; kept as-is for parity
        if check_collision_point_triangle(tri.v1, tri_area.v1, tri_area.v2, tri_area.v3)
            && check_collision_point_triangle(tri.v2, tri_area.v1, tri_area.v2, tri_area.v3)
            && check_collision_point_triangle(tri.v2, tri_area.v1, tri_area.v2, tri_area.v3)
        {
            tri_placed = true;
        }
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        d.draw_rectangle_lines_ex(
            rec_area,
            2.0,
            if rec_placed { Color::GREEN } else { Color::RED },
        );
        d.draw_circle_lines_ex(
            circ_area.center,
            circ_area.radius,
            2.0,
            if circ_placed {
                Color::GREEN
            } else {
                Color::RED
            },
        );
        d.draw_triangle_lines_ex(
            tri_area.v1,
            tri_area.v2,
            tri_area.v3,
            2.0,
            if tri_placed { Color::GREEN } else { Color::RED },
        );

        // Draws objects that are not picked up first
        if !tri_picked_up {
            d.draw_triangle(tri.v1, tri.v2, tri.v3, Color::VIOLET);
        }
        if !circ_picked_up {
            d.draw_circle_v(circ.center, circ.radius, Color::BLUE);
        }
        if !rec_picked_up {
            d.draw_rectangle_rec(rec, Color::ORANGE);
        }

        // Draws the object that is being dragged on top of others
        if tri_picked_up {
            d.draw_triangle(tri.v1, tri.v2, tri.v3, Color::VIOLET);
        }
        if circ_picked_up {
            d.draw_circle_v(circ.center, circ.radius, Color::BLUE);
        }
        if rec_picked_up {
            d.draw_rectangle_rec(rec, Color::ORANGE);
        }

        d.draw_text(
            "Use mouse to drag and drop the objects into the right spot!",
            10,
            10,
            20,
            Color::GRAY,
        );

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // CloseWindow() is handled by RAII drop of `rl`.
    //--------------------------------------------------------------------------------------
}
