use crate::models::{AppSettings, ServerNode};
use serde_json::{json, Map, Value};
use std::path::Path;

pub fn build_xray_config(
    node: &ServerNode,
    settings: &AppSettings,
    bin_dir: &Path,
) -> Result<Value, String> {
    let listen_addr = if settings.allow_lan || settings.hotspot_access {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };

    let socks_port = settings.local_port;
    let http_port = settings.local_port.saturating_add(1);

    let mut socks_settings = Map::new();
    socks_settings.insert("udp".to_string(), json!(!settings.block_udp));
    if settings.socks_auth && settings.mode != "tun" {
        socks_settings.insert("auth".to_string(), json!("password"));
        socks_settings.insert(
            "accounts".to_string(),
            json!([{
                "user": settings.socks_user,
                "pass": settings.socks_pass
            }]),
        );
    } else {
        socks_settings.insert("auth".to_string(), json!("noauth"));
    }

    let mut http_settings = Map::new();
    if settings.http_auth && settings.socks_auth && settings.mode != "proxy" {
        http_settings.insert(
            "accounts".to_string(),
            json!([{
                "user": settings.socks_user,
                "pass": settings.socks_pass
            }]),
        );
    }

    let mut inbounds = vec![
        json!({
            "tag": "socks-in",
            "port": socks_port,
            "listen": listen_addr,
            "protocol": "socks",
            "settings": Value::Object(socks_settings),
            "sniffing": {
                "enabled": true,
                "destOverride": if settings.fake_dns { json!(["http", "tls", "quic", "fakedns"]) } else { json!(["http", "tls", "quic"]) },
                "routeOnly": false
            }
        }),
        json!({
            "tag": "http-in",
            "port": http_port,
            "listen": listen_addr,
            "protocol": "http",
            "settings": Value::Object(http_settings),
            "sniffing": {
                "enabled": true,
                "destOverride": ["http", "tls", "quic"],
                "routeOnly": false
            }
        }),
    ];

    if settings.mode == "tun" && settings.socks_auth {
        inbounds.push(json!({
            "tag": "tun-socks-in",
            "port": settings.local_port.saturating_add(2),
            "listen": "127.0.0.1",
            "protocol": "socks",
            "settings": {
                "auth": "noauth",
                "udp": !settings.block_udp
            },
            "sniffing": {
                "enabled": true,
                "destOverride": ["http", "tls", "quic"],
                "routeOnly": false
            }
        }));
    }

    let proxy_outbound = build_proxy_outbound(node, settings)?;
    let mut outbounds = vec![
        proxy_outbound,
        json!({
            "tag": "direct",
            "protocol": "freedom",
            "settings": {
                "domainStrategy": "UseIP"
            }
        }),
        json!({
            "tag": "block",
            "protocol": "blackhole",
            "settings": {
                "response": {
                    "type": "http"
                }
            }
        }),
    ];

    if settings.fragment_enabled {
        outbounds.push(json!({
            "tag": "fragment",
            "protocol": "freedom",
            "settings": {
                "fragment": {
                    "packets": settings.fragment_packets,
                    "length": settings.fragment_length,
                    "interval": settings.fragment_interval
                }
            }
        }));
    }

    let has_geoip = bin_dir.join("geoip.dat").exists();
    let has_geosite = bin_dir.join("geosite.dat").exists();

    let mut rules: Vec<Value> = Vec::new();

    if settings.block_quic {
        rules.push(json!({
            "type": "field",
            "network": "udp",
            "port": "443",
            "outboundTag": "block"
        }));
    }

    if settings.block_udp {
        rules.push(json!({
            "type": "field",
            "network": "udp",
            "outboundTag": "block"
        }));
    }

    if settings.block_ads && has_geosite && settings.routing_mode == "rules" {
        rules.push(json!({
            "type": "field",
            "domain": ["geosite:category-ads-all"],
            "outboundTag": "block"
        }));
    }

    if settings.allow_lan && !settings.lan_via_proxy {
        let mut private_ips = vec![
            "127.0.0.0/8",
            "10.0.0.0/8",
            "172.16.0.0/12",
            "192.168.0.0/16",
            "169.254.0.0/16",
            "::1/128",
            "fc00::/7",
            "fe80::/10",
        ];
        if has_geoip {
            private_ips.push("geoip:private");
        }
        rules.push(json!({
            "type": "field",
            "ip": private_ips,
            "outboundTag": "direct"
        }));
    }

    if settings.routing_mode == "rules" && settings.bypass_ru {
        let mut ru_domains = vec![
            "regexp:.*\\.ru$".to_string(),
            "regexp:.*\\.rf$".to_string(),
            "regexp:.*\\.su$".to_string(),
        ];
        if has_geosite {
            ru_domains.push("geosite:category-ru".to_string());
        }
        rules.push(json!({
            "type": "field",
            "domain": ru_domains,
            "outboundTag": "direct"
        }));
        if has_geoip {
            rules.push(json!({
                "type": "field",
                "ip": ["geoip:ru"],
                "outboundTag": "direct"
            }));
        }
    }

    rules.push(json!({
        "type": "field",
        "port": "0-65535",
        "outboundTag": "proxy"
    }));

    let mut dns_servers: Vec<Value> = Vec::new();
    if settings.fake_dns {
        dns_servers.push(json!("fakedns"));
    }
    dns_servers.push(json!(settings.remote_dns));
    if settings.routing_mode == "rules" && settings.bypass_ru && has_geosite {
        dns_servers.push(json!({
            "address": settings.local_dns,
            "domains": ["geosite:category-ru", "regexp:.*\\.ru$"]
        }));
    } else {
        dns_servers.push(json!(settings.local_dns));
    }

    let mut root = Map::new();
    root.insert(
        "log".to_string(),
        json!({
            "loglevel": settings.log_level
        }),
    );
    root.insert(
        "dns".to_string(),
        json!({
            "servers": dns_servers,
            "queryStrategy": "UseIPv4"
        }),
    );
    if settings.fake_dns {
        root.insert(
            "fakedns".to_string(),
            json!([{
                "ipPool": "198.18.0.0/15",
                "poolSize": 65535
            }]),
        );
    }
    root.insert("inbounds".to_string(), Value::Array(inbounds));
    root.insert("outbounds".to_string(), Value::Array(outbounds));
    root.insert(
        "routing".to_string(),
        json!({
            "domainStrategy": "IPIfNonMatch",
            "rules": rules
        }),
    );

    Ok(Value::Object(root))
}

