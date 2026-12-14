use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub java_home: Option<PathBuf>,
    pub main_class: String,
    pub classpath: Vec<PathBuf>,
    pub natives_dir: PathBuf,
    pub assets_root: PathBuf,
    pub game_assets: PathBuf,
    pub game_dir: PathBuf,
    pub log_config: Option<PathBuf>,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
}
