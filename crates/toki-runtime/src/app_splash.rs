use std::path::{Path, PathBuf};
use std::time::Duration;

use toki_core::graphics::image::load_image_rgba8_from_bytes;
use toki_core::sprite::SpriteSheetMeta;
use toki_core::text::{TextAnchor, TextItem, TextStyle, TextWeight};

use super::{
    first_existing_path, App, RuntimeLaunchOptions, RuntimeSplashOptions,
    COMMUNITY_SPLASH_BRANDING_TEXT, COMMUNITY_SPLASH_LOGO_PNG, COMMUNITY_SPLASH_MAX_DURATION_MS,
    COMMUNITY_SPLASH_MIN_DURATION_MS, COMMUNITY_SPLASH_VERSION_TEXT,
    SPLASH_BRANDING_VERSION_GAP_PX, SPLASH_LOGO_HEIGHT, SPLASH_LOGO_WIDTH,
    SPLASH_TEXT_HORIZONTAL_PADDING_PX, SPLASH_TEXT_LINE_HEIGHT_MULTIPLIER,
    SPLASH_VERSION_DEFAULT_SIZE_PX, SPLASH_VERSION_MIN_SIZE_PX,
};

// Frame zero is the resting logo. The remaining frames play once in row order.
const SPLASH_SHEET: SpriteSheetMeta = SpriteSheetMeta {
    frame_size: (256, 216),
    sheet_size: (1536, 864),
    frame_count: 24,
};

