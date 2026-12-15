//! WS4b Tier-2 (updated WS5-prep): software-rendered shapes land the expected
//! pixels. Headless, no GPU. Uses the normalized `render_frame`, so probes are in
//! natural top-left coordinates with the drawn colors (no BGRA / Y-flip
//! compensation — `render_frame` handles both).
#![cfg(feature = "software_renderer")]
use raylib::prelude::*;
use raylib::test_harness::{assert_pixel, render_frame, with_headless};

// One `#[test]` per file: `with_headless` calls `InitWindow`, which raylib permits
// only once per process, so every probe shares a single headless context.
#[test]
fn shapes_render_expected_pixels() {
    with_headless(64, 64, |rl, thread| {
        let img = render_frame(rl, thread, |d| {
            d.clear_background(Color::BLACK);
            d.draw_rectangle(8, 8, 16, 16, Color::RED); // solid red block, screen (8..23, 8..23)
            d.draw_circle(48, 48, 8.0, Color::GREEN); // green disc, screen centre (48,48)
            d.draw_line(0, 0, 63, 0, Color::BLUE); // top edge blue, screen y≈0
            // raylib 6.2: thick outline grows inward from the radius (ring 6..10).
            d.draw_circle_lines_ex(Vector2::new(16.0, 48.0), 10.0, 4.0, Color::MAGENTA);
            // raylib 6.2: per-vertex colors; one color makes a solid, probe-able fill.
            d.draw_triangle_gradient(
                Vector2::new(46.0, 4.0),
                Vector2::new(36.0, 20.0),
                Vector2::new(56.0, 20.0),
                Color::YELLOW,
                Color::YELLOW,
                Color::YELLOW,
            );
        });

        // Background: well outside every primitive.
        assert_pixel(&img, 40, 20, Color::BLACK, 8);

        // Rectangle interior reads back as the drawn red.
        assert_pixel(&img, 16, 16, Color::RED, 16);

        // Circle centre reads back as the drawn green.
        assert_pixel(&img, 48, 48, Color::GREEN, 16);

        // Top-edge line reads back as the drawn blue. rlsw places the topmost line
        // one row in, so probe screen y=1 rather than y=0.
        assert_pixel(&img, 32, 1, Color::BLUE, 16);

        // Thick circle outline: the ring is drawn, the centre stays empty.
        assert_pixel(&img, 24, 48, Color::MAGENTA, 16);
        assert_pixel(&img, 16, 48, Color::BLACK, 8);

        // Gradient triangle centroid.
        assert_pixel(&img, 46, 15, Color::YELLOW, 16);
    });
}
