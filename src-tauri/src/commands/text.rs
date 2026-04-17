use encoding_rs::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedItem {
    pub value: String,
    pub source_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextProcessResult {
    pub file: String,
    pub success: bool,
    pub message: String,
    pub encoding: Option<String>,
    pub data: Option<Vec<ExtractedItem>>,
}

#[tauri::command]
pub fn read_text_file(path: String, encoding: Option<String>) -> Result<String, String> {
    let enc = encoding.unwrap_or_else(|| "UTF-8".to_string());
    let file_content = fs::read(&path).map_err(|e| e.to_string())?;
    let (decoded, _, had_errors) = if enc.to_uppercase() == "GBK" || enc.to_uppercase() == "GB2312"
    {
        GBK.decode(&file_content)
    } else {
        UTF_8.decode(&file_content)
    };
    if had_errors {
        return Err("解码时出现错误".to_string());
    }
    Ok(decoded.into_owned())
}

#[tauri::command]
pub fn write_text_file(
    path: String,
    content: String,
    encoding: Option<String>,
) -> Result<TextProcessResult, String> {
    let enc = encoding.unwrap_or_else(|| "UTF-8".to_string());
    let encoded = if enc.to_uppercase() == "GBK" || enc.to_uppercase() == "GB2312" {
        let (s, _, _) = GBK.encode(&content);
        s.into_owned()
    } else {
        content.into_bytes()
    };
    fs::write(&path, encoded).map_err(|e| e.to_string())?;
    Ok(TextProcessResult {
        file: path,
        success: true,
        message: "文件保存成功".to_string(),
        encoding: None,
        data: None,
    })
}

#[tauri::command]
pub fn batch_replace(
    files: Vec<String>,
    search: String,
    replace: String,
    output_dir: Option<String>,
) -> Vec<TextProcessResult> {
    files
        .iter()
        .map(|f| {
            let content = match fs::read_to_string(f) {
                Ok(c) => c,
                Err(e) => {
                    return TextProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                        encoding: None,
                        data: None,
                    };
                }
            };
            let new_content = content.replace(&search, &replace);
            let out_path = output_dir
                .as_ref()
                .map(|d| {
                    let name = Path::new(f)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.txt");
                    Path::new(d).join(name).to_string_lossy().to_string()
                })
                .unwrap_or_else(|| f.clone());
            match fs::write(&out_path, new_content) {
                Ok(_) => TextProcessResult {
                    file: f.clone(),
                    success: true,
                    message: "替换成功".to_string(),
                    encoding: None,
                    data: None,
                },
                Err(e) => TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                    encoding: None,
                    data: None,
                },
            }
        })
        .collect()
}

#[tauri::command]
pub fn delete_empty_lines(
    files: Vec<String>,
    output_dir: Option<String>,
) -> Vec<TextProcessResult> {
    files
        .iter()
        .map(|f| {
            let content = match fs::read_to_string(f) {
                Ok(c) => c,
                Err(e) => {
                    return TextProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                        encoding: None,
                        data: None,
                    }
                }
            };
            let new_content: String = content
                .lines()
                .filter(|line| !line.trim().is_empty())
                .collect::<Vec<_>>()
                .join("\n");

            // 保留文件末尾的换行符（如果有）
            let final_content = if content.ends_with('\n') && !new_content.is_empty() {
                format!("{}\n", new_content)
            } else {
                new_content
            };

            let out_path = output_dir
                .as_ref()
                .map(|d| {
                    let name = Path::new(f)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.txt");
                    Path::new(d).join(name).to_string_lossy().to_string()
                })
                .unwrap_or_else(|| f.clone());
            match fs::write(&out_path, final_content) {
                Ok(_) => TextProcessResult {
                    file: f.clone(),
                    success: true,
                    message: "删除空行成功".to_string(),
                    encoding: None,
                    data: None,
                },
                Err(e) => TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                    encoding: None,
                    data: None,
                },
            }
        })
        .collect()
}

