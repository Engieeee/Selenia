use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerNode {
    pub id: String,
    pub sub_id: Option<String>,
    pub name: String,
    pub protocol: String,
    pub host: String,
    pub port: u16,
    pub raw_uri: String,
    pub security: String,
    pub transport: String,
    pub flow: Option<String>,
    pub sni: Option<String>,
    pub country: String,
    pub ping: Option<u64>,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub updated_at: String,
    pub upload_bytes: u64,
    pub download_bytes: u64,
    pub total_bytes: u64,
    pub expire_ts: Option<i64>,
    pub server_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub ts: String,
    pub level: String,
    pub tag: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_glass_strength")]
    pub glass_strength: u8,

    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_routing_mode")]
    pub routing_mode: String,

    #[serde(default)]
    pub auto_connect: bool,
    #[serde(default)]
    pub kill_switch: bool,
    #[serde(default = "default_true")]
    pub intercept_dns: bool,
    #[serde(default = "default_true")]
    pub allow_lan: bool,
    #[serde(default)]
    pub hotspot_access: bool,
    #[serde(default)]
    pub lan_via_proxy: bool,
    #[serde(default)]
    pub show_proxy_only_btn: bool,
    #[serde(default = "default_bypass_addresses")]
    pub bypass_addresses: String,
    #[serde(default = "default_local_port")]
    pub local_port: u16,

    #[serde(default)]
    pub socks_auth: bool,
    #[serde(default = "default_socks_user")]
    pub socks_user: String,
    #[serde(default = "default_socks_pass")]
    pub socks_pass: String,
    #[serde(default)]
    pub block_udp: bool,
    #[serde(default)]
    pub http_auth: bool,

    #[serde(default = "default_true")]
    pub bypass_ru: bool,
    #[serde(default = "default_true")]
    pub block_quic: bool,
    #[serde(default = "default_true")]
    pub block_ads: bool,
    #[serde(default)]
    pub fragment_enabled: bool,
    #[serde(default = "default_fragment_packets")]
    pub fragment_packets: String,
    #[serde(default = "default_fragment_length")]
    pub fragment_length: String,
    #[serde(default = "default_fragment_interval")]
    pub fragment_interval: String,
    #[serde(default)]
    pub mux_enabled: bool,
    #[serde(default = "default_mux_concurrency")]
    pub mux_concurrency: i32,
    #[serde(default = "default_tun_mtu")]
    pub tun_mtu: u16,

    #[serde(default = "default_remote_dns")]
    pub remote_dns: String,
    #[serde(default = "default_local_dns")]
    pub local_dns: String,
    #[serde(default)]
    pub fake_dns: bool,
    #[serde(default = "default_fake_dns_exclusions")]
    pub fake_dns_exclusions: String,

    #[serde(default = "default_true")]
    pub sub_auto_update: bool,
    #[serde(default = "default_sub_interval")]
    pub sub_interval_hours: u32,
    #[serde(default)]
    pub sub_notify_update: bool,
    #[serde(default = "default_true")]
    pub sub_update_on_start: bool,
    #[serde(default = "default_true")]
    pub ping_on_start: bool,
    #[serde(default = "default_true")]
    pub send_hwid: bool,
    #[serde(default = "default_sort_mode")]
    pub sort_mode: String,
    #[serde(default = "default_true")]
    pub expire_notify: bool,
    #[serde(default = "default_expire_days")]
    pub expire_notify_days: u32,
    #[serde(default = "default_ping_timeout")]
    pub ping_timeout_ms: u64,

    #[serde(default)]
    pub disconnect_on_sleep: bool,
    #[serde(default)]
    pub memory_monitor: bool,
    #[serde(default = "default_log_level")]
    pub log_level: String,

    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default)]
    pub autostart: bool,
}

