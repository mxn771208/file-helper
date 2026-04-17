use file_helper_logging::{logging, Type};
use image::{imageops, GenericImageView, ImageEncoder};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageInfo {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
}

#[tauri::command]
pub fn save_image_data(path: String, data: Vec<u8>) -> Result<(), String> {
    if let Some(parent) = Path::new(&path).parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&path, data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_file_binary(path: String) -> Result<Vec<u8>, String> {
    std::fs::read(&path).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageResizeConfig {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub scale: Option<f32>,
    pub keep_aspect: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotateConfig {
    pub angle: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessResult {
    pub file: String,
    pub success: bool,
    pub message: String,
}

#[tauri::command]
pub fn read_image_info(path: String) -> Result<ImageInfo, String> {
    let img = image::open(&path).map_err(|e| e.to_string())?;
    let (width, height) = img.dimensions();
    let format = Path::new(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("unknown")
        .to_lowercase();
    Ok(ImageInfo {
        path,
        width,
        height,
        format,
    })
}

#[tauri::command]
pub fn process_image(
    input_path: String,
    output_path: String,
    operation: String,
    quality: Option<u8>,
) -> ImageProcessResult {
    let img = match image::open(&input_path) {
        Ok(i) => i,
        Err(e) => {
            return ImageProcessResult {
                file: output_path.clone(),
                success: false,
                message: format!("读取图片失败: {}", e),
            }
        }
    };

    let quality = quality.unwrap_or(85);
    let ext = Path::new(&output_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();

    let mut error_msg = String::new();

    if let Some(parent) = Path::new(&output_path).parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).ok();
        }
    }

    match ext.as_str() {
        "jpg" | "jpeg" => {
            let rgb_img = img.to_rgb8();
            let mut output = Vec::new();
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, quality);
            if let Err(e) = encoder.write_image(
                &rgb_img,
                rgb_img.width(),
                rgb_img.height(),
                image::ExtendedColorType::Rgb8,
            ) {
                error_msg = format!("编码失败: {}", e);
            } else if let Err(e) = std::fs::write(&output_path, output) {
                error_msg = format!("保存失败: {}", e);
            }
        }
        "png" => {
            let rgba_img = img.to_rgba8();
            let mut file = match std::fs::File::create(&output_path) {
                Ok(f) => f,
                Err(e) => {
                    error_msg = format!("创建文件失败: {}", e);
                    return ImageProcessResult {
                        file: output_path,
                        success: false,
                        message: error_msg,
                    };
                }
            };
            {
                use std::io::BufWriter;
                let mut writer = BufWriter::new(&mut file);
                let encoder = image::codecs::png::PngEncoder::new(&mut writer);
                if let Err(e) = encoder.write_image(
                    &rgba_img,
                    rgba_img.width(),
                    rgba_img.height(),
                    image::ExtendedColorType::Rgba8,
                ) {
                    error_msg = format!("编码失败: {}", e);
                }
            }
        }
        "bmp" => {
            let rgb_img = img.to_rgb8();
            let mut output = Vec::new();
            let encoder = image::codecs::bmp::BmpEncoder::new(&mut output);
            if let Err(e) = encoder.write_image(
                &rgb_img,
                rgb_img.width(),
                rgb_img.height(),
                image::ExtendedColorType::Rgb8,
            ) {
                error_msg = format!("编码失败: {}", e);
            } else if let Err(e) = std::fs::write(&output_path, output) {
                error_msg = format!("保存失败: {}", e);
            }
        }
        _ => {
            if let Err(e) = img.save(&output_path) {
                error_msg = format!("保存失败: {}", e);
            }
        }
    }

    let message = if operation == "convert" {
        "图片转换完成".to_string()
    } else {
        "图片压缩完成".to_string()
    };

    if !error_msg.is_empty() {
        return ImageProcessResult {
            file: output_path,
            success: false,
            message: error_msg,
        };
    }

    ImageProcessResult {
        file: output_path,
        success: true,
        message,
    }
}

#[tauri::command]
pub fn batch_resize(
    files: Vec<String>,
    output_dir: String,
    config: ImageResizeConfig,
) -> Vec<ImageProcessResult> {
    logging!(
        debug,
        Type::Image,
        "batch_resize called, output_dir: '{}'",
        output_dir
    );

    files
        .iter()
        .map(|f| {
            let img = match image::open(f) {
                Ok(i) => i,
                Err(e) => {
                    return ImageProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                    }
                }
            };

            let resized = if let Some(scale) = config.scale {
                let new_width = (img.width() as f32 * scale) as u32;
                let new_height = (img.height() as f32 * scale) as u32;
                img.resize(new_width, new_height, imageops::FilterType::Lanczos3)
            } else if config.keep_aspect {
                let tw = config.width.unwrap_or(img.width());
                let th = config.height.unwrap_or(img.height());
                img.resize(tw, th, imageops::FilterType::Lanczos3)
            } else {
                let tw = config.width.unwrap_or(img.width());
                let th = config.height.unwrap_or(img.height());
                img.resize_exact(tw, th, imageops::FilterType::Lanczos3)
            };

            let file_name = Path::new(f)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("output.png");
            let out_path = if output_dir.is_empty() {
                Path::new(f).with_file_name(file_name)
            } else {
                Path::new(&output_dir).join(file_name)
            };

            if let Some(parent) = out_path.parent() {
                if !parent.exists() {
                    std::fs::create_dir_all(parent).ok();
                }
            }

            match resized.save(&out_path) {
                Ok(_) => ImageProcessResult {
                    file: f.clone(),
                    success: true,
                    message: "缩放成功".to_string(),
                },
                Err(e) => ImageProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                },
            }
        })
        .collect()
}

#[tauri::command]
pub fn batch_rotate(
    files: Vec<String>,
    output_dir: String,
    config: RotateConfig,
) -> Vec<ImageProcessResult> {
    files
        .iter()
        .map(|f| {
            let img = match image::open(f) {
                Ok(i) => i,
                Err(e) => {
                    return ImageProcessResult {
                        file: f.clone(),
                        success: false,
                        message: e.to_string(),
                    }
                }
            };

            let rotated = match config.angle {
                90 => img.rotate90(),
                180 => img.rotate180(),
                270 => img.rotate270(),
                _ => img,
            };

            let file_name = Path::new(f)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("output.png");
            let out_path = if output_dir.is_empty() {
                Path::new(f).with_file_name(file_name)
            } else {
                Path::new(&output_dir).join(file_name)
            };

            if let Some(parent) = out_path.parent() {
                if !parent.exists() {
                    std::fs::create_dir_all(parent).ok();
                }
            }

            match rotated.save(&out_path) {
                Ok(_) => ImageProcessResult {
                    file: f.clone(),
                    success: true,
                    message: "旋转成功".to_string(),
                },
                Err(e) => ImageProcessResult {
                    file: f.clone(),
                    success: false,
                    message: e.to_string(),
                },
            }
        })
        .collect()
}