#[tauri::command]
pub fn delete_keyword_lines(
    files: Vec<String>,
    keywords: Vec<String>,
    output_dir: Option<String>,
) -> Vec<TextProcessResult> {
    files
        .iter()
        .map(|f| {
            let content = match fs::read_to_string(f) {
                Ok(c) => c,
                Err(e) => {
                    return TextProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                        encoding: None,
                        data: None,
                    }
                }
            };
            let new_content: String = content
                .lines()
                .filter(|line| !keywords.iter().any(|kw| line.contains(kw)))
                .collect::<Vec<_>>()
                .join("\n");

            let final_content = if content.ends_with('\n') && !new_content.is_empty() {
                format!("{}\n", new_content)
            } else {
                new_content
            };

            let out_path = output_dir
                .as_ref()
                .map(|d| {
                    let name = Path::new(f)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.txt");
                    Path::new(d).join(name).to_string_lossy().to_string()
                })
                .unwrap_or_else(|| f.clone());
            match fs::write(&out_path, final_content) {
                Ok(_) => TextProcessResult {
                    file: f.clone(),
                    success: true,
                    message: format!("删除包含关键词的行成功，删除 {} 行", keywords.len()),
                    encoding: None,
                    data: None,
                },
                Err(e) => TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                    encoding: None,
                    data: None,
                },
            }
        })
        .collect()
}

#[tauri::command]
pub fn get_available_encodings() -> Vec<String> {
    vec![
        "UTF-8".to_string(),
        "GBK".to_string(),
        "GB2312".to_string(),
        "BIG5".to_string(),
        "SHIFT_JIS".to_string(),
        "ISO-8859-1".to_string(),
        "ISO-8859-2".to_string(),
        "ISO-8859-5".to_string(),
        "ISO-8859-6".to_string(),
        "ISO-8859-7".to_string(),
        "ISO-8859-8".to_string(),
        "WINDOWS-1250".to_string(),
        "WINDOWS-1251".to_string(),
        "WINDOWS-1252".to_string(),
        "WINDOWS-1253".to_string(),
        "WINDOWS-1254".to_string(),
        "WINDOWS-1255".to_string(),
        "WINDOWS-1256".to_string(),
        "WINDOWS-1257".to_string(),
        "WINDOWS-1258".to_string(),
        "WINDOWS-874".to_string(),
        "EUC-KR".to_string(),
        "EUC-JP".to_string(),
        "EUC-TW".to_string(),
        "HZ".to_string(),
        "GB18030".to_string(),
        "MACINTOSH".to_string(),
        "IBM850".to_string(),
        "IBM866".to_string(),
        "KOI8-R".to_string(),
        "KOI8-U".to_string(),
    ]
}

fn get_encoding_by_name(name: &str) -> Option<&'static encoding_rs::Encoding> {
    encoding_rs::Encoding::for_label(name.as_bytes())
}

fn detect_encoding(bytes: &[u8]) -> (&'static encoding_rs::Encoding, String) {
    if String::from_utf8(bytes.to_vec()).is_ok() {
        return (encoding_rs::UTF_8, "UTF-8".to_string());
    }
    let (decoded, _, had_errors) = encoding_rs::GBK.decode(bytes);
    if !had_errors && !decoded.contains('\u{FFFD}') {
        return (encoding_rs::GBK, "GBK".to_string());
    }
    let (decoded, _, had_errors) = encoding_rs::BIG5.decode(bytes);
    if !had_errors && !decoded.contains('\u{FFFD}') {
        return (encoding_rs::BIG5, "BIG5".to_string());
    }
    let (decoded, _, had_errors) = encoding_rs::SHIFT_JIS.decode(bytes);
    if !had_errors && !decoded.contains('\u{FFFD}') {
        return (encoding_rs::SHIFT_JIS, "SHIFT_JIS".to_string());
    }
    (encoding_rs::GBK, "GBK".to_string())
}

#[tauri::command]
pub fn detect_file_encoding(file: String) -> Result<String, String> {
    let file_content = fs::read(&file).map_err(|e| e.to_string())?;
    let (_, encoding) = detect_encoding(&file_content);
    Ok(encoding)
}

