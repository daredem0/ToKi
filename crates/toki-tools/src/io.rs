use std::path::Path;

pub use toki_core::project_assets::DEFAULT_TEXT_FILE_SIZE_LIMIT;

pub fn read_text_file_with_limit(
    path: &Path,
    max_bytes: u64,
    context: &str,
) -> anyhow::Result<String> {
    use anyhow::Context;
    toki_core::project_assets::read_text_file_with_limit(path, max_bytes, |path, size, limit| {
        anyhow::anyhow!(
            "{context} is too large to load safely: '{}' ({size} bytes, max {limit})",
            path.display()
        )
    })
    .with_context(|| format!("Failed to read {context} '{}'", path.display()))
}
