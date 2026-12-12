use hmac::{Hmac, Mac, KeyInit}; // <-- ДОБАВЛЕНО: KeyInit
use sha2::Sha256;
use std::collections::BTreeMap;

type HmacSha256 = Hmac<Sha256>;

pub fn validate_telegram_init_data(init_data: &str, bot_token: &str) -> Result<BTreeMap<String, String>, String> {
    let parsed: BTreeMap<String, String> = serde_urlencoded::from_str(init_data)
        .map_err(|_| "Invalid init data format".to_string())?;

    let provided_hash = parsed.get("hash").ok_or("Missing hash")?.clone();
    let mut data_to_check = parsed.clone();
    data_to_check.remove("hash");

    let data_check_string: String = data_to_check
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<String>>()
        .join("\n");

    let mut mac = HmacSha256::new_from_slice(b"WebAppData")
        .map_err(|_| "Invalid key length")?;
    mac.update(bot_token.as_bytes());
    let secret_key = mac.finalize().into_bytes();

    let mut expected_mac = HmacSha256::new_from_slice(&secret_key).map_err(|_| "Invalid key length")?;
    expected_mac.update(data_check_string.as_bytes());
    let expected_hash = hex::encode(expected_mac.finalize().into_bytes());

    if expected_hash == provided_hash {
        Ok(parsed)
    } else {
        Err("Invalid hash signature".to_string())
    }
}