#[tauri::command]
pub fn convert_encoding(
    files: Vec<String>,
    to_encoding: String,
    output_dir: Option<String>,
) -> Vec<TextProcessResult> {
    let to_enc = get_encoding_by_name(&to_encoding);
    files
        .iter()
        .map(|f| {
            let file_content = match fs::read(f) {
                Ok(c) => c,
                Err(e) => {
                    return TextProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                        encoding: None,
                        data: None,
                    }
                }
            };
            let (from_enc, detected_encoding) = detect_encoding(&file_content);
            let (decoded, _, had_errors) = from_enc.decode(&file_content);
            if had_errors {
                return TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: format!("无法解码文件，检测到的编码: {}", detected_encoding),
                    encoding: Some(detected_encoding.clone()),
                    data: None,
                };
            }
            let decoded_str = decoded.into_owned();
            let encoded = if let Some(enc) = to_enc {
                let (s, _, _) = enc.encode(&decoded_str);
                s.into_owned()
            } else {
                decoded_str.into_bytes()
            };
            let out_path = output_dir
                .as_ref()
                .map(|d| {
                    let name = Path::new(f)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.txt");
                    Path::new(d).join(name).to_string_lossy().to_string()
                })
                .unwrap_or_else(|| f.clone());
            match fs::write(&out_path, encoded) {
                Ok(_) => TextProcessResult {
                    file: f.clone(),
                    success: true,
                    message: format!(
                        "检测编码: {} -> 目标: {} 转换成功",
                        detected_encoding, to_encoding
                    ),
                    encoding: Some(detected_encoding),
                    data: None,
                },
                Err(e) => TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                    encoding: Some(detected_encoding),
                    data: None,
                },
            }
        })
        .collect()
}

#[tauri::command]
pub fn merge_files(files: Vec<String>, output_path: String) -> TextProcessResult {
    let mut merged = String::new();
    for (i, f) in files.iter().enumerate() {
        match fs::read_to_string(f) {
            Ok(content) => {
                if i > 0 {
                    merged.push_str("\n");
                }
                merged.push_str(&content);
            }
            Err(e) => {
                return TextProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                    encoding: None,
                    data: None,
                }
            }
        }
    }
    match fs::write(&output_path, merged) {
        Ok(_) => TextProcessResult {
            file: output_path,
            success: true,
            message: "合并成功".to_string(),
            encoding: None,
            data: None,
        },
        Err(e) => TextProcessResult {
            file: output_path,
            success: false,
            message: e.to_string(),
            encoding: None,
            data: None,
        },
    }
}

#[tauri::command]
pub fn extract_data(files: Vec<String>, data_type: String) -> Vec<TextProcessResult> {
    let pattern = match data_type.as_str() {
        "phone" => r"1[3-9]\d{9}",
        "email" => r"[\w.+-]+@[\w-]+\.[\w.-]+",
        "url" => r"https?://[^\s]+",
        _ => {
            return vec![TextProcessResult {
                file: "".to_string(),
                success: false,
                message: "不支持的数据类型".to_string(),
                encoding: None,
                data: None,
            }]
        }
    };
    let re = Regex::new(pattern).unwrap();

    files
        .iter()
        .map(|file| {
            let content = match fs::read_to_string(file) {
                Ok(c) => c,
                Err(e) => {
                    return TextProcessResult {
                        file: file.clone(),
                        success: false,
                        message: e.to_string(),
                        encoding: None,
                        data: None,
                    };
                }
            };
            let matches: Vec<ExtractedItem> = re
                .find_iter(&content)
                .map(|m| ExtractedItem {
                    value: m.as_str().to_string(),
                    source_file: file.clone(),
                })
                .collect();
            TextProcessResult {
                file: file.clone(),
                success: true,
                message: format!("提取到 {} 个{} 数据", matches.len(), data_type),
                encoding: None,
                data: Some(matches),
            }
        })
        .collect()
}

#[tauri::command]
pub fn write_csv_file(path: String, content: Vec<u8>) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| e.to_string())
}
