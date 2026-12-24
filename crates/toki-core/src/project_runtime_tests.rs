use crate::menu::{DialogThemeOverride, MenuDialogPosition};
use crate::project_runtime::{
    default_runtime_viewport_mode, IntegerScaleFactor, PostProcessMode, ProjectFlagDefinition,
    ProjectPreset, ProjectRuntimeMetadata, ProjectUiEventDefinition, QuantizeStrategy,
    RuntimeConfigFile, RuntimeDisplaySettings, RuntimePostProcessSettings, RuntimeSettings,
    RuntimeViewportMode, SceneTransitionEffect,
};
use crate::FlagValue;

#[test]
fn project_preset_topdown_returns_gameboy_resolution() {
    let preset = ProjectPreset::Topdown;
    let (width, height) = preset.default_resolution();

    assert_eq!(width, 160);
    assert_eq!(height, 144);
}

#[test]
fn runtime_display_settings_defaults_to_topdown_resolution() {
    let display = RuntimeDisplaySettings::default();

    assert_eq!(display.resolution_width, 160);
    assert_eq!(display.resolution_height, 144);
    assert_eq!(display.viewport, default_runtime_viewport_mode());
}

#[test]
fn runtime_display_settings_custom_resolution_overrides_default() {
    let toml = r#"
resolution_width = 256
resolution_height = 224
"#;

    let display: RuntimeDisplaySettings =
        toml::from_str(toml).expect("custom resolution should deserialize");

    assert_eq!(display.resolution_width, 256);
    assert_eq!(display.resolution_height, 224);
}

#[test]
fn runtime_display_settings_support_integer_scale_viewport_mode() {
    let display: RuntimeDisplaySettings = toml::from_str(
        r#"
viewport = { mode = "integer_scale", factor = "auto" }
"#,
    )
    .expect("viewport mode should deserialize");

    assert_eq!(
        display.viewport,
        RuntimeViewportMode::IntegerScale {
            factor: IntegerScaleFactor::Auto,
        }
    );
}

#[test]
fn runtime_display_settings_support_aspect_fit_viewport_mode() {
    let display: RuntimeDisplaySettings = toml::from_str(
        r#"
viewport = { mode = "aspect_fit", fit_percent = 100 }
"#,
    )
    .expect("aspect fit viewport should deserialize");

    assert_eq!(
        display.viewport,
        RuntimeViewportMode::AspectFit { fit_percent: 100 }
    );
}

#[test]
fn runtime_display_settings_support_window_fill_viewport_mode() {
    let display: RuntimeDisplaySettings = toml::from_str(
        r#"
viewport = { mode = "window_fill", zoom_percent = 125 }
"#,
    )
    .expect("window fill viewport should deserialize");

    assert_eq!(
        display.viewport,
        RuntimeViewportMode::WindowFill { zoom_percent: 125 }
    );
}

#[test]
fn integer_scale_factor_serializes_as_expected_scalars() {
    #[derive(serde::Serialize)]
    struct Wrapper {
        factor: IntegerScaleFactor,
    }

    assert_eq!(
        toml::to_string(&Wrapper {
            factor: IntegerScaleFactor::Auto
        })
        .expect("serialize auto"),
        "factor = \"auto\"\n"
    );
    assert_eq!(
        toml::to_string(&Wrapper {
            factor: IntegerScaleFactor::Fixed(3)
        })
        .expect("serialize fixed"),
        "factor = 3\n"
    );
}

#[test]
fn runtime_settings_defaults_match_engine_baseline() {
    let settings = RuntimeSettings::default();

    assert_eq!(settings.splash.duration_ms, 3000);
    assert_eq!(settings.audio.master_percent, 100);
    assert_eq!(settings.audio.music_percent, 100);
    assert_eq!(settings.audio.movement_percent, 100);
    assert_eq!(settings.audio.collision_percent, 100);
    assert!(!settings.scene_persistence);
    assert!(!settings.display.show_entity_health_bars);
    assert!(settings.display.show_ground_shadows);
    assert_eq!(settings.display.indexed_palette_override, None);
    assert_eq!(settings.display.post_process.mode, PostProcessMode::None);
    assert_eq!(
        settings.display.post_process.quantize_strategy,
        QuantizeStrategy::Luminance
    );
    assert_eq!(settings.display.post_process.brightness_percent, 0);
    assert_eq!(settings.display.post_process.saturation_percent, 100);
    assert_eq!(settings.display.post_process.quantize_palette_id, "gray");
    assert_eq!(settings.display.post_process.vignette_strength_percent, 60);
    assert_eq!(settings.display.resolution_width, 160);
    assert_eq!(settings.display.resolution_height, 144);
    assert_eq!(
        settings.display.viewport,
        RuntimeViewportMode::IntegerScale {
            factor: IntegerScaleFactor::Auto,
        }
    );
    assert_eq!(settings.menu.pause_root_screen_id, "pause_menu");
    assert_eq!(
        settings.dialog_theme_override,
        DialogThemeOverride::default()
    );
    assert!(settings.flags.declarations.is_empty());
    assert_eq!(
        settings.scene_transitions.default_effect,
        SceneTransitionEffect::Fade
    );
    assert_eq!(settings.scene_transitions.default_duration_ms, 250);
}

