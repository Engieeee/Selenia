use crate::models::ServerNode;
use base64::{engine::general_purpose, Engine as _};
use serde_json::Value;
use std::collections::HashMap;
use url::Url;
use uuid::Uuid;

pub fn decode_base64_flexible(input: &str) -> Option<String> {
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if cleaned.is_empty() {
        return None;
    }

    let padded = match cleaned.len() % 4 {
        2 => format!("{}==", cleaned),
        3 => format!("{}=", cleaned),
        _ => cleaned.clone(),
    };

    if let Ok(bytes) = general_purpose::STANDARD.decode(&padded) {
        if let Ok(s) = String::from_utf8(bytes) {
            return Some(s);
        }
    }
    if let Ok(bytes) = general_purpose::URL_SAFE.decode(&padded) {
        if let Ok(s) = String::from_utf8(bytes) {
            return Some(s);
        }
    }
    if let Ok(bytes) = general_purpose::STANDARD_NO_PAD.decode(&cleaned) {
        if let Ok(s) = String::from_utf8(bytes) {
            return Some(s);
        }
    }
    if let Ok(bytes) = general_purpose::URL_SAFE_NO_PAD.decode(&cleaned) {
        if let Ok(s) = String::from_utf8(bytes) {
            return Some(s);
        }
    }
    None
}

fn percent_decode_str(s: &str) -> String {
    url::form_urlencoded::parse(format!("k={}", s.replace('+', "%2B")).as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_else(|| s.to_string())
}

fn guess_country(name: &str) -> String {
    let upper = name.to_uppercase();
    let pairs = [
        ("🇩🇪", "DE"), ("GERMANY", "DE"), ("FRANKFURT", "DE"), ("DE-", "DE"), (" DE", "DE"), ("->DE", "DE"),
        ("🇷🇺", "RU"), ("RUSSIA", "RU"), ("MOSCOW", "RU"), ("РОССИЯ", "RU"), ("RU-", "RU"),
        ("🇳🇱", "NL"), ("NETHERLANDS", "NL"), ("AMSTERDAM", "NL"),
        ("🇺🇸", "US"), ("USA", "US"), ("UNITED STATES", "US"), ("NEW YORK", "US"),
        ("🇫🇮", "FI"), ("FINLAND", "FI"), ("HELSINKI", "FI"),
        ("🇸🇪", "SE"), ("SWEDEN", "SE"), ("STOCKHOLM", "SE"),
        ("🇬🇧", "GB"), ("UK", "GB"), ("LONDON", "GB"),
        ("🇹🇷", "TR"), ("TURKEY", "TR"), ("ISTANBUL", "TR"),
        ("🇦🇱", "AL"), ("ALBANIA", "AL"),
        ("🇲🇩", "MD"), ("MOLDOVA", "MD"),
        ("🇸🇬", "SG"), ("SINGAPORE", "SG"),
        ("🇯🇵", "JP"), ("JAPAN", "JP"), ("TOKYO", "JP"),
        ("🇫🇷", "FR"), ("FRANCE", "FR"), ("PARIS", "FR"),
        ("🇵🇱", "PL"), ("POLAND", "PL"), ("WARSAW", "PL"),
        ("🇰🇿", "KZ"), ("KAZAKHSTAN", "KZ"),
    ];
    for (needle, code) in pairs {
        if upper.contains(needle) || name.contains(needle) {
            return code.to_string();
        }
    }
    "UN".to_string()
}

pub fn parse_subscription_body(body: &str, sub_id: Option<String>) -> Vec<ServerNode> {
    let trimmed = body.trim();
    let text = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        decode_base64_flexible(trimmed).unwrap_or_else(|| trimmed.to_string())
    };

    let mut nodes = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some(node) = parse_single_uri(l, sub_id.clone()) {
            nodes.push(node);
        }
    }
    nodes
}

pub fn parse_single_uri(uri: &str, sub_id: Option<String>) -> Option<ServerNode> {
    let trimmed = uri.trim();
    if trimmed.starts_with("vless://") {
        parse_vless(trimmed, sub_id)
    } else if trimmed.starts_with("trojan://") {
        parse_trojan(trimmed, sub_id)
    } else if trimmed.starts_with("vmess://") {
        parse_vmess(trimmed, sub_id)
    } else if trimmed.starts_with("ss://") {
        parse_ss(trimmed, sub_id)
    } else {
        None
    }
}