fn splash_frame_index(elapsed: Duration) -> u32 {
    const WINK_START_MS: u128 = 1200;
    const FRAME_MS: u128 = 40;
    let Some(offset) = elapsed.as_millis().checked_sub(WINK_START_MS) else {
        return 0;
    };
    let frame = 1 + offset / FRAME_MS;
    if frame < u128::from(SPLASH_SHEET.frame_count) {
        frame as u32
    } else {
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SplashPolicy {
    Community,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ResolvedSplashConfig {
    pub(super) duration: Duration,
    pub(super) show_branding: bool,
}

impl SplashPolicy {
    pub(super) fn resolve(self, requested: &RuntimeSplashOptions) -> ResolvedSplashConfig {
        match self {
            Self::Community => {
                if !requested.show_branding {
                    tracing::warn!(
                        "Splash branding cannot be disabled in Community bundle; forcing branding ON"
                    );
                }
                let clamped_duration = requested.duration_ms.clamp(
                    COMMUNITY_SPLASH_MIN_DURATION_MS,
                    COMMUNITY_SPLASH_MAX_DURATION_MS,
                );
                ResolvedSplashConfig {
                    duration: Duration::from_millis(clamped_duration),
                    show_branding: true,
                }
            }
        }
    }
}

impl App {
    #[cfg(test)]
    pub(super) fn projection_view_size(
        parameters: toki_core::math::projection::ProjectionParameter,
    ) -> glam::Vec2 {
        glam::Vec2::new(
            parameters.desired_width.max(1) as f32,
            parameters.desired_height.max(1) as f32,
        )
    }

    pub(super) fn centered_logo_origin_for_view(
        view_size: glam::Vec2,
        logo_size: glam::UVec2,
    ) -> glam::IVec2 {
        let x = ((view_size.x - logo_size.x as f32) * 0.5).floor() as i32;
        let y = ((view_size.y - logo_size.y as f32) * 0.5).floor() as i32;
        glam::IVec2::new(x, y)
    }

    pub(super) fn splash_branding_positions(
        view_size: glam::Vec2,
        splash_logo_loaded: bool,
        logo_origin: glam::IVec2,
        logo_size: glam::UVec2,
        branding_style: &TextStyle,
        version_style: &TextStyle,
    ) -> (glam::Vec2, glam::Vec2) {
        let branding_height = branding_style.size_px * SPLASH_TEXT_LINE_HEIGHT_MULTIPLIER;
        let version_height = version_style.size_px * SPLASH_TEXT_LINE_HEIGHT_MULTIPLIER;
        let total_block_height = branding_height + SPLASH_BRANDING_VERSION_GAP_PX + version_height;
        let max_branding_top = (view_size.y - total_block_height - 4.0).max(0.0);
        let branding_position = if splash_logo_loaded {
            glam::Vec2::new(
                view_size.x * 0.5,
                (logo_origin.y as f32 + logo_size.y as f32 + 8.0).min(max_branding_top),
            )
        } else {
            glam::Vec2::new(view_size.x * 0.5, (view_size.y * 0.5).min(max_branding_top))
        };
        let version_position = glam::Vec2::new(
            branding_position.x,
            branding_position.y + branding_height + SPLASH_BRANDING_VERSION_GAP_PX,
        );
        (branding_position, version_position)
    }

    pub(super) fn fitted_splash_version_style(view_width: f32, content: &str) -> TextStyle {
        let available_width = (view_width - SPLASH_TEXT_HORIZONTAL_PADDING_PX).max(1.0);
        let char_count = content.chars().count().max(1) as f32;
        let max_size_for_width = available_width / (char_count * 0.55);
        let size_px = if max_size_for_width < SPLASH_VERSION_MIN_SIZE_PX {
            max_size_for_width.max(1.0)
        } else {
            max_size_for_width.min(SPLASH_VERSION_DEFAULT_SIZE_PX)
        };
        TextStyle {
            font_family: "Sans".to_string(),
            size_px,
            weight: TextWeight::Normal,
            ..TextStyle::default()
        }
    }

    pub(super) fn render_startup_splash(&mut self, elapsed: Duration) {
        let logo_size = glam::UVec2::new(SPLASH_LOGO_WIDTH, SPLASH_LOGO_HEIGHT);
        let presentation = self.rendering.viewport_presentation();
        let logical_view_size = presentation.logical_viewport_size();
        let logo_origin = Self::centered_logo_origin_for_view(logical_view_size, logo_size);
        self.rendering.update_projection(glam::Mat4::IDENTITY);
        self.rendering.set_tilemap_render_enabled(false);
        self.rendering.clear_sprites();
        self.rendering.clear_text_items();
        self.rendering.clear_debug_shapes();
        self.rendering.finalize_debug_shapes();
        if self.render_coordinator.splash_logo_loaded {
            self.rendering.add_sprite(
                SPLASH_SHEET.uv_rect(splash_frame_index(elapsed)),
                logo_origin,
                logo_size,
                false,
            );
        }
        if self.render_coordinator.splash_config.show_branding {
            let ui_scale = presentation.runtime_ui_scale_factor();
            let branding_style = TextStyle {
                font_family: "Sans".to_string(),
                size_px: (32.0 * ui_scale).max(3.0),
                weight: TextWeight::Bold,
                ..TextStyle::default()
            };
            let surface_view_size = presentation.surface_viewport_size();
            let viewport_origin = presentation.surface_viewport_origin();
            let surface_logo_size = glam::UVec2::new(
                (logo_size.x as f32 * presentation.layout.resolved_scale)
                    .round()
                    .max(1.0) as u32,
                (logo_size.y as f32 * presentation.layout.resolved_scale)
                    .round()
                    .max(1.0) as u32,
            );
            let surface_logo_origin =
                Self::centered_logo_origin_for_view(surface_view_size, surface_logo_size);
            let version_style = Self::fitted_splash_version_style(
                surface_view_size.x,
                COMMUNITY_SPLASH_VERSION_TEXT,
            );
            let version_style = TextStyle {
                size_px: (version_style.size_px * ui_scale).max(3.0),
                ..version_style
            };
            let (branding_position, version_position) = Self::splash_branding_positions(
                surface_view_size,
                self.render_coordinator.splash_logo_loaded,
                surface_logo_origin,
                surface_logo_size,
                &branding_style,
                &version_style,
            );
            self.rendering.add_text_item(
                TextItem::new_screen(
                    COMMUNITY_SPLASH_BRANDING_TEXT,
                    branding_position + viewport_origin,
                    branding_style,
                )
                .with_anchor(TextAnchor::TopCenter)
                .with_layer(10),
            );
            self.rendering.add_text_item(
                TextItem::new_screen(
                    COMMUNITY_SPLASH_VERSION_TEXT,
                    version_position + viewport_origin,
                    version_style,
                )
                .with_max_width((surface_view_size.x - SPLASH_TEXT_HORIZONTAL_PADDING_PX).max(1.0))
                .with_anchor(TextAnchor::TopCenter)
                .with_layer(10),
            );
        }
        if let Err(error) = self.rendering.draw() {
            tracing::error!("Failed to render startup splash: {error}");
        }
    }

    pub(super) fn restore_runtime_sprite_texture_after_splash(&mut self) {
        if let Some(path) = &self.render_coordinator.post_splash_sprite_texture_path {
            if let Err(error) = self.rendering.load_sprite_texture(path.clone()) {
                tracing::warn!(
                    "Failed to restore sprite texture '{}' after splash: {}",
                    path.display(),
                    error
                );
            }
            return;
        }

        tracing::warn!(
            "No post-splash sprite texture path available; keeping current sprite texture"
        );
    }

    pub(super) fn resolve_post_splash_sprite_texture_path(
        launch_options: &RuntimeLaunchOptions,
        content_root: Option<&Path>,
    ) -> Option<PathBuf> {
        if let Some(root) = content_root {
            let (_, sprite_texture) = Self::project_texture_paths(root);
            if sprite_texture.is_some() {
                return sprite_texture;
            }
        }

        if let Some(project_path) = &launch_options.project_path {
            let (_, sprite_texture) = Self::project_texture_paths(project_path);
            if sprite_texture.is_some() {
                return sprite_texture;
            }
        }

        first_existing_path(&[
            PathBuf::from("assets/creatures.png"),
            PathBuf::from("assets/sprites/creatures.png"),
        ])
    }

    pub(super) fn initialize_splash_resources(&mut self) {
        self.render_coordinator.splash_config = self
            .startup
            .splash_policy
            .resolve(&self.launch_options.splash);
        if let Ok(decoded_logo) = load_image_rgba8_from_bytes(COMMUNITY_SPLASH_LOGO_PNG) {
            if let Err(error) = self.rendering.load_sprite_texture_rgba8(&decoded_logo) {
                tracing::warn!(
                    "Failed to load embedded startup logo texture (splash will render branding-only): {}",
                    error
                );
                self.render_coordinator.splash_logo_loaded = false;
            } else {
                self.render_coordinator.splash_logo_loaded = true;
            }
        } else {
            tracing::warn!(
                "Failed to decode embedded startup logo bytes; splash will render branding-only"
            );
            self.render_coordinator.splash_logo_loaded = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_wink_plays_once_even_on_long_splashes() {
        let frame = |ms| splash_frame_index(Duration::from_millis(ms));
        assert_eq!(frame(0), 0);
        assert_eq!(frame(1199), 0);
        assert_eq!(frame(1200), 1);
        assert_eq!(frame(1240), 2);
        assert_eq!(frame(2119), SPLASH_SHEET.frame_count - 1);
        assert_eq!(frame(2120), 0);
        assert_eq!(frame(4400), 0);
        assert_eq!(frame(9999), 0);
    }

    #[test]
    fn splash_sheet_matches_embedded_logo() {
        let image = load_image_rgba8_from_bytes(COMMUNITY_SPLASH_LOGO_PNG).unwrap();
        assert_eq!((image.width, image.height), SPLASH_SHEET.sheet_size);
        let (width, height) = SPLASH_SHEET.frame_size;
        assert_eq!(image.width % width, 0);
        assert_eq!(image.height % height, 0);
        assert_eq!(
            (image.width / width) * (image.height / height),
            SPLASH_SHEET.frame_count
        );
    }
}
