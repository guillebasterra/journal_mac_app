use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use chrono::Local;
use directories::ProjectDirs;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub date_format: usize, // 1, 2, or 3
    pub add_separator: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            date_format: 1,
            add_separator: true,
        }
    }
}

pub struct Storage {
    pub data_dir: PathBuf,
    pub config: Config,
}

impl Storage {
    pub fn new() -> Self {
        let proj_dirs = ProjectDirs::from("", "", "zen-journal")
            .expect("Could not determine data directory");
        let data_dir = proj_dirs.data_dir().to_path_buf();
        
        if !data_dir.exists() {
            fs::create_dir_all(&data_dir).expect("Could not create data directory");
        }

        let config_path = data_dir.join("config.toml");
        let config = if config_path.exists() {
            let content = fs::read_to_string(config_path).unwrap_or_default();
            toml::from_str(&content).unwrap_or_default()
        } else {
            let default_config = Config::default();
            let content = toml::to_string(&default_config).unwrap_or_default();
            fs::write(config_path, content).ok();
            default_config
        };

        Self { data_dir, config }
    }

    pub fn get_today_path(&self) -> PathBuf {
        self.data_dir.join("today.md")
    }

    pub fn get_journal_path(&self) -> PathBuf {
        self.data_dir.join("journal.md")
    }

    pub fn load_today(&self) -> (String, String) {
        let path = self.get_today_path();
        if path.exists() {
            let content = fs::read_to_string(path).unwrap_or_default();
            let lines: Vec<&str> = content.lines().collect();
            if lines.is_empty() {
                return (self.format_date(Local::now()), String::new());
            }
            let date_line = lines[0].trim_start_matches("# ").to_string();
            let body = lines[1..].join("
").trim().to_string();
            (date_line, body)
        } else {
            (self.format_date(Local::now()), String::new())
        }
    }

    pub fn save_today(&self, date: &str, content: &str) {
        let path = self.get_today_path();
        let full_content = format!("# {}

{}", date, content);
        fs::write(path, full_content).expect("Failed to save today.md");
    }

    pub fn load_journal(&self) -> String {
        let path = self.get_journal_path();
        if path.exists() {
            fs::read_to_string(path).unwrap_or_default()
        } else {
            String::new()
        }
    }

    pub fn aggregate_if_needed(&self) {
        let today_path = self.get_today_path();
        if !today_path.exists() {
            return;
        }

        let metadata = fs::metadata(&today_path).expect("Failed to read metadata");
        let modified: chrono::DateTime<Local> = metadata.modified().unwrap().into();
        let now = Local::now();

        if modified.date_naive() < now.date_naive() {
            let content = fs::read_to_string(&today_path).unwrap_or_default();
            if !content.trim().is_empty() && content.lines().count() > 1 {
                let mut journal = self.load_journal();
                if !journal.is_empty() {
                    journal.push_str("

");
                    if self.config.add_separator {
                        journal.push_str("---

");
                    }
                }
                journal.push_str(&content);
                fs::write(self.get_journal_path(), journal).expect("Failed to update journal.md");
            }
            // Clear today.md for the new day
            fs::remove_file(&today_path).ok();
        }
    }

    pub fn format_date(&self, dt: chrono::DateTime<Local>) -> String {
        match self.config.date_format {
            1 => dt.format("%A %e %B %Y").to_string(), // Tuesday 20 January 2026
            2 => format!("{} ({})", dt.format("%Y-%m-%d"), dt.format("%a")), // 2026-01-20 (Tue)
            3 => dt.format("%b %e, %Y").to_string(), // Jan 20, 2026
            _ => dt.format("%A %e %B %Y").to_string(),
        }
    }
}