fn parse_vless(uri: &str, sub_id: Option<String>) -> Option<ServerNode> {
    let parsed = Url::parse(uri).ok()?;
    let uuid = parsed.username().to_string();
    let host = parsed.host_str()?.to_string();
    let port = parsed.port().unwrap_or(443);

    let mut params: HashMap<String, String> = HashMap::new();
    params.insert("uuid".to_string(), uuid);
    for (k, v) in parsed.query_pairs() {
        params.insert(k.into_owned(), v.into_owned());
    }

    let name = parsed
        .fragment()
        .map(percent_decode_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("VLESS {}:{}", host, port));

    let security = params
        .get("security")
        .cloned()
        .unwrap_or_else(|| "none".to_string());
    let transport = params
        .get("type")
        .cloned()
        .unwrap_or_else(|| "tcp".to_string());
    let flow = params.get("flow").filter(|s| !s.is_empty()).cloned();
    let sni = params.get("sni").filter(|s| !s.is_empty()).cloned();
    let country = guess_country(&name);

    Some(ServerNode {
        id: Uuid::new_v4().to_string(),
        sub_id,
        name,
        protocol: "vless".to_string(),
        host,
        port,
        raw_uri: uri.to_string(),
        security,
        transport,
        flow,
        sni,
        country,
        ping: None,
        params,
    })
}

fn parse_trojan(uri: &str, sub_id: Option<String>) -> Option<ServerNode> {
    let parsed = Url::parse(uri).ok()?;
    let password = percent_decode_str(parsed.username());
    let host = parsed.host_str()?.to_string();
    let port = parsed.port().unwrap_or(443);

    let mut params: HashMap<String, String> = HashMap::new();
    params.insert("password".to_string(), password);
    for (k, v) in parsed.query_pairs() {
        params.insert(k.into_owned(), v.into_owned());
    }

    let name = parsed
        .fragment()
        .map(percent_decode_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("Trojan {}:{}", host, port));

    let security = params
        .get("security")
        .cloned()
        .unwrap_or_else(|| "tls".to_string());
    let transport = params
        .get("type")
        .cloned()
        .unwrap_or_else(|| "tcp".to_string());
    let sni = params.get("sni").filter(|s| !s.is_empty()).cloned();
    let country = guess_country(&name);

    Some(ServerNode {
        id: Uuid::new_v4().to_string(),
        sub_id,
        name,
        protocol: "trojan".to_string(),
        host,
        port,
        raw_uri: uri.to_string(),
        security,
        transport,
        flow: None,
        sni,
        country,
        ping: None,
        params,
    })
}

