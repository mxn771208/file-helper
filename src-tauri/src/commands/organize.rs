use file_helper_logging::{logging, Type};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeResult {
    pub file: String,
    pub success: bool,
    pub message: String,
    pub category: Option<String>,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCategory {
    pub name: String,
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateFile {
    pub hash: String,
    pub files: Vec<String>,
    pub size: u64,
}

static DEFAULT_CATEGORIES: &[(&str, &[&str])] = &[
    ("图片", &["jpg", "jpeg", "png", "gif", "bmp", "webp", "svg"]),
    (
        "文档",
        &[
            "doc", "docx", "pdf", "txt", "xls", "xlsx", "ppt", "pptx", "md", "csv",
        ],
    ),
    ("视频", &["mp4", "avi", "mkv", "mov", "wmv", "flv"]),
    ("音频", &["mp3", "wav", "flac", "aac", "ogg", "m4a"]),
    ("压缩包", &["zip", "rar", "7z", "tar", "gz"]),
];

#[tauri::command]
pub fn classify_files(
    files: Vec<String>,
    output_dir: String,
    use_subdirs: bool,
) -> Vec<OrganizeResult> {
    let mut results = Vec::new();

    for file_path in files {
        let path = Path::new(&file_path);
        if !path.exists() {
            results.push(OrganizeResult {
                file: file_path.clone(),
                success: false,
                message: "文件不存在".to_string(),
                category: None,
                target: None,
            });
            continue;
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let mut category = "其他".to_string();
        for (cat, exts) in DEFAULT_CATEGORIES {
            if exts.contains(&ext.as_str()) {
                category = cat.to_string();
                break;
            }
        }

        let target_dir = if use_subdirs {
            Path::new(&output_dir).join(&category)
        } else {
            Path::new(&output_dir).to_path_buf()
        };

        if let Err(e) = fs::create_dir_all(&target_dir) {
            results.push(OrganizeResult {
                file: file_path.clone(),
                success: false,
                message: e.to_string(),
                category: Some(category),
                target: None,
            });
            continue;
        }

        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        let target_path = target_dir.join(file_name);

        let move_result = if path.is_file() {
            fs::rename(&path, &target_path)
                .or_else(|_| fs::copy(&path, &target_path).and_then(|_| fs::remove_file(&path)))
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "not a file",
            ))
        };

        match move_result {
            Ok(_) => results.push(OrganizeResult {
                file: file_path,
                success: true,
                message: "分类成功".to_string(),
                category: Some(category),
                target: Some(target_path.to_string_lossy().to_string()),
            }),
            Err(e) => results.push(OrganizeResult {
                file: file_path,
                success: false,
                message: e.to_string(),
                category: Some(category),
                target: None,
            }),
        }
    }

    results
}

#[tauri::command]
pub fn delete_empty_dirs(dir: String) -> Vec<OrganizeResult> {
    let mut results = Vec::new();

    for entry in WalkDir::new(&dir)
        .contents_first(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir() {
            let path = entry.path();

            match fs::read_dir(path) {
                Ok(mut entries) => {
                    if entries.next().is_none() {
                        if let Err(e) = fs::remove_dir(path) {
                            results.push(OrganizeResult {
                                file: path.to_string_lossy().to_string(),
                                success: false,
                                message: e.to_string(),
                                category: None,
                                target: None,
                            });
                        } else {
                            results.push(OrganizeResult {
                                file: path.to_string_lossy().to_string(),
                                success: true,
                                message: "已删除".to_string(),
                                category: None,
                                target: None,
                            });
                        }
                    }
                }
                Err(e) => {
                    results.push(OrganizeResult {
                        file: path.to_string_lossy().to_string(),
                        success: false,
                        message: e.to_string(),
                        category: None,
                        target: None,
                    });
                }
            }
        }
    }

    results
}

#[tauri::command]
pub fn find_duplicates(dir: String, min_size: Option<u64>) -> Vec<DuplicateFile> {
    let mut hash_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut size_map: HashMap<String, u64> = HashMap::new();
    let min = min_size.unwrap_or(0);

    logging!(info, Type::Organize, "开始查找重复文件，目录: {}", dir);

    let mut file_count = 0;
    let mut hash_count = 0;

    for entry in WalkDir::new(&dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();

        if path.is_file() {
            if let Ok(metadata) = fs::metadata(path) {
                let size = metadata.len();

                if size < min {
                    logging!(
                        debug,
                        Type::Organize,
                        "跳过文件 {} (大小 {} < 最小 {})",
                        path.display(),
                        size,
                        min
                    );
                    continue;
                }

                logging!(
                    debug,
                    Type::Organize,
                    "处理文件: {} (大小: {})",
                    path.display(),
                    size
                );
                file_count += 1;
                let mut hasher = Md5::new();

                if let Ok(content) = fs::read(path) {
                    hasher.update(&content);
                    let hash = format!("{:x}", hasher.finalize());
                    hash_count += 1;

                    logging!(
                        debug,
                        Type::Organize,
                        "文件 {} 的哈希值: {}",
                        path.display(),
                        hash
                    );

                    hash_map
                        .entry(hash.clone())
                        .or_insert_with(Vec::new)
                        .push(path.to_string_lossy().to_string());
                    size_map.insert(hash.clone(), size);
                }
            }
        }
    }

    logging!(
        info,
        Type::Organize,
        "扫描完成，共扫描 {} 个文件，计算哈希 {} 个",
        file_count,
        hash_count
    );

    let duplicates: Vec<DuplicateFile> = hash_map
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(hash, files)| {
            let size = size_map.get(&hash).copied().unwrap_or(0);
            logging!(
                info,
                Type::Organize,
                "发现重复文件组: {} 个文件 - {:?}",
                files.len(),
                files
            );
            DuplicateFile { hash, files, size }
        })
        .collect();

    logging!(
        info,
        Type::Organize,
        "查找完成，共发现 {} 组重复文件",
        duplicates.len()
    );
    duplicates
}

