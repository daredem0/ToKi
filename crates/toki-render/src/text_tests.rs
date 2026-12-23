use super::prepare::shape_text;
use super::{
    apply_anchor, borrowed_buffer_key, estimate_text_size, make_buffer_key, measure_buffer_size,
    prune_cached_buffers, to_screen_position, CachedTextBuffer,
};
use glyphon::FontSystem;
use toki_core::text::{TextAnchor, TextItem, TextSpace, TextStyle};

#[test]
fn apply_anchor_center_offsets_by_half_size() {
    let anchored = apply_anchor(
        glam::Vec2::new(100.0, 100.0),
        glam::Vec2::new(40.0, 20.0),
        TextAnchor::Center,
    );
    assert_eq!(anchored, glam::Vec2::new(80.0, 90.0));
}

#[test]
fn estimate_text_size_uses_max_width_for_wrapping() {
    let item = TextItem::new_screen(
        "A very long line",
        glam::Vec2::ZERO,
        TextStyle {
            size_px: 20.0,
            ..TextStyle::default()
        },
    )
    .with_max_width(40.0);
    let size = estimate_text_size(&item);
    assert!(size.x <= 40.0);
    assert!(size.y > 25.0);
}

#[test]
fn to_screen_position_passes_screen_space_directly() {
    let item = TextItem::new_screen("HUD", glam::Vec2::new(8.0, 12.0), TextStyle::default());
    let screen = to_screen_position(&item, glam::Mat4::IDENTITY, 320.0, 180.0)
        .expect("screen-space text should map directly");
    assert_eq!(screen, glam::Vec2::new(8.0, 12.0));
}

#[test]
fn to_screen_position_projects_world_space_coordinates() {
    let mut item = TextItem::new_world("NPC", glam::Vec2::ZERO, TextStyle::default());
    item.space = TextSpace::World;
    let screen = to_screen_position(&item, glam::Mat4::IDENTITY, 200.0, 100.0)
        .expect("origin should project into viewport");
    assert_eq!(screen, glam::Vec2::new(100.0, 50.0));
}

#[test]
fn buffer_key_ignores_position_and_color_for_layout_reuse() {
    let item_a = TextItem::new_screen(
        "FPS: 60",
        glam::Vec2::new(8.0, 8.0),
        TextStyle {
            color: [1.0, 1.0, 1.0, 1.0],
            ..TextStyle::default()
        },
    );
    let item_b = TextItem::new_screen(
        "FPS: 60",
        glam::Vec2::new(200.0, 120.0),
        TextStyle {
            color: [0.2, 1.0, 0.2, 1.0],
            ..TextStyle::default()
        },
    );

    let key_a = make_buffer_key(&item_a, 180.0, 320.0);
    let key_b = make_buffer_key(&item_b, 180.0, 320.0);
    assert_eq!(key_a, key_b);
    assert!(key_a.matches(borrowed_buffer_key(&item_b, 180.0, 320.0)));
}

#[test]
fn prune_cached_buffers_keeps_only_used_indices() {
    let style = TextStyle::default();
    let mut font_system = FontSystem::new();
    let item_a = TextItem::new_screen("A", glam::Vec2::ZERO, style.clone());
    let item_b = TextItem::new_screen("B", glam::Vec2::ZERO, style);
    let mut cached_buffers = vec![
        CachedTextBuffer {
            key: make_buffer_key(&item_a, 180.0, 320.0),
            buffer: shape_text(&mut font_system, &item_a, 180.0, 320.0),
        },
        CachedTextBuffer {
            key: make_buffer_key(&item_b, 180.0, 320.0),
            buffer: shape_text(&mut font_system, &item_b, 180.0, 320.0),
        },
    ];

    prune_cached_buffers(&mut cached_buffers, &[true, false]);

    assert_eq!(cached_buffers.len(), 1);
    assert_eq!(
        cached_buffers[0].key,
        make_buffer_key(&item_a, 180.0, 320.0)
    );
}

