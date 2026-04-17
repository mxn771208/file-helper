use file_helper_logging::{logging, Type};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub output_dir: String,
    pub theme: String,
    pub version: String,
    pub activation: String,
    pub license: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            output_dir: String::new(),
            theme: "system".to_string(),
            version: "1.0.0".to_string(),
            activation: String::new(),
            license: String::new(),
        }
    }
}

fn get_settings_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("settings.json")
}

fn load_app_settings(app: &tauri::AppHandle) -> AppSettings {
    let path = get_settings_path(app);
    if path.exists() {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str(&content) {
                return settings;
            }
        }
    }
    AppSettings::default()
}

fn save_app_settings_to_file(app: &tauri::AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = get_settings_path(app);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationResult {
    pub success: bool,
    pub message: String,
    pub version: String,
    pub expiry: Option<String>,
    pub device_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineInfo {
    pub machine_code: String,
    pub cpu_id: String,
    pub disk_id: String,
    pub board_id: String,
}

#[tauri::command]
pub fn get_machine_code() -> MachineInfo {
    let cpu_id = get_cpu_serial();
    let disk_id = get_disk_serial();
    let board_id = get_board_serial();

    let mut hasher = Md5::new();
    hasher.update(cpu_id.as_bytes());
    hasher.update(disk_id.as_bytes());
    hasher.update(board_id.as_bytes());
    let result = hasher.finalize();

    let machine_code = format!(
        "{:02X}{:02X}{:02X}-{:02X}{:02X}{:02X}-{:02X}{:02X}{:02X}",
        result[0],
        result[1],
        result[2],
        result[3],
        result[4],
        result[5],
        result[6],
        result[7],
        result[8]
    );

    MachineInfo {
        machine_code,
        cpu_id,
        disk_id,
        board_id,
    }
}

#[tauri::command]
pub fn validate_activation_code(activation_code: String, machine_code: String) -> ActivationResult {
    if activation_code.is_empty() || machine_code.is_empty() {
        return ActivationResult {
            success: false,
            message: "激活码或机器码不能为空".to_string(),
            version: "free".to_string(),
            expiry: None,
            device_count: None,
        };
    }

    let decoded = base64_decode(&activation_code);
    if decoded.is_empty() {
        return ActivationResult {
            success: false,
            message: "激活码格式无效".to_string(),
            version: "free".to_string(),
            expiry: None,
            device_count: None,
        };
    }

    let content = String::from_utf8_lossy(&decoded);
    let parts: Vec<&str> = content.split('|').collect();

    if parts.len() < 3 {
        return ActivationResult {
            success: false,
            message: "激活码内容无效".to_string(),
            version: "free".to_string(),
            expiry: None,
            device_count: None,
        };
    }

    let stored_machine_code = parts[0];
    let version = parts[1];

    if stored_machine_code != machine_code {
        return ActivationResult {
            success: false,
            message: "机器码不匹配，该激活码无法在此设备使用".to_string(),
            version: "free".to_string(),
            expiry: None,
            device_count: None,
        };
    }

    let version_map: HashMap<&str, (&str, i32)> = HashMap::from([
        ("free", ("免费版", 0)),
        ("personal", ("个人终身版", 1)),
        ("enterprise", ("企业终身版", 3)),
        ("custom", ("定制版", 99)),
    ]);

    let (version_name, device_limit) = version_map.get(version).cloned().unwrap_or(("未知版本", 0));

    ActivationResult {
        success: true,
        message: format!("激活成功，当前版本: {}", version_name),
        version: version.to_string(),
        expiry: None,
        device_count: Some(device_limit),
    }
}

#[tauri::command]
pub fn get_app_settings(app: tauri::AppHandle) -> AppSettings {
    load_app_settings(&app)
}

#[tauri::command]
pub fn save_app_settings(app: tauri::AppHandle, settings: AppSettings) -> Result<(), String> {
    logging!(info, Type::System, "保存设置: {:?}", settings.theme);
    save_app_settings_to_file(&app, &settings)
}

#[tauri::command]
pub fn get_license(app: tauri::AppHandle) -> String {
    let settings = load_app_settings(&app);
    settings.license
}

fn base64_decode(input: &str) -> Vec<u8> {
    const BASE64_TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let input = input.replace(['\n', '\r', ' '], "");
    let mut output = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits_collected = 0;

    for c in input.chars() {
        if c == '=' {
            break;
        }

        let value = BASE64_TABLE
            .iter()
            .position(|&x| x as char == c)
            .unwrap_or(0) as u32;
        buffer = (buffer << 6) | value;
        bits_collected += 6;

        if bits_collected >= 8 {
            bits_collected -= 8;
            output.push((buffer >> bits_collected) as u8);
            buffer &= (1 << bits_collected) - 1;
        }
    }

    output
}

fn get_cpu_serial() -> String {
    use sysinfo::System;

    let sys = System::new_all();
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        let vendor_id = cpu.vendor_id();
        let brand = cpu.brand();
        let mut hasher = Md5::new();
        hasher.update(vendor_id.as_bytes());
        hasher.update(brand.as_bytes());
        let result = hasher.finalize();
        return format!(
            "{:02X}{:02X}{:02X}{:02X}",
            result[0], result[1], result[2], result[3]
        );
    }
    "CPU000000000000".to_string()
}

fn get_disk_serial() -> String {
    use sysinfo::Disks;

    let disks = Disks::new_with_refreshed_list();
    if let Some(disk) = disks.list().first() {
        let mount_point = disk.mount_point().to_string_lossy();
        let mut hasher = Md5::new();
        hasher.update(mount_point.as_bytes());
        let result = hasher.finalize();
        return format!(
            "{:02X}{:02X}{:02X}{:02X}",
            result[0], result[1], result[2], result[3]
        );
    }
    "DISK000000000".to_string()
}

fn get_board_serial() -> String {
    let machine_id = std::fs::read_to_string("/etc/machine-id")
        .or_else(|_| std::fs::read_to_string("/var/lib/dbus/machine-id"))
        .unwrap_or_default();
    let id = machine_id.trim();
    if !id.is_empty() {
        let mut hasher = Md5::new();
        hasher.update(id.as_bytes());
        let result = hasher.finalize();
        return format!(
            "{:02X}{:02X}{:02X}{:02X}",
            result[0], result[1], result[2], result[3]
        );
    }
    "BOARDLINUX000".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub cpu_model: String,
    pub os_name: String,
    pub os_version: String,
}

#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    let (cpu_model, os_name, os_version) = get_system_info_internal();
    SystemInfo {
        cpu_model,
        os_name,
        os_version,
    }
}