#[tauri::command]
pub fn organize_by_date(
    files: Vec<String>,
    output_dir: String,
    date_format: String,
) -> Vec<OrganizeResult> {
    use chrono::{DateTime, Local};

    let mut results = Vec::new();

    for file_path in files {
        let path = Path::new(&file_path);

        if !path.exists() {
            results.push(OrganizeResult {
                file: file_path.clone(),
                success: false,
                message: "文件不存在".to_string(),
                category: None,
                target: None,
            });
            continue;
        }

        let modified = fs::metadata(path).ok().and_then(|m| m.modified().ok());

        let date_str = if let Some(time) = modified {
            let datetime: DateTime<Local> = time.into();
            match date_format.as_str() {
                "month" => datetime.format("%Y-%m").to_string(),
                "day" => datetime.format("%Y-%m-%d").to_string(),
                _ => datetime.format("%Y-%m").to_string(),
            }
        } else {
            "未知日期".to_string()
        };

        let target_dir = Path::new(&output_dir).join(&date_str);

        if let Err(e) = fs::create_dir_all(&target_dir) {
            results.push(OrganizeResult {
                file: file_path.clone(),
                success: false,
                message: e.to_string(),
                category: Some(date_str),
                target: None,
            });
            continue;
        }

        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        let target_path = target_dir.join(file_name);

        let move_result = fs::rename(&path, &target_path)
            .or_else(|_| fs::copy(&path, &target_path).and_then(|_| fs::remove_file(&path)));

        match move_result {
            Ok(_) => results.push(OrganizeResult {
                file: file_path,
                success: true,
                message: "归档成功".to_string(),
                category: Some(date_str),
                target: Some(target_path.to_string_lossy().to_string()),
            }),
            Err(e) => results.push(OrganizeResult {
                file: file_path,
                success: false,
                message: e.to_string(),
                category: Some(date_str),
                target: None,
            }),
        }
    }

    results
}