#[test]
fn runtime_display_settings_default_enable_ground_shadows() {
    let display = RuntimeDisplaySettings::default();

    assert!(display.show_ground_shadows);
}

#[test]
fn project_runtime_metadata_defaults_runtime_section() {
    let metadata: ProjectRuntimeMetadata =
        toml::from_str("").expect("empty metadata should deserialize");

    assert_eq!(metadata.runtime, RuntimeSettings::default());
}

#[test]
fn runtime_metadata_supports_global_indexed_palette_override() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [runtime.display]
        indexed_palette_override = "gb_swamp"
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.display.indexed_palette_override.as_deref(),
        Some("gb_swamp")
    );
}

#[test]
fn runtime_metadata_supports_viewport_mode_settings() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [runtime.display.viewport]
        mode = "integer_scale"
        factor = 3
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.display.viewport,
        RuntimeViewportMode::IntegerScale {
            factor: IntegerScaleFactor::Fixed(3),
        }
    );
}

#[test]
fn runtime_metadata_supports_window_fill_viewport_mode_settings() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [runtime.display.viewport]
        mode = "window_fill"
        zoom_percent = 150
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.display.viewport,
        RuntimeViewportMode::WindowFill { zoom_percent: 150 }
    );
}

#[test]
fn runtime_metadata_supports_post_process_settings() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [runtime]
        scene_persistence = true

        [runtime.display.post_process]
        mode = "brightness_saturation"
        quantize_strategy = "rgb_distance"
        tint_color = [12, 34, 56, 255]
        tint_strength_percent = 70
        brightness_percent = 15
        saturation_percent = 140
        quantize_palette_id = "poison"
        gb_contrast_percent = 18
        vignette_strength_percent = 72
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.display.post_process.mode,
        PostProcessMode::BrightnessSaturation
    );
    assert_eq!(
        metadata.runtime.display.post_process.quantize_strategy,
        QuantizeStrategy::RgbDistance
    );
    assert_eq!(
        metadata.runtime.display.post_process.tint_color,
        [12, 34, 56, 255]
    );
    assert_eq!(
        metadata.runtime.display.post_process.tint_strength_percent,
        70
    );
    assert_eq!(metadata.runtime.display.post_process.brightness_percent, 15);
    assert_eq!(
        metadata.runtime.display.post_process.saturation_percent,
        140
    );
    assert_eq!(
        metadata.runtime.display.post_process.quantize_palette_id,
        "poison"
    );
    assert_eq!(
        metadata.runtime.display.post_process.gb_contrast_percent,
        18
    );
    assert_eq!(
        metadata
            .runtime
            .display
            .post_process
            .vignette_strength_percent,
        72
    );
    assert!(metadata.runtime.scene_persistence);
}

#[test]
fn runtime_metadata_supports_dialog_theme_override() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r##"
        [runtime.dialog_theme_override]
        position = "bottom"
        width_percent = 72
        title_spacing_px = 18
        body_spacing_px = 24
        button_spacing_px = 12
        opacity_percent = 85
        "##,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.dialog_theme_override,
        DialogThemeOverride {
            position: MenuDialogPosition::Bottom,
            width_percent: 72,
            title_spacing_px: 18,
            body_spacing_px: 24,
            button_spacing_px: 12,
            opacity_percent: 85,
        }
    );
}

