use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameFile {
    pub id: String,
    pub path: String,
    pub original_name: String,
    pub new_name: String,
    pub size: u64,
    pub modified: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameRule {
    pub rule_type: String,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameResult {
    pub id: String,
    pub original_path: String,
    pub new_path: String,
    pub success: bool,
    pub error: Option<String>,
}

static RENAME_HISTORY: std::sync::Mutex<Option<HashMap<String, String>>> =
    std::sync::Mutex::new(None);

#[tauri::command]
pub fn rename_files(
    files: Vec<String>,
    rule: RenameRule,
    output_dir: Option<String>,
) -> Result<Vec<RenameResult>, String> {
    let mut results = Vec::new();

    for (i, file_path) in files.iter().enumerate() {
        let path = Path::new(file_path);
        let original_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let mut rule_with_index = rule.clone();
        rule_with_index
            .params
            .insert("index".to_string(), (i + 1).to_string());

        let new_name = apply_rule(&original_name, &rule_with_index);
        let new_path = if let Some(ref out_dir) = output_dir {
            Path::new(out_dir)
                .join(&new_name)
                .to_string_lossy()
                .to_string()
        } else {
            let parent = path.parent().and_then(|p| p.to_str()).unwrap_or("");
            format!("{}/{}", parent, new_name)
        };

        let result = if Path::new(&new_path).exists() && file_path != &new_path {
            RenameResult {
                id: original_name.clone(),
                original_path: file_path.clone(),
                new_path: new_path.clone(),
                success: false,
                error: Some("目标文件已存在".to_string()),
            }
        } else if let Err(e) = fs::rename(file_path, &new_path) {
            RenameResult {
                id: original_name.clone(),
                original_path: file_path.clone(),
                new_path: new_path.clone(),
                success: false,
                error: Some(e.to_string()),
            }
        } else {
            if let Ok(mut history) = RENAME_HISTORY.lock() {
                *history = Some({
                    let mut map = history.take().unwrap_or_default();
                    map.insert(new_path.clone(), file_path.clone());
                    map
                });
            }
            RenameResult {
                id: original_name,
                original_path: file_path.clone(),
                new_path,
                success: true,
                error: None,
            }
        };

        results.push(result);
    }

    Ok(results)
}

#[tauri::command]
pub fn preview_rename(files: Vec<String>, rule: RenameRule) -> Vec<RenameFile> {
    files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let path = Path::new(f);
            let original_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();

            let mut rule_with_index = rule.clone();
            rule_with_index
                .params
                .insert("index".to_string(), (i + 1).to_string());

            let new_name = apply_rule(&original_name, &rule_with_index);
            let size = fs::metadata(f).map(|m| m.len()).unwrap_or(0);
            let modified = fs::metadata(f)
                .and_then(|m| m.modified())
                .map(|t| {
                    chrono::DateTime::<chrono::Utc>::from(t)
                        .format("%Y-%m-%d %H:%M:%S")
                        .to_string()
                })
                .unwrap_or_default();

            RenameFile {
                id: (i + 1).to_string(),
                path: f.clone(),
                original_name,
                new_name,
                size,
                modified,
                status: "pending".to_string(),
            }
        })
        .collect()
}

#[tauri::command]
pub fn undo_rename() -> Result<Vec<RenameResult>, String> {
    let mut results = Vec::new();

    if let Ok(mut history) = RENAME_HISTORY.lock() {
        if let Some(map) = history.take() {
            for (new_path, original_path) in map {
                if let Err(e) = fs::rename(&new_path, &original_path) {
                    results.push(RenameResult {
                        id: original_path.clone(),
                        original_path: new_path,
                        new_path: original_path.clone(),
                        success: false,
                        error: Some(e.to_string()),
                    });
                } else {
                    results.push(RenameResult {
                        id: original_path.clone(),
                        original_path: new_path,
                        new_path: original_path.clone(),
                        success: true,
                        error: None,
                    });
                }
            }
            return Ok(results);
        }
    }

    Err("没有可撤销的操作".to_string())
}

fn apply_rule(name: &str, rule: &RenameRule) -> String {
    let (stem, ext) = split_filename(name);

    match rule.rule_type.as_str() {
        "prefix" => {
            let prefix = rule.params.get("value").cloned().unwrap_or_default();
            format!("{}{}", prefix, name)
        }
        "suffix" => {
            let suffix = rule.params.get("value").cloned().unwrap_or_default();
            if ext.is_empty() {
                format!("{}{}", stem, suffix)
            } else {
                format!("{}_{}{}", stem, suffix, ext)
            }
        }
        "replace" => {
            let search = rule.params.get("search").cloned().unwrap_or_default();
            let replace = rule.params.get("replace").cloned().unwrap_or_default();
            name.replace(&search, &replace)
        }
        "number" => {
            let start: usize = rule
                .params
                .get("start")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            let step: usize = rule
                .params
                .get("step")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            let index: usize = rule
                .params
                .get("index")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            let num = start + (index - 1) * step;
            let digit_count: usize = rule
                .params
                .get("digitCount")
                .and_then(|s| s.parse().ok())
                .unwrap_or(3);
            let number_mode = rule
                .params
                .get("numberMode")
                .cloned()
                .unwrap_or_else(|| "suffix".to_string());
            let num_str = num.to_string();
            let zeros_needed = digit_count.saturating_sub(num_str.len());
            let padding = "0".repeat(zeros_needed);
            let padded_num = format!("{}{}", padding, num_str);

            match number_mode.as_str() {
                "replace" => {
                    if ext.is_empty() {
                        padded_num
                    } else {
                        format!("{}{}", padded_num, ext)
                    }
                }
                "replace_all" => padded_num,
                "prefix" => {
                    if ext.is_empty() {
                        format!("{}{}", padded_num, stem)
                    } else {
                        format!("{}_{}{}", padded_num, stem, ext)
                    }
                }
                _ => {
                    if ext.is_empty() {
                        format!("{}{}", stem, padded_num)
                    } else {
                        format!("{}_{}{}", stem, padded_num, ext)
                    }
                }
            }
        }
        "remove" => {
            let chars = rule.params.get("chars").cloned().unwrap_or_default();
            let mut result = name.to_string();
            for c in chars.chars() {
                result = result.replace(c, "");
            }
            result
        }
        _ => name.to_string(),
    }
}

fn split_filename(name: &str) -> (String, String) {
    if let Some(pos) = name.rfind('.') {
        let stem = name[..pos].to_string();
        let ext = name[pos..].to_string();
        (stem, ext)
    } else {
        (name.to_string(), String::new())
    }
}
