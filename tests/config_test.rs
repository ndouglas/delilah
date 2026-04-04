use std::fs;
use tempfile::TempDir;

#[test]
fn test_load_config_from_file() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("config.yaml");
    fs::write(&config_path, "data_dir: /tmp/my-library\n").unwrap();

    let config = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(
        config.data_dir,
        Some(std::path::PathBuf::from("/tmp/my-library"))
    );
}

#[test]
fn test_load_config_missing_file_returns_defaults() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("nonexistent.yaml");

    let config = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(config.data_dir, None);
}

#[test]
fn test_save_config() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("config.yaml");

    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/tmp/my-library")),
        git: delilah::config::GitConfig::default(),
    };
    config.save_to(&config_path).unwrap();

    let loaded = delilah::config::Config::load_from(Some(&config_path)).unwrap();
    assert_eq!(loaded.data_dir, config.data_dir);
}

#[test]
fn test_git_config_default_timeout() {
    let config = delilah::config::Config::default();
    assert_eq!(config.git.sync_timeout_secs, 300);
}

#[test]
fn test_resolve_data_dir_flag_wins() {
    let flag = Some(std::path::PathBuf::from("/flag/path"));
    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/config/path")),
        git: delilah::config::GitConfig::default(),
    };

    let resolved = delilah::config::resolve_data_dir(flag.as_deref(), &config);
    assert_eq!(resolved, std::path::PathBuf::from("/flag/path"));
}

#[test]
fn test_resolve_data_dir_falls_back_to_config() {
    let config = delilah::config::Config {
        data_dir: Some(std::path::PathBuf::from("/config/path")),
        git: delilah::config::GitConfig::default(),
    };

    let resolved = delilah::config::resolve_data_dir(None, &config);
    assert_eq!(resolved, std::path::PathBuf::from("/config/path"));
}