fn build_proxy_outbound(node: &ServerNode, settings: &AppSettings) -> Result<Value, String> {
    let stream_settings = build_stream_settings(node, settings);

    let mut outbound = match node.protocol.as_str() {
        "vless" => {
            let uuid = node
                .params
                .get("uuid")
                .cloned()
                .ok_or("VLESS UUID missing")?;
            let encryption = node
                .params
                .get("encryption")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "none".to_string());
            let mut user = json!({
                "id": uuid,
                "encryption": encryption
            });
            if let Some(flow) = &node.flow {
                if !flow.is_empty() {
                    user["flow"] = json!(flow);
                }
            }
            json!({
                "tag": "proxy",
                "protocol": "vless",
                "settings": {
                    "vnext": [{
                        "address": node.host,
                        "port": node.port,
                        "users": [user]
                    }]
                },
                "streamSettings": stream_settings
            })
        }
        "trojan" => {
            let password = node
                .params
                .get("password")
                .cloned()
                .ok_or("Trojan password missing")?;
            json!({
                "tag": "proxy",
                "protocol": "trojan",
                "settings": {
                    "servers": [{
                        "address": node.host,
                        "port": node.port,
                        "password": password
                    }]
                },
                "streamSettings": stream_settings
            })
        }
        "vmess" => {
            let uuid = node
                .params
                .get("uuid")
                .cloned()
                .ok_or("VMess UUID missing")?;
            let security = node
                .params
                .get("scy")
                .cloned()
                .unwrap_or_else(|| "auto".to_string());
            let alter_id: u16 = node
                .params
                .get("aid")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            json!({
                "tag": "proxy",
                "protocol": "vmess",
                "settings": {
                    "vnext": [{
                        "address": node.host,
                        "port": node.port,
                        "users": [{
                            "id": uuid,
                            "alterId": alter_id,
                            "security": security
                        }]
                    }]
                },
                "streamSettings": stream_settings
            })
        }
        "ss" => {
            let method = node
                .params
                .get("method")
                .cloned()
                .unwrap_or_else(|| "aes-256-gcm".to_string());
            let password = node.params.get("password").cloned().unwrap_or_default();
            json!({
                "tag": "proxy",
                "protocol": "shadowsocks",
                "settings": {
                    "servers": [{
                        "address": node.host,
                        "port": node.port,
                        "method": method,
                        "password": password
                    }]
                },
                "streamSettings": stream_settings
            })
        }
        other => return Err(format!("Unsupported protocol: {}", other)),
    };

    let has_vision = node
        .flow
        .as_deref()
        .map(|f| f.contains("vision"))
        .unwrap_or(false);
    if settings.mux_enabled && !has_vision {
        outbound["mux"] = json!({
            "enabled": true,
            "concurrency": settings.mux_concurrency
        });
    }

    Ok(outbound)
}

