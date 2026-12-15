/*******************************************************************************************
 *
 *   raylib [models] example - mesh uv painting
 *
 *   Example demonstrates painting directly onto a mesh's texture: a ray is cast from the
 *   mouse into the scene, the hit triangle is found, and the hit point is converted into
 *   UV space using barycentric interpolation so a brush stroke can be drawn on the texture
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

use raylib::consts::MaterialMapIndex::MATERIAL_MAP_ALBEDO;
use raylib::ffi;
use raylib::prelude::*;
use raylib_showcase::SourceViewer;

//--------------------------------------------------------------------------------------
// Global Definitions
//--------------------------------------------------------------------------------------
const CANVAS_SIZE: i32 = 512;
const PALETTE_COUNT: usize = 8;

//--------------------------------------------------------------------------------------
// Types and Structures Definition
//--------------------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Paint = 0,
    Picker,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShapeType {
    Sphere = 0,
    Cube,
    Cylinder,
    Torus,
}

//------------------------------------------------------------------------------------
// Module Functions Declaration
//------------------------------------------------------------------------------------
// (forward declarations — see definitions below)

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
        .title("raylib [models] example - mesh uv painting")
        .build();

    let mut camera = Camera3D::perspective(
        Vector3::new(0.0, 3.5, 6.5), // Camera position
        Vector3::new(0.0, 0.0, 0.0), // Camera looking at point
        Vector3::new(0.0, 1.0, 0.0), // Camera up vector (rotation towards target)
        45.0,                        // Camera field-of-view Y
    );

    // CPU-side canvas plus the GPU texture it gets pushed to after every stroke
    // SAFETY: GenImageColor returns a freshly allocated Image; from_raw makes it the sole owner,
    // freed once by UnloadImage on drop. (Image::gen_image_color needs a feature the showcase lacks.)
    let mut canvas_image = unsafe {
        Image::from_raw(ffi::GenImageColor(
            CANVAS_SIZE,
            CANVAS_SIZE,
            Color::RAYWHITE,
        ))
    };
    let canvas_texture = rl.load_texture_from_image(&thread, &canvas_image).unwrap();
    canvas_texture.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_BILINEAR);

    // Model model = { 0 } has no Rust equivalent: change_shape() returns the new Model instead
    let mut model_bbox = BoundingBox::default();
    let mut current_shape = ShapeType::Sphere;
    let mut model = change_shape(
        &mut rl,
        &thread,
        &mut model_bbox,
        &mut current_shape,
        ShapeType::Sphere,
        &canvas_texture,
    );

    let mut current_tool = ToolMode::Paint;
    let mut active_color = Color::RED;
    let mut brush_radius = 12;
    let mut last_hit_uv = Vector2::ZERO;
    let mut has_last_hit = false;

    let palette: [Color; PALETTE_COUNT] = [
        Color::RED,
        Color::ORANGE,
        Color::GOLD,
        Color::LIME,
        Color::SKYBLUE,
        Color::PURPLE,
        Color::DARKGRAY,
        Color::WHITE,
    ];
    let ui_panel_rec = Rectangle::new(10.0, 10.0, 230.0, 490.0);

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        let mouse_pos = rl.get_mouse_position();
        let is_mouse_over_ui = ui_panel_rec.check_collision_point_rec(mouse_pos);

        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) {
            camera.update_camera(CameraMode::CAMERA_THIRD_PERSON);
        }

        if !is_mouse_over_ui && rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            let ray = rl.get_screen_to_world_ray(mouse_pos, camera);
            let mut hit_uv = Vector2::ZERO;

            if get_mesh_hit_uv(ray, &model, model_bbox, &mut hit_uv) {
                let px = (hit_uv.x * CANVAS_SIZE as f32) as i32;
                let py = (hit_uv.y * CANVAS_SIZE as f32) as i32;

                if current_tool == ToolMode::Paint {
                    // Stroke from the last hit to this one, guarding against jumps across a UV seam
                    if has_last_hit
                        && ((hit_uv.x - last_hit_uv.x).abs() < 0.25)
                        && ((hit_uv.y - last_hit_uv.y).abs() < 0.25)
                    {
                        let last_px = (last_hit_uv.x * CANVAS_SIZE as f32) as i32;
                        let last_py = (last_hit_uv.y * CANVAS_SIZE as f32) as i32;
                        let dist = Vector2::new(last_px as f32, last_py as f32)
                            .distance(Vector2::new(px as f32, py as f32));
                        let steps = (dist / 2.0) as i32 + 1;

                        for i in 0..=steps {
                            let t = i as f32 / steps as f32;
                            canvas_image.draw_circle(
                                lerp(last_px as f32, px as f32, t) as i32,
                                lerp(last_py as f32, py as f32, t) as i32,
                                brush_radius,
                                active_color,
                            );
                        }
                    } else {
                        canvas_image.draw_circle(px, py, brush_radius, active_color);
                    }

                    // SAFETY: canvas_texture was loaded from canvas_image, and drawing keeps the image's
                    // size and R8G8B8A8 format, so data() points at exactly the bytes UpdateTexture reads.
                    unsafe { ffi::UpdateTexture(*canvas_texture.as_ref(), canvas_image.data()) };
                    last_hit_uv = hit_uv;
                    has_last_hit = true;
                } else {
                    active_color = canvas_image.get_color(px, py);
                    current_tool = ToolMode::Paint;
                    has_last_hit = false;
                }
            } else {
                has_last_hit = false;
            }
        } else {
            has_last_hit = false;
        }
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::new(30, 32, 40, 255));

        {
            let mut d3 = d.begin_mode3D(camera);
            d3.draw_model(&model, Vector3::ZERO, 1.0, Color::WHITE);
            d3.draw_grid(10, 1.0);
        }

        // Side panel
        d.draw_rectangle_rec(ui_panel_rec, Color::BLACK.alpha(0.8));
        d.draw_rectangle_lines_ex(ui_panel_rec, 2.0, Color::DARKGRAY);
        d.draw_text("MESH UV PAINTER", 25, 22, 20, Color::GOLD);

        // Tool selection toggles
        let mut paint_active = current_tool == ToolMode::Paint;
        let mut picker_active = current_tool == ToolMode::Picker;
        if gui_toggle_changed(
            &mut d,
            Rectangle::new(25.0, 55.0, 95.0, 32.0),
            "PAINT",
            &mut paint_active,
        ) {
            current_tool = ToolMode::Paint;
        }
        if gui_toggle_changed(
            &mut d,
            Rectangle::new(125.0, 55.0, 95.0, 32.0),
            "PICKER",
            &mut picker_active,
        ) {
            current_tool = ToolMode::Picker;
        }

        // Shape selection toggles
        d.draw_text("Mesh Shape:", 25, 100, 10, Color::LIGHTGRAY);
        let mut sphere_active = current_shape == ShapeType::Sphere;
        let mut cube_active = current_shape == ShapeType::Cube;
        let mut cylinder_active = current_shape == ShapeType::Cylinder;
        let mut torus_active = current_shape == ShapeType::Torus;

        if gui_toggle_changed(
            &mut d,
            Rectangle::new(25.0, 120.0, 95.0, 28.0),
            "SPHERE",
            &mut sphere_active,
        ) {
            model = change_shape(
                &mut d,
                &thread,
                &mut model_bbox,
                &mut current_shape,
                ShapeType::Sphere,
                &canvas_texture,
            );
        }
        if gui_toggle_changed(
            &mut d,
            Rectangle::new(125.0, 120.0, 95.0, 28.0),
            "CUBE",
            &mut cube_active,
        ) {
            model = change_shape(
                &mut d,
                &thread,
                &mut model_bbox,
                &mut current_shape,
                ShapeType::Cube,
                &canvas_texture,
            );
        }
        if gui_toggle_changed(
            &mut d,
            Rectangle::new(25.0, 153.0, 95.0, 28.0),
            "CYLINDER",
            &mut cylinder_active,
        ) {
            model = change_shape(
                &mut d,
                &thread,
                &mut model_bbox,
                &mut current_shape,
                ShapeType::Cylinder,
                &canvas_texture,
            );
        }
        if gui_toggle_changed(
            &mut d,
            Rectangle::new(125.0, 153.0, 95.0, 28.0),
            "TORUS",
            &mut torus_active,
        ) {
            model = change_shape(
                &mut d,
                &thread,
                &mut model_bbox,
                &mut current_shape,
                ShapeType::Torus,
                &canvas_texture,
            );
        }

        // Color display
        d.draw_text("Active Color:", 25, 195, 10, Color::LIGHTGRAY);
        d.draw_rectangle(125, 193, 95, 20, active_color);
        d.draw_rectangle_lines(125, 193, 95, 20, Color::WHITE);

        // Color swatches
        d.draw_text("Palette Swatches:", 25, 225, 10, Color::LIGHTGRAY);
        #[expect(
            clippy::needless_range_loop,
            reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
        )]
        for i in 0..PALETTE_COUNT {
            let swatch_rec = Rectangle::new(
                25.0 + ((i % 4) * 48) as f32,
                245.0 + ((i / 4) * 45) as f32,
                40.0,
                38.0,
            );
            d.draw_rectangle_rec(swatch_rec, palette[i]);
            d.draw_rectangle_lines_ex(swatch_rec, 1.0, Color::WHITE);
            if swatch_rec.check_collision_point_rec(mouse_pos)
                && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            {
                active_color = palette[i];
            }
        }

        // Brush size buttons
        d.draw_text(
            &format!("Brush Size: {brush_radius}px"),
            25,
            345,
            10,
            Color::LIGHTGRAY,
        );
        if d.gui_button(Rectangle::new(25.0, 365.0, 95.0, 30.0), "SIZE -") && (brush_radius > 2) {
            brush_radius -= 2;
        }
        if d.gui_button(Rectangle::new(125.0, 365.0, 95.0, 30.0), "SIZE +") && (brush_radius < 64) {
            brush_radius += 2;
        }

        // Canvas action buttons
        if d.gui_button(Rectangle::new(25.0, 410.0, 95.0, 30.0), "CLEAR") {
            canvas_image.clear_background(Color::RAYWHITE);
            // SAFETY: same image/texture pair as above; clearing keeps the size and format.
            unsafe { ffi::UpdateTexture(*canvas_texture.as_ref(), canvas_image.data()) };
        }
        if d.gui_button(Rectangle::new(125.0, 410.0, 95.0, 30.0), "FILL") {
            canvas_image.clear_background(active_color);
            // SAFETY: same image/texture pair as above; clearing keeps the size and format.
            unsafe { ffi::UpdateTexture(*canvas_texture.as_ref(), canvas_image.data()) };
        }

        d.draw_text(
            "Left click: paint / pick color   |   Right drag: orbit camera",
            260,
            screen_height - 25,
            10,
            Color::RAYWHITE,
        );
        d.draw_fps(screen_width - 90, 15);

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // UnloadModel / UnloadImage / UnloadTexture / CloseWindow are handled by RAII drops.
    //--------------------------------------------------------------------------------------
}

//----------------------------------------------------------------------------------
// Module Functions Definition
//----------------------------------------------------------------------------------

// Builds a new primitive shape model that shares the canvas texture, and recomputes the
// transformed bounding box used for ray testing (the caller's old model drops when replaced)
fn change_shape(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    bbox: &mut BoundingBox,
    current_shape: &mut ShapeType,
    new_shape: ShapeType,
    canvas_texture: &Texture2D,
) -> Model {
    // UnloadModel(*model) happens when the returned Model replaces the caller's old one

    let mesh = match new_shape {
        ShapeType::Sphere => Mesh::gen_mesh_sphere(thread, 1.5, 32, 32),
        ShapeType::Cube => Mesh::gen_mesh_cube(thread, 2.2, 2.2, 2.2),
        ShapeType::Cylinder => Mesh::gen_mesh_cylinder(thread, 1.2, 2.5, 24),
        ShapeType::Torus => Mesh::gen_mesh_torus(thread, 0.6, 1.6, 24, 36),
        // No default arm: the match over ShapeType is exhaustive
    };

    // SAFETY: make_weak hands the generated mesh to the Model, which frees it in UnloadModel on drop.
    let mut model = rl
        .load_model_from_mesh(thread, unsafe { mesh.make_weak() })
        .unwrap();

    // GenMeshCylinder builds upward from y = 0; shift it down to center on the origin
    if new_shape == ShapeType::Cylinder {
        model.set_transform(&Matrix::translate(0.0, -1.25, 0.0));
    }

    model.materials_mut()[0].set_material_texture(MATERIAL_MAP_ALBEDO, canvas_texture);

    let mut bounds = model.meshes()[0].get_mesh_bounding_box(); // `box` is a Rust keyword
    bounds.min = bounds.min.transform(*model.transform());
    bounds.max = bounds.max.transform(*model.transform());
    *bbox = bounds;

    *current_shape = new_shape;

    model
}

// Raycasts against the model's mesh triangles and returns the UV coordinate of the
// closest hit, interpolated from the hit triangle's vertices with barycentric weights
fn get_mesh_hit_uv(ray: Ray, model: &Model, bbox: BoundingBox, out_uv: &mut Vector2) -> bool {
    if !bbox.get_ray_collision_box(ray).hit {
        return false; // Fast reject
    }

    let mesh = &model.meshes()[0];
    let mut closest_distance = 1e9;
    let mut found = false;
    let mut hit_uv = Vector2::ZERO;

    for tri in 0..mesh.triangleCount as usize {
        let (i0, i1, i2);

        if !mesh.indices.is_null() {
            i0 = mesh.indices()[3 * tri] as usize;
            i1 = mesh.indices()[3 * tri + 1] as usize;
            i2 = mesh.indices()[3 * tri + 2] as usize;
        } else {
            (i0, i1, i2) = (3 * tri, 3 * tri + 1, 3 * tri + 2);
        }

        // vertices() is a typed &[Vector3], so one index replaces the C's three float reads
        let a = mesh.vertices()[i0].transform(*model.transform());
        let b = mesh.vertices()[i1].transform(*model.transform());
        let c = mesh.vertices()[i2].transform(*model.transform());

        let hit = get_ray_collision_triangle(ray, a, b, c);

        if hit.hit && (hit.distance < closest_distance) {
            closest_distance = hit.distance;
            found = true;

            let uv_a = mesh.texcoords()[i0];
            let uv_b = mesh.texcoords()[i1];
            let uv_c = mesh.texcoords()[i2];

            let w = Vector3::barycenter(hit.point, a, b, c);

            hit_uv.x = w.x * uv_a.x + w.y * uv_b.x + w.z * uv_c.x;
            hit_uv.y = w.x * uv_a.y + w.y * uv_b.y + w.z * uv_c.y;

            // Wrap into [0, 1] in case of minor floating point drift at UV seams
            hit_uv.x -= hit_uv.x.floor();
            hit_uv.y -= hit_uv.y.floor();
        }
    }

    // out_uv is a &mut, so the C's NULL check is not needed
    if found {
        *out_uv = hit_uv;
    }

    found
}

// GuiToggle with raygui 5.1 semantics: true when the click flipped `active`.
// The raygui 5.0 that raylib-sys links always returns 0 from GuiToggle.
fn gui_toggle_changed(
    d: &mut impl RaylibDraw,
    bounds: Rectangle,
    text: &str,
    active: &mut bool,
) -> bool {
    let was_active = *active;
    d.gui_toggle(bounds, text, active);
    *active != was_active
}