fn parse_vmess(uri: &str, sub_id: Option<String>) -> Option<ServerNode> {
    let encoded = uri.strip_prefix("vmess://")?;
    let json_str = decode_base64_flexible(encoded)?;
    let v: Value = serde_json::from_str(&json_str).ok()?;

    let host = v.get("add")?.as_str()?.to_string();
    let port: u16 = match v.get("port")? {
        Value::Number(n) => n.as_u64()? as u16,
        Value::String(s) => s.parse().ok()?,
        _ => return None,
    };
    let uuid = v.get("id")?.as_str()?.to_string();
    let name = v
        .get("ps")
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("VMess {}:{}", host, port));

    let transport = v
        .get("net")
        .and_then(|x| x.as_str())
        .unwrap_or("tcp")
        .to_string();
    let security = v
        .get("tls")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("none")
        .to_string();
    let sni = v
        .get("sni")
        .or_else(|| v.get("host"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let mut params = HashMap::new();
    params.insert("uuid".to_string(), uuid);
    if let Some(aid) = v.get("aid") {
        params.insert("aid".to_string(), aid.to_string().trim_matches('"').to_string());
    }
    if let Some(scy) = v.get("scy").and_then(|x| x.as_str()) {
        params.insert("scy".to_string(), scy.to_string());
    }
    if let Some(path) = v.get("path").and_then(|x| x.as_str()) {
        params.insert("path".to_string(), path.to_string());
    }
    if let Some(h) = v.get("host").and_then(|x| x.as_str()) {
        params.insert("host".to_string(), h.to_string());
    }
    if let Some(fp) = v.get("fp").and_then(|x| x.as_str()) {
        params.insert("fp".to_string(), fp.to_string());
    }
    if let Some(alpn) = v.get("alpn").and_then(|x| x.as_str()) {
        params.insert("alpn".to_string(), alpn.to_string());
    }

    let country = guess_country(&name);

    Some(ServerNode {
        id: Uuid::new_v4().to_string(),
        sub_id,
        name,
        protocol: "vmess".to_string(),
        host,
        port,
        raw_uri: uri.to_string(),
        security,
        transport,
        flow: None,
        sni,
        country,
        ping: None,
        params,
    })
}

fn parse_ss(uri: &str, sub_id: Option<String>) -> Option<ServerNode> {
    let rest = uri.strip_prefix("ss://")?;
    let (main_part, frag) = match rest.split_once('#') {
        Some((a, b)) => (a, Some(percent_decode_str(b))),
        None => (rest, None),
    };
    let main_no_query = main_part.split('?').next().unwrap_or(main_part);

    let (method, password, host, port) = if let Some((userinfo, hostport)) = main_no_query.split_once('@') {
        let decoded_user = decode_base64_flexible(userinfo).unwrap_or_else(|| percent_decode_str(userinfo));
        let (m, p) = decoded_user.split_once(':')?;
        let (h, pt) = split_host_port(hostport)?;
        (m.to_string(), p.to_string(), h, pt)
    } else {
        let decoded = decode_base64_flexible(main_no_query)?;
        let (userinfo, hostport) = decoded.split_once('@')?;
        let (m, p) = userinfo.split_once(':')?;
        let (h, pt) = split_host_port(hostport)?;
        (m.to_string(), p.to_string(), h, pt)
    };

    let name = frag
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("SS {}:{}", host, port));
    let mut params = HashMap::new();
    params.insert("method".to_string(), method);
    params.insert("password".to_string(), password);
    let country = guess_country(&name);

    Some(ServerNode {
        id: Uuid::new_v4().to_string(),
        sub_id,
        name,
        protocol: "ss".to_string(),
        host,
        port,
        raw_uri: uri.to_string(),
        security: "none".to_string(),
        transport: "tcp".to_string(),
        flow: None,
        sni: None,
        country,
        ping: None,
        params,
    })
}

fn split_host_port(s: &str) -> Option<(String, u16)> {
    let trimmed = s.trim_end_matches('/');
    if trimmed.starts_with('[') {
        let end = trimmed.find(']')?;
        let host = trimmed[1..end].to_string();
        let port = trimmed.get(end + 2..)?.parse().ok()?;
        Some((host, port))
    } else {
        let idx = trimmed.rfind(':')?;
        let host = trimmed[..idx].to_string();
        let port = trimmed[idx + 1..].parse().ok()?;
        Some((host, port))
    }
}

pub fn parse_sub_userinfo(header: &str) -> (u64, u64, u64, Option<i64>) {
    let mut upload = 0u64;
    let mut download = 0u64;
    let mut total = 0u64;
    let mut expire: Option<i64> = None;

    for part in header.split(';') {
        if let Some((k, v)) = part.trim().split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim();
            match key.as_str() {
                "upload" => upload = val.parse().unwrap_or(0),
                "download" => download = val.parse().unwrap_or(0),
                "total" => total = val.parse().unwrap_or(0),
                "expire" => expire = val.parse().ok(),
                _ => {}
            }
        }
    }
    (upload, download, total, expire)
}

pub fn parse_profile_title(header: &str) -> Option<String> {
    let trimmed = header.trim();
    if let Some(b64) = trimmed.strip_prefix("base64:") {
        decode_base64_flexible(b64).map(|s| s.trim().to_string())
    } else if !trimmed.is_empty() {
        Some(trimmed.to_string())
    } else {
        None
    }
}