#[test]
fn buffer_key_into_owned_shares_content_allocation_on_clone() {
    let item = TextItem::new_screen("Shared", glam::Vec2::ZERO, TextStyle::default());
    let borrowed = borrowed_buffer_key(&item, 200.0, 100.0);
    let owned = borrowed.into_owned();
    let cloned = owned.clone();
    assert!(std::sync::Arc::ptr_eq(&owned.content, &cloned.content));
    assert!(std::sync::Arc::ptr_eq(
        &owned.font_family,
        &cloned.font_family
    ));
}

#[test]
fn measure_buffer_size_uses_actual_shaped_line_width() {
    let mut font_system = FontSystem::new();
    let style = TextStyle {
        size_px: 16.0,
        ..TextStyle::default()
    };
    let item = TextItem::new_screen("Powered by ToKi", glam::Vec2::ZERO, style.clone());
    let buffer = shape_text(&mut font_system, &item, 200., 100.);
    let measured = measure_buffer_size(&buffer);
    assert!(measured.x > 1.0);
    assert!(measured.y >= style.size_px * 1.25);
}

#[test]
fn preview_shares_runtime_shaping_wrapping_and_actual_anchors() {
    let mut preview = super::TextPreview::new();
    let mut item = TextItem::new_screen(
        "Kip’s voyage to the Belfry",
        glam::vec2(200., 40.),
        TextStyle {
            size_px: 16.,
            ..Default::default()
        },
    )
    .with_anchor(TextAnchor::TopCenter);
    let viewport = glam::vec2(640., 480.);
    let one = preview.measure(&item, viewport);
    assert_eq!(one.height, 20.);
    assert_eq!(one.center_x(), 200.);
    item.max_width = Some(70.);
    let wrapped = preview.measure(&item, viewport);
    assert!(wrapped.height > one.height);
    assert!(wrapped.width <= 70.);
    let mut ink = Vec::new();
    let rendered = preview.draw(&item, viewport, |x, y, color| {
        if color[3] > 0 {
            ink.push((x, y));
        }
    });
    assert_eq!(rendered, wrapped);
    assert!(ink.len() > 20);
    assert!(ink.iter().any(|&(_, y)| y >= 60));
}

#[test]
fn basic_and_advanced_text_render_without_any_installed_fonts() {
    let mut fonts = FontSystem::new_with_locale_and_db("en-US".into(), Default::default());
    let mut cache = glyphon::SwashCache::new();
    assert!(fonts.db().is_empty());
    for line in ["Buy a sword?", "Kip’s voyage"] {
        let item = TextItem::new_screen(line, glam::Vec2::ZERO, TextStyle::default());
        let buffer = shape_text(&mut fonts, &item, 320., 120.);
        let mut ink = 0;
        buffer.draw(
            &mut fonts,
            &mut cache,
            glyphon::Color::rgb(255, 255, 255),
            |_, _, _, _, color| {
                if color.a() > 0 {
                    ink += 1;
                }
            },
        );
        assert!(ink > 20, "no visible text for {line}");
        assert_eq!(fonts.db().len(), 1, "loaded another fallback for {line}");
    }
}

#[test]
fn shaping_preserves_a_loaded_font_without_registering_the_fallback() {
    let mut fonts = FontSystem::new_with_locale_and_db("en-US".into(), Default::default());
    fonts
        .db_mut()
        .load_font_data(epaint_default_fonts::HACK_REGULAR.to_vec());
    let face = fonts.db().faces().next().unwrap();
    let expected = face.id;
    let style = TextStyle {
        font_family: face.families[0].0.clone(),
        ..TextStyle::default()
    };
    let item = TextItem::new_screen("Kip", glam::Vec2::ZERO, style);
    let buffer = shape_text(&mut fonts, &item, 320., 120.);
    let glyphs = buffer.layout_runs().next().unwrap().glyphs;
    assert!(!glyphs.is_empty());
    assert!(glyphs.iter().all(|glyph| glyph.font_id == expected));
    assert_eq!(fonts.db().len(), 1);
}