#[test]
fn runtime_metadata_supports_project_flag_declarations() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [[runtime.flags.declarations]]
        id = "quest_done"
        default_value = { type = "bool", value = true }

        [[runtime.flags.declarations]]
        id = "coins"
        default_value = { type = "int", value = 3 }
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.flags.declarations,
        vec![
            ProjectFlagDefinition {
                id: "quest_done".to_string(),
                default_value: FlagValue::Bool(true),
            },
            ProjectFlagDefinition {
                id: "coins".to_string(),
                default_value: FlagValue::Int(3),
            }
        ]
    );
}

#[test]
fn runtime_metadata_supports_project_ui_event_declarations() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [[runtime.ui.event_declarations]]
        id = "open_inventory"

        [[runtime.ui.event_declarations]]
        id = "show_pause"
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.ui.event_declarations,
        vec![
            ProjectUiEventDefinition {
                id: "open_inventory".to_string(),
            },
            ProjectUiEventDefinition {
                id: "show_pause".to_string(),
            }
        ]
    );
}

#[test]
fn runtime_metadata_supports_transition_defaults() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r#"
        [runtime.scene_transitions]
        default_effect = "fade"
        default_duration_ms = 420
        "#,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(
        metadata.runtime.scene_transitions.default_effect,
        SceneTransitionEffect::Fade
    );
    assert_eq!(metadata.runtime.scene_transitions.default_duration_ms, 420);
}

#[test]
fn runtime_metadata_supports_dialog_theme_override_defaults() {
    let metadata: ProjectRuntimeMetadata = toml::from_str(
        r##"
        [runtime.dialog_theme_override]
        width_percent = 66
        "##,
    )
    .expect("runtime metadata should deserialize");

    assert_eq!(metadata.runtime.dialog_theme_override.width_percent, 66);
    assert_eq!(
        metadata.runtime.dialog_theme_override.position,
        MenuDialogPosition::Bottom
    );
    assert_eq!(
        metadata.runtime.dialog_theme_override.button_spacing_px,
        DialogThemeOverride::default().button_spacing_px
    );
}

#[test]
fn runtime_post_process_settings_resolve_quantize_palette_from_registry() {
    let settings = RuntimePostProcessSettings {
        mode: PostProcessMode::Quantize4,
        quantize_strategy: QuantizeStrategy::Luminance,
        tint_color: [0, 0, 0, 255],
        tint_strength_percent: 10,
        brightness_percent: 0,
        saturation_percent: 100,
        quantize_palette_id: "night".to_string(),
        gb_contrast_percent: 0,
        vignette_strength_percent: 60,
    };

    let resolved = settings.resolve(&std::collections::BTreeMap::new());

    assert_eq!(resolved.mode, PostProcessMode::Quantize4);
    assert_eq!(resolved.quantize_palette.color(0), [0x10, 0x18, 0x2B, 0xFF]);
}

#[test]
fn runtime_config_file_roundtrips_optional_sections() {
    let config = RuntimeConfigFile {
        version: 1,
        bundle_name: Some("Demo".to_string()),
        pack: None,
        startup: None,
        splash: None,
        audio: None,
        display: None,
        menu: Some(Default::default()),
    };

    let json = serde_json::to_string(&config).expect("serialize");
    let decoded: RuntimeConfigFile = serde_json::from_str(&json).expect("deserialize");

    assert_eq!(decoded, config);
}

#[test]
fn sound_mix_levels_roundtrip_without_rewriting_legacy_audio() {
    use crate::audio::Bus;
    let legacy: RuntimeSettings = toml::from_str("[audio]\nmovement_percent=67").unwrap();
    let encoded = toml::to_string(&legacy.audio).unwrap();
    assert!(!encoded.contains("cues"));
    assert_eq!(legacy.audio.cues.get(Bus::Combat), 100);
    let mix: RuntimeSettings =
        toml::from_str("[audio.cues]\ncombat=80\nenvironment=0\nui=49").unwrap();
    assert_eq!(mix.audio.cues.get(Bus::Environment), 0);
    assert_eq!(mix.audio.cues.get(Bus::Combat), 80);
    assert_eq!(mix.audio.cues.get(Bus::Ui), 49);
    assert_eq!(mix.audio.cues.get(Bus::Effects), 100);
    let saved = toml::to_string(&mix.audio).unwrap();
    let parsed: crate::project_runtime::RuntimeAudioMixSettings = toml::from_str(&saved).unwrap();
    assert_eq!(parsed, mix.audio);
}
