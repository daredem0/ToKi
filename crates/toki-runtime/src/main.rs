use anyhow::Result;
use std::path::PathBuf;
use toki_core::menu::MenuSettings;
use toki_core::project_runtime::{ProjectRuntimeMetadata, RuntimeConfigFile};
use tracing_subscriber::EnvFilter;

use toki_runtime::{
    run_minimal_window, run_minimal_window_with_options, RuntimeAudioMixOptions,
    RuntimeDisplayOptions, RuntimeLaunchOptions,
};

const MAX_RUNTIME_CONFIG_FILE_SIZE: u64 = 256 * 1024;
const MAX_PROJECT_RUNTIME_FILE_SIZE: u64 = 1024 * 1024;

fn read_text_file_with_limit(
    path: &std::path::Path,
    max_bytes: u64,
    context: &str,
) -> std::io::Result<String> {
    let metadata = std::fs::metadata(path)?;
    if metadata.len() > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "{context} is too large to load safely: {} ({} bytes, max {})",
                path.display(),
                metadata.len(),
                max_bytes
            ),
        ));
    }
    std::fs::read_to_string(path)
}

fn main() -> Result<()> {
    let mut env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));
    for directive in ["cosmic_text=info", "glyphon=info"] {
        if let Ok(parsed) = directive.parse() {
            env_filter = env_filter.add_directive(parsed);
        }
    }

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .with_file(false)
        .with_line_number(true)
        .init();

    tracing::info!("Starting ToKi runtime {}", env!("TOKI_VERSION"));

    let mut launch_options = parse_launch_options(std::env::args().skip(1).collect());
    if launch_options.project_path.is_none() {
        launch_options = apply_runtime_config_if_present(launch_options);
    }
    if launch_options.project_path.is_none() && launch_options.pack_path.is_none() {
        launch_options = auto_detect_project_launch_options(launch_options);
    }
    launch_options = apply_project_runtime_settings_from_project_file_if_present(launch_options);
    if let Some(project_path) = &launch_options.project_path {
        if let Err(error) = std::env::set_current_dir(project_path) {
            tracing::warn!(
                "Failed to set runtime current dir to '{}': {}",
                project_path.display(),
                error
            );
        }
    }

    let run_result = if launch_options != RuntimeLaunchOptions::default() {
        run_minimal_window_with_options(launch_options)
    } else {
        run_minimal_window()
    };

    if let Err(e) = run_result {
        tracing::error!("Fatal error: {e:?}");
    }
    Ok(())
}

fn parse_launch_options(args: Vec<String>) -> RuntimeLaunchOptions {
    let mut launch_options = RuntimeLaunchOptions::default();
    let mut index = 0usize;

    while index < args.len() {
        match args[index].as_str() {
            "--hide-stats" => {
                launch_options.hide_stats = true;
                index += 1;
                continue;
            }
            "--window-scale" => {
                if let Some(value) = option_value(&args, index + 1) {
                    if let Ok(scale @ 1..=8) = value.parse::<u8>() {
                        launch_options.window_scale = Some(scale);
                    } else {
                        tracing::warn!("Ignoring '--window-scale' outside 1..=8: {value}");
                    }
                    index += 2;
                    continue;
                }
                tracing::warn!("Ignoring '--window-scale' without value");
            }
            "--project" => {
                if let Some(value) = option_value(&args, index + 1) {
                    launch_options.project_path = Some(PathBuf::from(value));
                    index += 2;
                    continue;
                }
                tracing::warn!("Ignoring '--project' without value");
            }
            "--scene" => {
                if let Some(value) = option_value(&args, index + 1) {
                    launch_options.scene_name = Some(value.clone());
                    index += 2;
                    continue;
                }
                tracing::warn!("Ignoring '--scene' without value");
            }
            "--map" => {
                if let Some(value) = option_value(&args, index + 1) {
                    launch_options.map_name = Some(value.clone());
                    index += 2;
                    continue;
                }
                tracing::warn!("Ignoring '--map' without value");
            }
            "--splash-duration-ms" => {
                if let Some(value) = option_value(&args, index + 1) {
                    match value.parse::<u64>() {
                        Ok(duration_ms) => {
                            launch_options.splash.duration_ms = duration_ms;
                            index += 2;
                            continue;
                        }
                        Err(error) => {
                            tracing::warn!(
                                "Ignoring '--splash-duration-ms' invalid value '{}': {}",
                                value,
                                error
                            );
                        }
                    }
                } else {
                    tracing::warn!("Ignoring '--splash-duration-ms' without value");
                }
            }
            "--splash-hide-branding" => {
                launch_options.splash.show_branding = false;
                index += 1;
                continue;
            }
            "--pack" => {
                if let Some(value) = option_value(&args, index + 1) {
                    launch_options.pack_path = Some(PathBuf::from(value));
                    index += 2;
                    continue;
                }
                tracing::warn!("Ignoring '--pack' without value");
            }
            unknown => {
                tracing::warn!("Ignoring unknown runtime argument '{}'", unknown);
            }
        }

        index += 1;
    }

    launch_options
}