fn build_stream_settings(node: &ServerNode, settings: &AppSettings) -> Value {
    let network = match node.transport.as_str() {
        "raw" | "tcp" | "" => "raw",
        other => other,
    };

    let mut ss = Map::new();
    ss.insert("network".to_string(), json!(network));
    ss.insert("security".to_string(), json!(node.security));

    if settings.fragment_enabled {
        ss.insert(
            "sockopt".to_string(),
            json!({
                "dialerProxy": "fragment",
                "tcpKeepAliveIdle": 60,
                "tcpNoDelay": true
            }),
        );
    } else {
        ss.insert(
            "sockopt".to_string(),
            json!({
                "tcpKeepAliveIdle": 60,
                "tcpNoDelay": true
            }),
        );
    }

    match node.security.as_str() {
        "reality" => {
            let sni = node
                .sni
                .clone()
                .or_else(|| node.params.get("sni").cloned())
                .unwrap_or_default();
            let pbk = node.params.get("pbk").cloned().unwrap_or_default();
            let sid = node.params.get("sid").cloned().unwrap_or_default();
            let spx = node
                .params
                .get("spx")
                .cloned()
                .unwrap_or_else(|| "/".to_string());
            let fp = node
                .params
                .get("fp")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "chrome".to_string());
            ss.insert(
                "realitySettings".to_string(),
                json!({
                    "show": false,
                    "fingerprint": fp,
                    "serverName": sni,
                    "publicKey": pbk,
                    "shortId": sid,
                    "spiderX": spx
                }),
            );
        }
        "tls" => {
            let sni = node
                .sni
                .clone()
                .or_else(|| node.params.get("sni").cloned())
                .unwrap_or_else(|| node.host.clone());
            let fp = node
                .params
                .get("fp")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "chrome".to_string());
            let allow_insecure = node
                .params
                .get("allowInsecure")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            let mut tls = json!({
                "serverName": sni,
                "fingerprint": fp,
                "allowInsecure": allow_insecure
            });
            if let Some(alpn) = node.params.get("alpn").filter(|s| !s.is_empty()) {
                let items: Vec<&str> = alpn.split(',').map(|s| s.trim()).collect();
                tls["alpn"] = json!(items);
            }
            ss.insert("tlsSettings".to_string(), tls);
        }
        _ => {}
    }

    match network {
        "ws" => {
            let path = node
                .params
                .get("path")
                .cloned()
                .unwrap_or_else(|| "/".to_string());
            let mut ws = json!({ "path": path });
            if let Some(host) = node.params.get("host").filter(|s| !s.is_empty()) {
                ws["host"] = json!(host);
            }
            ss.insert("wsSettings".to_string(), ws);
        }
        "grpc" => {
            let service_name = node
                .params
                .get("serviceName")
                .cloned()
                .unwrap_or_default();
            let multi_mode = node
                .params
                .get("mode")
                .map(|m| m == "multi")
                .unwrap_or(false);
            ss.insert(
                "grpcSettings".to_string(),
                json!({
                    "serviceName": service_name,
                    "multiMode": multi_mode
                }),
            );
        }
        "xhttp" | "splithttp" => {
            let path = node
                .params
                .get("path")
                .cloned()
                .unwrap_or_else(|| "/".to_string());
            let mode = node
                .params
                .get("mode")
                .cloned()
                .unwrap_or_else(|| "auto".to_string());
            let mut xh = json!({
                "path": path,
                "mode": mode
            });
            if let Some(host) = node.params.get("host").filter(|s| !s.is_empty()) {
                xh["host"] = json!(host);
            }
            ss.insert("xhttpSettings".to_string(), xh);
        }
        "httpupgrade" => {
            let path = node
                .params
                .get("path")
                .cloned()
                .unwrap_or_else(|| "/".to_string());
            let mut hu = json!({ "path": path });
            if let Some(host) = node.params.get("host").filter(|s| !s.is_empty()) {
                hu["host"] = json!(host);
            }
            ss.insert("httpupgradeSettings".to_string(), hu);
        }
        _ => {}
    }

    Value::Object(ss)
}
