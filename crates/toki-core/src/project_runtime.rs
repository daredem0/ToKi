use crate::menu::{DialogThemeOverride, MenuSettings};
use crate::palette::{resolve_palette, Palette, PaletteMismatchStrategy, PaletteSize};
use crate::ui_layout::UiTheme;
use crate::FlagValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod controls;
pub use controls::{ActionKey, Controls};
pub mod viewport;
pub use viewport::{
    default_aspect_fit_percent, default_runtime_viewport_mode, IntegerScaleFactor,
    RuntimeViewportMode,
};

/// Controls how game logic timing is handled.
///
/// This affects how movement, animation, and other time-dependent systems behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TimingMode {
    /// Fixed timestep: game logic always runs at 60 FPS (16.67ms per tick).
    /// Deterministic - same inputs produce same outputs.
    /// Best for physics, networking, and replays.
    #[default]
    Fixed,
    /// Delta timestep: game logic scales with actual elapsed time.
    /// Movement and animation are multiplied by delta factor.
    /// Smoother on variable frame rates but non-deterministic.
    Delta,
}

/// Project preset defining default settings for different game types.
///
/// Each preset provides sensible defaults for resolution and other settings.
/// Projects can override individual values while inheriting the preset defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProjectPreset {
    /// Top-down RPG style (Game Boy resolution: 160×144)
    #[default]
    Topdown,
    // Future presets:
    // Platformer (NES-like: 256×240)
    // Widescreen (16:9 pixel art: 320×180)
}

