use std::path::{Path, PathBuf};

fn current_exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf))
}

/// Resolves the `profiles` directory relative to env var, executable directory, cwd, or repo parent.
pub fn resolve_profiles_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("PHOENIXDECK_PROFILES_DIR") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return p;
        }
    }
    if let Some(exe_dir) = current_exe_dir() {
        let sibling = exe_dir.join("profiles");
        if sibling.is_dir() {
            return sibling;
        }
    }
    let cwd_profiles = PathBuf::from("profiles");
    if cwd_profiles.exists() {
        return cwd_profiles;
    }
    let parent_profiles = PathBuf::from("..").join("profiles");
    if parent_profiles.exists() {
        return parent_profiles;
    }
    cwd_profiles
}

/// Resolves the compiled Studio `dist` directory relative to env var, exe dir, cwd, or repo parent.
pub fn resolve_studio_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("PHOENIXDECK_STUDIO_DIR") {
        let p = PathBuf::from(custom);
        if p.join("index.html").is_file() {
            return Some(p);
        }
    }
    let mut candidates = Vec::new();
    if let Some(exe_dir) = current_exe_dir() {
        candidates.push(exe_dir.join("studio"));
        candidates.push(exe_dir.join("web-studio").join("dist"));
    }
    candidates.push(PathBuf::from("studio"));
    candidates.push(PathBuf::from("web-studio").join("dist"));
    candidates.push(PathBuf::from("..").join("web-studio").join("dist"));

    candidates.into_iter().find(|p| p.join("index.html").is_file())
}
