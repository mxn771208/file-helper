use md5::{Digest, Md5};
use std::env;

fn derive_key(machine_code: &str) -> Vec<u8> {
    let salt = b"file-helper-license-key-v1";
    let mut hasher = Md5::new();
    hasher.update(machine_code.as_bytes());
    hasher.update(salt);
    hasher.finalize().to_vec()
}

fn xor_encrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()])
        .collect()
}

fn generate_license(version: &str, expiry: &str, machine_code: &str) -> String {
    let key = derive_key(machine_code);
    let data = format!("{}|{}", version, expiry);
    let encrypted = xor_encrypt(data.as_bytes(), &key);
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &encrypted)
}

fn verify_license(license: &str, machine_code: &str) -> Option<(String, String)> {
    use chrono::NaiveDate;

    let key = derive_key(machine_code);
    let encrypted =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, license).ok()?;
    let decrypted = xor_encrypt(&encrypted, &key);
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

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 3 {
        let machine_code = &args[1];
        let license = &args[2];

        match verify_license(license, machine_code) {
            Some((version, expiry)) => {
                println!("{},{}", version, expiry);
            }
            None => {
                println!("Invalid or expired");
            }
        }
    } else if args.len() == 4 {
        let machine_code = &args[1];
        let expiry = &args[3];
        let license = generate_license("premium", expiry, machine_code);
        println!("{}", license);
    } else {
        println!("Usage:");
        println!("  Generate: license-gen <machine_code> generate <expiry_date>");
        println!("  Verify:   license-gen <machine_code> <license>");
        println!("  Example: license-gen ABC123 generate 2025-12-31");
    }
}