fn apply_runtime_config_if_present(
    mut launch_options: RuntimeLaunchOptions,
) -> RuntimeLaunchOptions {
    let Some((config, config_dir)) = load_runtime_config() else {
        return launch_options;
    };
    apply_runtime_config(&mut launch_options, config, &config_dir);
    launch_options
}

fn apply_runtime_config(
    launch_options: &mut RuntimeLaunchOptions,
    config: RuntimeConfigFile,
    config_dir: &std::path::Path,
) {
    if launch_options.project_path.is_none() {
        launch_options.project_path = Some(config_dir.to_path_buf());
    }
    if launch_options.scene_name.is_none() {
        launch_options.scene_name = config.startup.and_then(|startup| startup.scene);
    }
    apply_pack_config(launch_options, config.pack, config_dir);
    apply_splash_config(launch_options, config.splash);
    apply_audio_config(launch_options, config.audio);
    apply_display_config(launch_options, config.display);
    if let Some(menu) = config.menu {
        launch_options.menu = menu;
    }
}

fn apply_pack_config(
    launch_options: &mut RuntimeLaunchOptions,
    pack: Option<toki_core::project_runtime::RuntimeConfigPack>,
    config_dir: &std::path::Path,
) {
    let Some(pack) = pack else {
        return;
    };
    if launch_options.pack_path.is_none() && pack.enabled {
        launch_options.pack_path = Some(config_dir.join(pack.path));
    }
}

fn apply_splash_config(
    launch_options: &mut RuntimeLaunchOptions,
    splash: Option<toki_core::project_runtime::RuntimeConfigSplash>,
) {
    if let Some(duration_ms) = splash.and_then(|splash| splash.duration_ms) {
        launch_options.splash.duration_ms = duration_ms;
    }
}

fn apply_option<T>(target: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *target = value;
    }
}

fn apply_audio_config(
    launch_options: &mut RuntimeLaunchOptions,
    audio: Option<toki_core::project_runtime::RuntimeConfigAudio>,
) {
    let Some(audio) = audio else {
        return;
    };
    apply_option(
        &mut launch_options.audio_mix.master_percent,
        audio.master_percent.map(|value| value.min(100)),
    );
    apply_option(
        &mut launch_options.audio_mix.music_percent,
        audio.music_percent.map(|value| value.min(100)),
    );
    apply_option(
        &mut launch_options.audio_mix.movement_percent,
        audio.movement_percent.map(|value| value.min(100)),
    );
    apply_option(
        &mut launch_options.audio_mix.collision_percent,
        audio.collision_percent.map(|value| value.min(100)),
    );
}

fn apply_display_config(
    launch_options: &mut RuntimeLaunchOptions,
    display: Option<toki_core::project_runtime::RuntimeConfigDisplay>,
) {
    let Some(display) = display else {
        return;
    };
    apply_option(
        &mut launch_options.display.show_entity_health_bars,
        display.show_entity_health_bars,
    );
    apply_option(
        &mut launch_options.display.show_ground_shadows,
        display.show_ground_shadows,
    );
    if display.indexed_palette_override.is_some() {
        launch_options.display.indexed_palette_override = display.indexed_palette_override;
    }
    apply_option(
        &mut launch_options.display.post_process,
        display.post_process,
    );
    apply_option(
        &mut launch_options.display.resolution_width,
        display.resolution_width,
    );
    apply_option(
        &mut launch_options.display.resolution_height,
        display.resolution_height,
    );
    apply_option(
        &mut launch_options.display.zoom_percent,
        display.zoom_percent,
    );
    apply_option(&mut launch_options.display.viewport, display.viewport);
    apply_option(&mut launch_options.display.vsync, display.vsync);
    apply_option(&mut launch_options.display.target_fps, display.target_fps);
    apply_option(&mut launch_options.display.timing_mode, display.timing_mode);
}

fn load_runtime_config() -> Option<(RuntimeConfigFile, PathBuf)> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("runtime_config.json"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("runtime_config.json"));
    }
    load_runtime_config_from_candidates(&candidates)
}

fn load_runtime_config_from_candidates(
    candidates: &[PathBuf],
) -> Option<(RuntimeConfigFile, PathBuf)> {
    for path in candidates {
        if !path.exists() {
            continue;
        }
        match read_text_file_with_limit(path, MAX_RUNTIME_CONFIG_FILE_SIZE, "runtime config") {
            Ok(content) => match serde_json::from_str::<RuntimeConfigFile>(&content) {
                Ok(config) => {
                    let dir = path.parent().map(std::path::Path::to_path_buf)?;
                    return Some((config, dir));
                }
                Err(error) => {
                    tracing::warn!(
                        "Failed to parse runtime config '{}': {}",
                        path.display(),
                        error
                    );
                }
            },
            Err(error) => {
                tracing::warn!(
                    "Failed to read runtime config '{}': {}",
                    path.display(),
                    error
                );
            }
        }
    }
    None
}