fn get_system_info_internal() -> (String, String, String) {
    use sysinfo::System;

    let sys = System::new_all();
    let cpus = sys.cpus();
    let cpu_model = if let Some(cpu) = cpus.first() {
        cpu.brand().to_string()
    } else {
        System::cpu_arch().to_string()
    };

    let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
    let os_version = System::long_os_version().unwrap_or_else(|| "Unknown".to_string());
    (cpu_model, os_name, os_version)
}

const LICENSE_SALT: &[u8; 26] = b"file-helper-license-key-v1";

fn derive_license_key(machine_code: &str) -> Vec<u8> {
    let mut hasher = Md5::new();
    hasher.update(machine_code.as_bytes());
    hasher.update(LICENSE_SALT);
    hasher.finalize().to_vec()
}

fn xor_decrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()])
        .collect()
}

fn verify_license(license: &str, machine_code: &str) -> Option<(String, String)> {
    use base64::Engine;
    use chrono::NaiveDate;

    let key = derive_license_key(machine_code);
    let encrypted = base64::engine::general_purpose::STANDARD
        .decode(license)
        .ok()?;
    let decrypted = xor_decrypt(&encrypted, &key);
    let content = String::from_utf8(decrypted).ok()?;

    let parts: Vec<&str> = content.split('|').collect();
    if parts.len() != 2 {
        return None;
    }

    let expiry_date = NaiveDate::parse_from_str(parts[1], "%Y-%m-%d").ok()?;
    let today = chrono::Local::now().date_naive();

    if expiry_date < today {
        return None;
    }

    Some((parts[0].to_string(), parts[1].to_string()))
}

fn get_license_expiry(license: &str, machine_code: &str) -> Option<String> {
    use base64::Engine;

    let key = derive_license_key(machine_code);
    let encrypted = base64::engine::general_purpose::STANDARD
        .decode(license)
        .ok()?;
    let decrypted = xor_decrypt(&encrypted, &key);
    let content = String::from_utf8(decrypted).ok()?;

    let parts: Vec<&str> = content.split('|').collect();
    if parts.len() == 2 {
        Some(parts[1].to_string())
    } else {
        None
    }
}

#[tauri::command]
pub fn check_license(license: String, machine_code: String) -> ActivationResult {
    if license.is_empty() || machine_code.is_empty() {
        return ActivationResult {
            success: false,
            message: "激活码或机器码不能为空".to_string(),
            version: "basic".to_string(),
            expiry: None,
            device_count: None,
        };
    }

    match verify_license(&license, &machine_code) {
        Some((version, expiry)) if version == "premium" => ActivationResult {
            success: true,
            message: format!("激活成功，有效期至 {}", expiry),
            version: "premium".to_string(),
            expiry: Some(expiry),
            device_count: None,
        },
        _ => {
            let old_expiry = get_license_expiry(&license, &machine_code);
            ActivationResult {
                success: false,
                message: "激活码无效或已过期".to_string(),
                version: "basic".to_string(),
                expiry: old_expiry,
                device_count: None,
            }
        }
    }
}