fn default_true() -> bool { true }
fn default_accent() -> String { "silver".to_string() }
fn default_glass_strength() -> u8 { 75 }
fn default_mode() -> String { "proxy".to_string() }
fn default_routing_mode() -> String { "rules".to_string() }
fn default_bypass_addresses() -> String {
    "localhost;127.*;10.*;172.16.*;192.168.*;*.local;<local>".to_string()
}
fn default_local_port() -> u16 { 10808 }
fn default_socks_user() -> String { "selenia_867e8b28".to_string() }
fn default_socks_pass() -> String { "SlN9k2mVx8qP4wZ".to_string() }
fn default_fragment_packets() -> String { "tlshello".to_string() }
fn default_fragment_length() -> String { "10-20".to_string() }
fn default_fragment_interval() -> String { "10-20".to_string() }
fn default_mux_concurrency() -> i32 { 8 }
fn default_tun_mtu() -> u16 { 1500 }
fn default_remote_dns() -> String { "https://1.1.1.1/dns-query".to_string() }
fn default_local_dns() -> String { "8.8.8.8".to_string() }
fn default_fake_dns_exclusions() -> String { "stun.*;*.local;time.windows.com".to_string() }
fn default_sub_interval() -> u32 { 1 }
fn default_sort_mode() -> String { "default".to_string() }
fn default_expire_days() -> u32 { 3 }
fn default_ping_timeout() -> u64 { 3000 }
fn default_log_level() -> String { "warning".to_string() }

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            accent: default_accent(),
            glass_strength: default_glass_strength(),
            mode: default_mode(),
            routing_mode: default_routing_mode(),
            auto_connect: false,
            kill_switch: false,
            intercept_dns: true,
            allow_lan: true,
            hotspot_access: false,
            lan_via_proxy: false,
            show_proxy_only_btn: false,
            bypass_addresses: default_bypass_addresses(),
            local_port: default_local_port(),
            socks_auth: false,
            socks_user: default_socks_user(),
            socks_pass: default_socks_pass(),
            block_udp: false,
            http_auth: false,
            bypass_ru: true,
            block_quic: true,
            block_ads: true,
            fragment_enabled: false,
            fragment_packets: default_fragment_packets(),
            fragment_length: default_fragment_length(),
            fragment_interval: default_fragment_interval(),
            mux_enabled: false,
            mux_concurrency: default_mux_concurrency(),
            tun_mtu: default_tun_mtu(),
            remote_dns: default_remote_dns(),
            local_dns: default_local_dns(),
            fake_dns: false,
            fake_dns_exclusions: default_fake_dns_exclusions(),
            sub_auto_update: true,
            sub_interval_hours: default_sub_interval(),
            sub_notify_update: false,
            sub_update_on_start: true,
            ping_on_start: true,
            send_hwid: true,
            sort_mode: default_sort_mode(),
            expire_notify: true,
            expire_notify_days: default_expire_days(),
            ping_timeout_ms: default_ping_timeout(),
            disconnect_on_sleep: false,
            memory_monitor: false,
            log_level: default_log_level(),
            minimize_to_tray: true,
            start_minimized: false,
            autostart: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersistedData {
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub subscriptions: Vec<Subscription>,
    #[serde(default)]
    pub servers: Vec<ServerNode>,
    #[serde(default)]
    pub active_server_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionInfo {
    pub status: String,
    pub server_id: Option<String>,
    pub mode: String,
    pub connected_since: Option<i64>,
    pub local_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpInfo {
    pub ip: String,
    pub country: String,
    pub city: String,
    pub isp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubSyncResult {
    pub subscription: Option<Subscription>,
    pub added_count: usize,
    pub servers: Vec<ServerNode>,
    pub subscriptions: Vec<Subscription>,
    pub active_server_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateSnapshot {
    pub settings: AppSettings,
    pub subscriptions: Vec<Subscription>,
    pub servers: Vec<ServerNode>,
    pub active_server_id: Option<String>,
    pub connection: ConnectionInfo,
    pub is_admin: bool,
    pub xray_version: String,
    pub core_ready: bool,
    pub tun_ready: bool,
    pub logs: Vec<LogEntry>,
}
