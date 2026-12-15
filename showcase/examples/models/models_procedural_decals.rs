/*******************************************************************************************
 *
 *   raylib [models] example - procedural decals
 *
 *   Example demonstrates projecting decals onto a 3D mesh surface by transforming the
 *   mesh's own triangles into the decal's local space and clipping them against a box,
 *   using only procedurally generated geometry and textures (no external resource files)
 *
 *   NOTE: This is the same clip-space decal projection idea used by models_decals.c
 *   (in turn based on three.js' DecalGeometry), applied here to a generated mesh and
 *   generated textures instead of a loaded model, so the example is fully self-contained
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
const MAX_DECALS: usize = 256;

//--------------------------------------------------------------------------------------
// Types and Structures Definition
//--------------------------------------------------------------------------------------

// Growable triangle-soup buffer used while building a clipped decal mesh
// (each Vec tracks its own vertexCount and vertexCapacity)
#[derive(Default)]
struct MeshBuilder {
    vertices: Vec<Vector3>,
    uvs: Vec<Vector2>,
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
        .msaa_4x()
        .size(screen_width, screen_height)
        .title("raylib [models] example - procedural decals")
        .build();

    let mut camera = Camera3D::perspective(
        Vector3::new(0.0, 2.5, 5.0), // Camera position
        Vector3::new(0.0, 0.0, 0.0), // Camera looking at point
        Vector3::new(0.0, 1.0, 0.0), // Camera up vector (rotation towards target)
        45.0,                        // Camera field-of-view Y
    );

    // Target model: a procedurally generated knot with a checkerboard skin
    // SAFETY: make_weak hands the generated mesh to the Model, which frees it in UnloadModel on drop.
    let torus_mesh = unsafe { Mesh::gen_mesh_torus(&thread, 0.8, 1.8, 32, 64).make_weak() };
    let mut model = rl.load_model_from_mesh(&thread, torus_mesh).unwrap();

    // SAFETY: GenImageChecked returns a freshly allocated Image; from_raw makes it the sole owner,
    // freed once by UnloadImage on drop. (Image::gen_image_checked needs a feature the showcase lacks.)
    let checker_image = unsafe {
        Image::from_raw(ffi::GenImageChecked(
            512,
            512,
            32,
            32,
            Color::LIGHTGRAY,
            Color::GRAY,
        ))
    };
    let model_texture = rl.load_texture_from_image(&thread, &checker_image).unwrap();
    drop(checker_image); // UnloadImage
    model_texture.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_BILINEAR);
    model.materials_mut()[0].set_material_texture(MATERIAL_MAP_ALBEDO, &model_texture);

    let model_bbox = model.meshes()[0].get_mesh_bounding_box();
    camera.target = model_bbox.min.lerp(model_bbox.max, 0.5);

    let model_size = (model_bbox.max.x - model_bbox.min.x)
        .abs()
        .min((model_bbox.max.y - model_bbox.min.y).abs())
        .min((model_bbox.max.z - model_bbox.min.z).abs());

    let decal_size = model_size * 0.35;
    let decal_offset = 0.01;

    // Translucent cube previewing where the next decal will land
    // SAFETY: make_weak hands the generated mesh to the Model, which frees it in UnloadModel on drop.
    let cube_mesh =
        unsafe { Mesh::gen_mesh_cube(&thread, decal_size, decal_size, decal_size).make_weak() };
    let mut placement_cube = rl.load_model_from_mesh(&thread, cube_mesh).unwrap();
    *placement_cube.materials_mut()[0].maps_mut()[0].color_mut() = Color::LIME;

    // Decal texture: a procedurally drawn target/bullseye, no image file needed
    // SAFETY: GenImageColor returns a freshly allocated Image; from_raw makes it the sole owner.
    let mut decal_image = unsafe { Image::from_raw(ffi::GenImageColor(128, 128, Color::BLANK)) };
    decal_image.draw_circle(64, 64, 60, Color::RED);
    decal_image.draw_circle(64, 64, 45, Color::WHITE);
    decal_image.draw_circle(64, 64, 30, Color::RED);
    decal_image.draw_circle(64, 64, 15, Color::YELLOW);

    let decal_texture = rl.load_texture_from_image(&thread, &decal_image).unwrap();
    drop(decal_image); // UnloadImage
    decal_texture.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_BILINEAR);

    let mut decal_material = rl.load_material_default(&thread);
    decal_material.set_material_texture(MATERIAL_MAP_ALBEDO, &decal_texture);
    *decal_material.maps_mut()[MATERIAL_MAP_ALBEDO as usize].color_mut() = Color::RAYWHITE;

    let mut show_model = true;
    let mut decals: Vec<Model> = Vec::with_capacity(MAX_DECALS); // decalCount is decals.len()

    rl.set_target_fps(60);
    let mut viewer = SourceViewer::for_current_example();
    //--------------------------------------------------------------------------------------

    // Main game loop
    while !rl.window_should_close()
    // Detect window close button or ESC key
    {
        // Update
        //----------------------------------------------------------------------------------
        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) {
            camera.update_camera(CameraMode::CAMERA_THIRD_PERSON);
        }

        // Cast a ray from the mouse and keep the closest point it hits on the model
        let ray = rl.get_screen_to_world_ray(rl.get_mouse_position(), camera);
        let mut collision = RayCollision::default();

        if model_bbox.get_ray_collision_box(ray).hit && (decals.len() < MAX_DECALS) {
            for m in 0..model.meshes().len() {
                // SAFETY: by-value FFI call; the mesh is live (owned by model for this whole
                // block) and raylib only reads its arrays within the mesh's own counts.
                let mesh_hit: RayCollision = unsafe {
                    ffi::GetRayCollisionMesh(
                        ray.into(),
                        *model.meshes()[m].as_ref(),
                        *model.transform(),
                    )
                }
                .into();
                if mesh_hit.hit && (!collision.hit || (mesh_hit.distance < collision.distance)) {
                    collision = mesh_hit;
                }
            }
        }

        // Project a new decal at the hit point, facing along the surface normal
        if collision.hit
            && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && (decals.len() < MAX_DECALS)
        {
            let look_target = collision.point + collision.normal;
            let mut splat =
                Matrix::look_at(collision.point, look_target, Vector3::new(0.0, 1.0, 0.0));
            splat *=
                Matrix::rotate_z(DEG2RAD as f32 * rl.get_random_value::<i32>(-180..=180) as f32);

            let decal_mesh = gen_mesh_decal(&thread, &model, splat, decal_size, decal_offset);

            if let Some(decal_mesh) = decal_mesh {
                // SAFETY: make_weak hands the built mesh to the Model, which frees it in UnloadModel on drop.
                let mut decal = rl
                    .load_model_from_mesh(&thread, unsafe { decal_mesh.make_weak() })
                    .unwrap();
                *decal.materials_mut()[0].maps_mut()[0] = *decal_material.maps()[0];
                decals.push(decal);
            }
        }
        viewer.update(&mut rl, &thread);
        //----------------------------------------------------------------------------------

        // Draw
        //----------------------------------------------------------------------------------
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::RAYWHITE);

        {
            let mut d3 = d.begin_mode3D(camera);

            if show_model {
                d3.draw_model(&model, Vector3::ZERO, 1.0, Color::WHITE);
            }

            #[expect(
                clippy::needless_range_loop,
                reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
            )]
            for i in 0..decals.len() {
                d3.draw_model(&decals[i], Vector3::ZERO, 1.0, Color::WHITE);
            }

            // Preview cube at the surface point currently under the mouse
            if collision.hit {
                let look_target = collision.point + collision.normal;
                let splat =
                    Matrix::look_at(collision.point, look_target, Vector3::new(0.0, 1.0, 0.0));
                placement_cube.set_transform(&splat.invert());
                d3.draw_model(&placement_cube, Vector3::ZERO, 1.0, Color::WHITE.alpha(0.5));
            }

            d3.draw_grid(10, 1.0);
        }

        // Vertex/triangle counts: base model vs total once decal geometry is added
        let (mut base_vertices, mut base_triangles) = (0, 0);
        for i in 0..model.meshes().len() {
            base_vertices += model.meshes()[i].vertexCount;
            base_triangles += model.meshes()[i].triangleCount;
        }

        let (mut total_vertices, mut total_triangles) = (base_vertices, base_triangles);
        #[expect(
            clippy::needless_range_loop,
            reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loop"
        )]
        for i in 0..decals.len() {
            total_vertices += decals[i].meshes()[0].vertexCount;
            total_triangles += decals[i].meshes()[0].triangleCount;
        }

        let stat_x = screen_width - 280;
        d.draw_text("Vertices", stat_x + 90, 10, 10, Color::LIME);
        d.draw_text("Triangles", stat_x + 180, 10, 10, Color::LIME);
        d.draw_text("Base Model", stat_x, 25, 10, Color::LIME);
        d.draw_text(
            &format!("{base_vertices}"),
            stat_x + 90,
            25,
            10,
            Color::LIME,
        );
        d.draw_text(
            &format!("{base_triangles}"),
            stat_x + 180,
            25,
            10,
            Color::LIME,
        );
        d.draw_text("TOTAL", stat_x, 40, 10, Color::LIME);
        d.draw_text(
            &format!("{total_vertices}"),
            stat_x + 90,
            40,
            10,
            Color::LIME,
        );
        d.draw_text(
            &format!("{total_triangles}"),
            stat_x + 180,
            40,
            10,
            Color::LIME,
        );

        if d.gui_button(
            Rectangle::new(10.0, screen_height as f32 - 80.0, 100.0, 40.0),
            if show_model {
                "Hide Model"
            } else {
                "Show Model"
            },
        ) {
            show_model = !show_model;
        }

        if d.gui_button(
            Rectangle::new(120.0, screen_height as f32 - 80.0, 100.0, 40.0),
            "Clear Decals",
        ) {
            decals.clear(); // UnloadModel() on each decal happens as the Vec drops them
        }

        d.draw_text(
            "Left click: place decal   |   Right drag: orbit camera",
            10,
            screen_height - 25,
            10,
            Color::DARKGRAY,
        );
        d.draw_fps(10, 10);

        viewer.draw(&mut d);
        //----------------------------------------------------------------------------------
    }

    // De-Initialization
    //--------------------------------------------------------------------------------------
    // UnloadModel / UnloadTexture / CloseWindow are handled by RAII drops.
    //--------------------------------------------------------------------------------------
}

//----------------------------------------------------------------------------------
// Module Functions Definition
//----------------------------------------------------------------------------------

// Appends a triangle to a growable mesh builder buffer (the Vec grows itself, so the
// C's fixed-size MemAlloc/memcpy/MemFree chunk growth is not needed)
fn add_triangle_to_mesh_builder(mb: &mut MeshBuilder, v0: Vector3, v1: Vector3, v2: Vector3) {
    mb.vertices.extend_from_slice(&[v0, v1, v2]);
}

// FreeMeshBuilder() has no Rust port: a MeshBuilder's Vecs free themselves on drop

// Converts a mesh builder's triangle soup into a standard uploaded raylib Mesh
// (Mesh::gen_mesh copies the buffers into raylib-allocated arrays and calls UploadMesh)
fn build_mesh(thread: &RaylibThread, mb: &MeshBuilder) -> Mesh {
    Mesh::gen_mesh(&mb.vertices, &mb.uvs).build(thread).unwrap()
}

// Clips the segment [v0, v1] against the plane p.x = s, returning the intersection point
fn clip_segment(v0: Vector3, v1: Vector3, p: Vector3, s: f32) -> Vector3 {
    let d0 = v0.dot(p) - s;
    let d1 = v1.dot(p) - s;
    let t = d0 / (d0 - d1);

    v0.lerp(v1, t)
}

// Builds a decal mesh: the model's triangles are transformed into the decal's local space
// (so the decal sits at the origin, facing +Z) and clipped against a decalSize-sided box,
// following the same clip-space projection idea used by engines' decal systems (and by
// three.js' DecalGeometry, which the technique is commonly traced back to). What's left
// after clipping becomes the decal's own small mesh, UV-mapped from its local coordinates
#[expect(
    clippy::needless_range_loop,
    reason = "C-parity: mirrors the C for (i = 0; i < n; i++) indexed loops"
)]
fn gen_mesh_decal(
    thread: &RaylibThread,
    model: &Model,
    projection: Matrix,
    decal_size: f32,
    decal_offset: f32,
) -> Option<Mesh> {
    let inv_proj = projection.invert();
    let mut mesh_builders: [MeshBuilder; 2] = Default::default();
    let mut mb_index = 0;

    // Gather triangles that land anywhere near the decal box; this is a loose, cheap
    // pre-filter meant to skip most of the model, the precise clip happens below
    for mesh_index in 0..model.meshes().len() {
        let mesh = &model.meshes()[mesh_index];

        for tri in 0..mesh.triangleCount as usize {
            let mut vertices = [Vector3::ZERO; 3];

            // vertices() is a typed &[Vector3], so one index replaces the C's three float reads
            if mesh.indices.is_null() {
                for v in 0..3 {
                    vertices[v] = mesh.vertices()[3 * tri + v];
                }
            } else {
                for v in 0..3 {
                    let idx = mesh.indices()[3 * tri + v] as usize;
                    vertices[v] = mesh.vertices()[idx];
                }
            }

            let mut inside_count = 0;
            for i in 0..3 {
                let v = vertices[i].transform(projection);
                if (v.x.abs() < decal_size)
                    || (v.y.abs() <= decal_size)
                    || (v.z.abs() <= decal_size)
                {
                    inside_count += 1;
                }
                vertices[i] = v;
            }

            if inside_count > 0 {
                add_triangle_to_mesh_builder(
                    &mut mesh_builders[mb_index],
                    vertices[0],
                    vertices[1],
                    vertices[2],
                );
            }
        }
    }

    // Clip the surviving triangles against each of the decal box's 6 faces in turn
    let planes = [
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(-1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, -1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
        Vector3::new(0.0, 0.0, -1.0),
    ];

    for face in 0..6 {
        mb_index = 1 - mb_index;

        // Taken by value: Rust cannot hold a shared and a mutable borrow into one array
        let in_mesh = std::mem::take(&mut mesh_builders[1 - mb_index]);
        let out_mesh = &mut mesh_builders[mb_index];

        out_mesh.vertices.clear();
        let s = 0.5 * decal_size;

        for i in (0..in_mesh.vertices.len()).step_by(3) {
            let [mut n_v1, mut n_v2, mut n_v3, mut n_v4] = [Vector3::ZERO; 4];

            let d1 = in_mesh.vertices[i].dot(planes[face]) - s;
            let d2 = in_mesh.vertices[i + 1].dot(planes[face]) - s;
            let d3 = in_mesh.vertices[i + 2].dot(planes[face]) - s;

            let v1_out = d1 > 0.0;
            let v2_out = d2 > 0.0;
            let v3_out = d3 > 0.0;
            let total = v1_out as i32 + v2_out as i32 + v3_out as i32;

            match total {
                0 => {
                    // Whole triangle is inside this face, keep it as-is
                    add_triangle_to_mesh_builder(
                        out_mesh,
                        in_mesh.vertices[i],
                        in_mesh.vertices[i + 1],
                        in_mesh.vertices[i + 2],
                    );
                }
                1 => {
                    // One corner is outside; clip it off, turning the triangle into a quad
                    if v1_out {
                        n_v1 = in_mesh.vertices[i + 1];
                        n_v2 = in_mesh.vertices[i + 2];
                        n_v3 = clip_segment(in_mesh.vertices[i], n_v1, planes[face], s);
                        n_v4 = clip_segment(in_mesh.vertices[i], n_v2, planes[face], s);
                    }

                    if v2_out {
                        n_v1 = in_mesh.vertices[i];
                        n_v2 = in_mesh.vertices[i + 2];
                        n_v3 = clip_segment(in_mesh.vertices[i + 1], n_v1, planes[face], s);
                        n_v4 = clip_segment(in_mesh.vertices[i + 1], n_v2, planes[face], s);

                        add_triangle_to_mesh_builder(out_mesh, n_v3, n_v2, n_v1);
                        add_triangle_to_mesh_builder(out_mesh, n_v2, n_v3, n_v4);
                        continue; // C: break out of the switch; nothing follows it in the loop
                    }

                    if v3_out {
                        n_v1 = in_mesh.vertices[i];
                        n_v2 = in_mesh.vertices[i + 1];
                        n_v3 = clip_segment(in_mesh.vertices[i + 2], n_v1, planes[face], s);
                        n_v4 = clip_segment(in_mesh.vertices[i + 2], n_v2, planes[face], s);
                    }

                    add_triangle_to_mesh_builder(out_mesh, n_v1, n_v2, n_v3);
                    add_triangle_to_mesh_builder(out_mesh, n_v4, n_v3, n_v2);
                }
                2 => {
                    // Two corners are outside; only the small corner near the surviving vertex remains
                    if !v1_out {
                        n_v1 = in_mesh.vertices[i];
                        n_v2 = clip_segment(n_v1, in_mesh.vertices[i + 1], planes[face], s);
                        n_v3 = clip_segment(n_v1, in_mesh.vertices[i + 2], planes[face], s);
                        add_triangle_to_mesh_builder(out_mesh, n_v1, n_v2, n_v3);
                    }

                    if !v2_out {
                        n_v1 = in_mesh.vertices[i + 1];
                        n_v2 = clip_segment(n_v1, in_mesh.vertices[i + 2], planes[face], s);
                        n_v3 = clip_segment(n_v1, in_mesh.vertices[i], planes[face], s);
                        add_triangle_to_mesh_builder(out_mesh, n_v1, n_v2, n_v3);
                    }

                    if !v3_out {
                        n_v1 = in_mesh.vertices[i + 2];
                        n_v2 = clip_segment(n_v1, in_mesh.vertices[i], planes[face], s);
                        n_v3 = clip_segment(n_v1, in_mesh.vertices[i + 1], planes[face], s);
                        add_triangle_to_mesh_builder(out_mesh, n_v1, n_v2, n_v3);
                    }
                }
                _ => {
                    // All 3 corners are outside this face, the triangle is fully clipped away
                }
            }
        }
    }

    let final_mesh = &mut mesh_builders[mb_index];
    let mut decal_mesh = None; // C: an empty { 0 } Mesh

    if !final_mesh.vertices.is_empty() {
        final_mesh.uvs = vec![Vector2::ZERO; final_mesh.vertices.len()];

        for i in 0..final_mesh.vertices.len() {
            // Clipped coordinates run roughly (-decalSize/2 .. decalSize/2); remap to (0..1)
            final_mesh.uvs[i].x = final_mesh.vertices[i].x / decal_size + 0.5;
            final_mesh.uvs[i].y = final_mesh.vertices[i].y / decal_size + 0.5;

            // Nudge slightly along the normal so the decal doesn't z-fight with the surface
            final_mesh.vertices[i].z -= decal_offset;
            final_mesh.vertices[i] = final_mesh.vertices[i].transform(inv_proj);
        }

        decal_mesh = Some(build_mesh(thread, final_mesh));
    }

    // FreeMeshBuilder() x2: both mesh_builders drop when this function returns

    decal_mesh
}