impl ProjectPreset {
    /// Returns the default resolution (width, height) for this preset.
    pub const fn default_resolution(&self) -> (u32, u32) {
        match self {
            ProjectPreset::Topdown => (160, 144),
            // Future: ProjectPreset::Platformer => (256, 240),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ProjectRuntimeMetadata {
    #[serde(default)]
    pub runtime: RuntimeSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct RuntimeSettings {
    #[serde(
        default,
        skip_serializing_if = "Controls::is_default",
        deserialize_with = "Controls::read"
    )]
    pub controls: Controls,
    #[serde(
        default,
        skip_serializing_if = "crate::lighting::LightingSettings::is_default"
    )]
    pub lighting: crate::lighting::LightingSettings,
    #[serde(default)]
    pub splash: RuntimeSplashSettings,
    #[serde(default)]
    pub audio: RuntimeAudioMixSettings,
    #[serde(default = "default_scene_persistence")]
    pub scene_persistence: bool,
    #[serde(default)]
    pub display: RuntimeDisplaySettings,
    #[serde(default)]
    pub menu: MenuSettings,
    #[serde(default)]
    pub dialog_theme_override: DialogThemeOverride,
    #[serde(default)]
    pub ui: RuntimeUiSettings,
    #[serde(default)]
    pub flags: RuntimeFlagSettings,
    #[serde(default)]
    pub scene_transitions: RuntimeSceneTransitionSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct RuntimeUiSettings {
    #[serde(default)]
    pub theme: UiTheme,
    #[serde(default)]
    pub event_declarations: Vec<ProjectUiEventDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct RuntimeFlagSettings {
    #[serde(default)]
    pub declarations: Vec<ProjectFlagDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectFlagDefinition {
    pub id: String,
    #[serde(default = "default_project_flag_value")]
    pub default_value: FlagValue,
}

impl Default for ProjectFlagDefinition {
    fn default() -> Self {
        Self {
            id: String::new(),
            default_value: default_project_flag_value(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ProjectUiEventDefinition {
    pub id: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SceneTransitionEffect {
    #[default]
    Fade,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeSceneTransitionSettings {
    #[serde(default)]
    pub default_effect: SceneTransitionEffect,
    #[serde(default = "default_scene_transition_duration_ms")]
    pub default_duration_ms: u32,
}

impl Default for RuntimeSceneTransitionSettings {
    fn default() -> Self {
        Self {
            default_effect: SceneTransitionEffect::default(),
            default_duration_ms: default_scene_transition_duration_ms(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PostProcessMode {
    #[default]
    None,
    Tint,
    BrightnessSaturation,
    Quantize4,
    OrderedDitherQuantize,
    GbPalette,
    Vignette,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QuantizeStrategy {
    #[default]
    Luminance,
    RgbDistance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPostProcessSettings {
    pub mode: PostProcessMode,
    pub quantize_strategy: QuantizeStrategy,
    pub tint_color: [u8; 4],
    pub tint_strength_percent: u8,
    pub brightness_percent: i16,
    pub saturation_percent: u8,
    pub quantize_palette: Palette,
    pub gb_contrast_percent: i16,
    pub vignette_strength_percent: u8,
}

impl Default for ResolvedPostProcessSettings {
    fn default() -> Self {
        Self {
            mode: PostProcessMode::None,
            quantize_strategy: QuantizeStrategy::Luminance,
            tint_color: [0, 0, 0, 255],
            tint_strength_percent: 0,
            brightness_percent: 0,
            saturation_percent: 100,
            quantize_palette: Palette::new(
                PaletteSize::Pal4,
                vec![
                    [0x11, 0x11, 0x11, 0xFF],
                    [0x55, 0x55, 0x55, 0xFF],
                    [0xAA, 0xAA, 0xAA, 0xFF],
                    [0xF0, 0xF0, 0xF0, 0xFF],
                ],
            )
            .expect("hard-coded default palette"),
            gb_contrast_percent: 0,
            vignette_strength_percent: 60,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimePostProcessSettings {
    #[serde(default)]
    pub mode: PostProcessMode,
    #[serde(default)]
    pub quantize_strategy: QuantizeStrategy,
    #[serde(default = "default_post_process_tint_color")]
    pub tint_color: [u8; 4],
    #[serde(default = "default_post_process_tint_strength_percent")]
    pub tint_strength_percent: u8,
    #[serde(default = "default_post_process_brightness_percent")]
    pub brightness_percent: i16,
    #[serde(default = "default_post_process_saturation_percent")]
    pub saturation_percent: u8,
    #[serde(default = "default_post_process_quantize_palette_id")]
    pub quantize_palette_id: String,
    #[serde(default = "default_post_process_gb_contrast_percent")]
    pub gb_contrast_percent: i16,
    #[serde(default = "default_post_process_vignette_strength_percent")]
    pub vignette_strength_percent: u8,
}

impl Default for RuntimePostProcessSettings {
    fn default() -> Self {
        Self {
            mode: PostProcessMode::default(),
            quantize_strategy: QuantizeStrategy::default(),
            tint_color: default_post_process_tint_color(),
            tint_strength_percent: default_post_process_tint_strength_percent(),
            brightness_percent: default_post_process_brightness_percent(),
            saturation_percent: default_post_process_saturation_percent(),
            quantize_palette_id: default_post_process_quantize_palette_id(),
            gb_contrast_percent: default_post_process_gb_contrast_percent(),
            vignette_strength_percent: default_post_process_vignette_strength_percent(),
        }
    }
}

impl RuntimePostProcessSettings {
    pub fn resolve(
        &self,
        project_palettes: &BTreeMap<String, Palette>,
    ) -> ResolvedPostProcessSettings {
        let quantize_palette = resolve_palette(&self.quantize_palette_id, project_palettes)
            .or_else(|| resolve_palette("gray", project_palettes))
            .unwrap_or_else(|| Palette::grayscale(PaletteSize::Pal4));

        ResolvedPostProcessSettings {
            mode: self.mode,
            quantize_strategy: self.quantize_strategy,
            tint_color: self.tint_color,
            tint_strength_percent: self.tint_strength_percent.min(100),
            brightness_percent: self.brightness_percent.clamp(-100, 100),
            saturation_percent: self.saturation_percent.min(200),
            quantize_palette,
            gb_contrast_percent: self.gb_contrast_percent.clamp(-100, 100),
            vignette_strength_percent: self.vignette_strength_percent.min(100),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeSplashSettings {
    #[serde(default = "default_runtime_splash_duration_ms")]
    pub duration_ms: u64,
}

impl Default for RuntimeSplashSettings {
    fn default() -> Self {
        Self {
            duration_ms: default_runtime_splash_duration_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeAudioMixSettings {
    #[serde(default = "default_runtime_audio_mix_percent")]
    pub master_percent: u8,
    #[serde(default = "default_runtime_audio_mix_percent")]
    pub music_percent: u8,
    #[serde(default = "default_runtime_audio_mix_percent")]
    pub movement_percent: u8,
    #[serde(default = "default_runtime_audio_mix_percent")]
    pub collision_percent: u8,
    #[serde(default, skip_serializing_if = "crate::audio::BusLevels::is_default")]
    pub cues: crate::audio::BusLevels,
}

impl Default for RuntimeAudioMixSettings {
    fn default() -> Self {
        Self {
            master_percent: default_runtime_audio_mix_percent(),
            music_percent: default_runtime_audio_mix_percent(),
            movement_percent: default_runtime_audio_mix_percent(),
            collision_percent: default_runtime_audio_mix_percent(),
            cues: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeDisplaySettings {
    #[serde(default)]
    pub show_entity_health_bars: bool,
    #[serde(default = "default_show_ground_shadows")]
    pub show_ground_shadows: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed_palette_override: Option<String>,
    #[serde(default)]
    pub palette_mismatch_strategy: PaletteMismatchStrategy,
    #[serde(default)]
    pub post_process: RuntimePostProcessSettings,
    /// Viewport width in pixels (defaults to preset resolution)
    #[serde(default = "default_resolution_width")]
    pub resolution_width: u32,
    /// Viewport height in pixels (defaults to preset resolution)
    #[serde(default = "default_resolution_height")]
    pub resolution_height: u32,
    /// Zoom level as percentage (100 = 1.0x, 200 = 2.0x, etc.)
    #[serde(default = "default_zoom_percent")]
    pub zoom_percent: u32,
    /// Runtime world viewport presentation mode.
    #[serde(default = "default_runtime_viewport_mode")]
    pub viewport: RuntimeViewportMode,
    /// Enable vsync (ties frame rate to display refresh rate)
    #[serde(default = "default_vsync")]
    pub vsync: bool,
    /// Target frames per second when vsync is disabled (0 = unlimited)
    #[serde(default = "default_target_fps")]
    pub target_fps: u32,
    /// Timing mode for game logic (fixed or delta timestep)
    #[serde(default)]
    pub timing_mode: TimingMode,
}

impl Default for RuntimeDisplaySettings {
    fn default() -> Self {
        Self {
            show_entity_health_bars: false,
            show_ground_shadows: default_show_ground_shadows(),
            indexed_palette_override: None,
            palette_mismatch_strategy: PaletteMismatchStrategy::default(),
            post_process: RuntimePostProcessSettings::default(),
            resolution_width: default_resolution_width(),
            resolution_height: default_resolution_height(),
            zoom_percent: default_zoom_percent(),
            viewport: default_runtime_viewport_mode(),
            vsync: default_vsync(),
            target_fps: default_target_fps(),
            timing_mode: TimingMode::default(),
        }
    }
}

impl RuntimeDisplaySettings {
    /// Returns the zoom level as a float (1.0 = 100%, 2.0 = 200%, etc.)
    pub fn zoom_factor(&self) -> f32 {
        self.zoom_percent as f32 / 100.0
    }
}

/// Default resolution width from Topdown preset (Game Boy: 160px)
pub const fn default_resolution_width() -> u32 {
    ProjectPreset::Topdown.default_resolution().0
}

/// Default resolution height from Topdown preset (Game Boy: 144px)
pub const fn default_resolution_height() -> u32 {
    ProjectPreset::Topdown.default_resolution().1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigFile {
    pub version: u32,
    #[serde(default)]
    pub bundle_name: Option<String>,
    #[serde(default)]
    pub pack: Option<RuntimeConfigPack>,
    #[serde(default)]
    pub startup: Option<RuntimeConfigStartup>,
    #[serde(default)]
    pub splash: Option<RuntimeConfigSplash>,
    #[serde(default)]
    pub audio: Option<RuntimeConfigAudio>,
    #[serde(default)]
    pub display: Option<RuntimeConfigDisplay>,
    #[serde(default)]
    pub menu: Option<MenuSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigPack {
    pub path: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigStartup {
    #[serde(default)]
    pub scene: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigSplash {
    #[serde(default)]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigAudio {
    #[serde(default)]
    pub master_percent: Option<u8>,
    #[serde(default)]
    pub music_percent: Option<u8>,
    #[serde(default)]
    pub movement_percent: Option<u8>,
    #[serde(default)]
    pub collision_percent: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cues: Option<crate::audio::BusLevels>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigDisplay {
    #[serde(default)]
    pub show_entity_health_bars: Option<bool>,
    #[serde(default)]
    pub show_ground_shadows: Option<bool>,
    #[serde(default)]
    pub indexed_palette_override: Option<String>,
    #[serde(default)]
    pub palette_mismatch_strategy: Option<PaletteMismatchStrategy>,
    #[serde(default)]
    pub post_process: Option<RuntimePostProcessSettings>,
    #[serde(default)]
    pub resolution_width: Option<u32>,
    #[serde(default)]
    pub resolution_height: Option<u32>,
    #[serde(default)]
    pub zoom_percent: Option<u32>,
    #[serde(default)]
    pub viewport: Option<RuntimeViewportMode>,
    #[serde(default)]
    pub vsync: Option<bool>,
    #[serde(default)]
    pub target_fps: Option<u32>,
    #[serde(default)]
    pub timing_mode: Option<TimingMode>,
}

pub const fn default_runtime_splash_duration_ms() -> u64 {
    3000
}

pub const fn default_runtime_audio_mix_percent() -> u8 {
    100
}

pub const fn default_post_process_tint_color() -> [u8; 4] {
    [32, 64, 96, 255]
}

pub const fn default_post_process_tint_strength_percent() -> u8 {
    35
}

pub const fn default_post_process_brightness_percent() -> i16 {
    0
}

pub const fn default_post_process_saturation_percent() -> u8 {
    100
}

pub fn default_post_process_quantize_palette_id() -> String {
    "gray".to_string()
}

pub const fn default_post_process_gb_contrast_percent() -> i16 {
    0
}

pub const fn default_post_process_vignette_strength_percent() -> u8 {
    60
}

pub const fn default_show_ground_shadows() -> bool {
    true
}

pub const fn default_scene_persistence() -> bool {
    false
}

pub fn default_project_flag_value() -> FlagValue {
    FlagValue::Bool(false)
}

pub const fn default_scene_transition_duration_ms() -> u32 {
    250
}

/// Default zoom level (100 = 1.0x, no zoom)
pub const fn default_zoom_percent() -> u32 {
    100
}

/// Default vsync setting (enabled)
pub const fn default_vsync() -> bool {
    true
}

/// Default target FPS when vsync is disabled
pub const fn default_target_fps() -> u32 {
    60
}

#[cfg(test)]
#[path = "project_runtime_tests.rs"]
mod tests;

#[test]
fn action_controls_are_opt_in_validated_and_round_trip() {
    let old: RuntimeSettings = serde_json::from_str("{}").unwrap();
    let mut json = serde_json::to_value(old).unwrap();
    assert!(json.get("controls").is_none());
    json["controls"] = serde_json::json!({"primary":"digit1","secondary":"digit2","dodge":"space","distance":32,"duration":9,"cooldown":36});
    let settings: RuntimeSettings = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&settings).unwrap(), json);
    for (field, invalid) in [
        ("primary", serde_json::json!("space")),
        ("duration", serde_json::json!(0)),
        ("distance", serde_json::json!(0)),
        ("cooldown", serde_json::json!(3)),
    ] {
        let mut bad = json.clone();
        bad["controls"][field] = invalid;
        assert!(serde_json::from_value::<RuntimeSettings>(bad).is_err());
    }
}