fn auto_detect_project_launch_options(
    mut launch_options: RuntimeLaunchOptions,
) -> RuntimeLaunchOptions {
    let Ok(current_dir) = std::env::current_dir() else {
        return launch_options;
    };
    if !current_dir.join("project.toml").exists() {
        return launch_options;
    }

    launch_options.project_path = Some(current_dir.clone());

    if launch_options.scene_name.is_none() {
        launch_options.scene_name = detect_first_scene_name(&current_dir);
    }

    launch_options
}

fn apply_project_runtime_settings_from_project_file_if_present(
    mut launch_options: RuntimeLaunchOptions,
) -> RuntimeLaunchOptions {
    let should_apply_audio = launch_options.audio_mix == RuntimeAudioMixOptions::default();
    let should_apply_display = launch_options.display == RuntimeDisplayOptions::default();
    let should_apply_menu = launch_options.menu == MenuSettings::default();
    let should_apply_dialog_theme_override =
        launch_options.dialog_theme_override == toki_core::menu::DialogThemeOverride::default();
    let should_apply_ui =
        launch_options.ui == toki_core::project_runtime::RuntimeUiSettings::default();
    if !should_apply_audio
        && !should_apply_display
        && !should_apply_menu
        && !should_apply_dialog_theme_override
        && !should_apply_ui
    {
        return launch_options;
    }

    let Some(project_path) = launch_options.project_path.as_ref() else {
        return launch_options;
    };
    let project_file = project_path.join("project.toml");
    let Ok(content) = read_text_file_with_limit(
        &project_file,
        MAX_PROJECT_RUNTIME_FILE_SIZE,
        "project runtime settings",
    ) else {
        return launch_options;
    };
    let Ok(metadata) = toml::from_str::<ProjectRuntimeMetadata>(&content) else {
        tracing::warn!(
            "Failed to parse project runtime settings from '{}'",
            project_file.display()
        );
        return launch_options;
    };

    if should_apply_audio {
        launch_options.audio_mix.music_percent = metadata.runtime.audio.music_percent.min(100);
        launch_options.audio_mix.master_percent = metadata.runtime.audio.master_percent.min(100);
        launch_options.audio_mix.movement_percent =
            metadata.runtime.audio.movement_percent.min(100);
        launch_options.audio_mix.collision_percent =
            metadata.runtime.audio.collision_percent.min(100);
    }
    launch_options.scene_persistence = metadata.runtime.scene_persistence;
    if should_apply_display {
        launch_options.display.show_entity_health_bars =
            metadata.runtime.display.show_entity_health_bars;
        launch_options.display.show_ground_shadows = metadata.runtime.display.show_ground_shadows;
        launch_options.display.indexed_palette_override =
            metadata.runtime.display.indexed_palette_override.clone();
        launch_options.display.post_process = metadata.runtime.display.post_process.clone();
        launch_options.display.resolution_width = metadata.runtime.display.resolution_width;
        launch_options.display.resolution_height = metadata.runtime.display.resolution_height;
        launch_options.display.zoom_percent = metadata.runtime.display.zoom_percent;
        launch_options.display.viewport = metadata.runtime.display.viewport;
        launch_options.display.vsync = metadata.runtime.display.vsync;
        launch_options.display.target_fps = metadata.runtime.display.target_fps;
        launch_options.display.timing_mode = metadata.runtime.display.timing_mode;
    }
    launch_options.transition.fade_duration_ms = metadata
        .runtime
        .scene_transitions
        .default_duration_ms
        .max(1);
    launch_options.flags = metadata.runtime.flags.clone();
    if should_apply_menu {
        launch_options.menu = metadata.runtime.menu;
    }
    if should_apply_dialog_theme_override {
        launch_options.dialog_theme_override = metadata.runtime.dialog_theme_override;
    }
    if should_apply_ui {
        launch_options.ui = metadata.runtime.ui;
    }
    launch_options
}

fn detect_first_scene_name(project_path: &std::path::Path) -> Option<String> {
    let scenes_dir = project_path.join("scenes");
    let mut scene_file_stems = std::fs::read_dir(scenes_dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        })
        .filter_map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .collect::<Vec<_>>();
    scene_file_stems.sort();
    scene_file_stems.into_iter().next()
}

fn option_value(args: &[String], value_index: usize) -> Option<&String> {
    let value = args.get(value_index)?;
    if value.starts_with("--") {
        return None;
    }
    Some(value)
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
