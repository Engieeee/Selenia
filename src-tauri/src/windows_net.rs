#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::process::Command;

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

#[cfg(target_os = "windows")]
#[link(name = "wininet")]
extern "system" {
    fn InternetSetOptionW(
        h_internet: *mut std::ffi::c_void,
        dw_option: u32,
        lp_buffer: *mut std::ffi::c_void,
        dw_buffer_length: u32,
    ) -> i32;
}

#[derive(Debug, Clone)]
pub struct DefaultRouteInfo {
    pub gateway: String,
    pub if_index: u32,
    pub if_alias: String,
}

#[cfg(target_os = "windows")]
fn run_hidden(program: &str, args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run {}: {}", program, e))
}

#[cfg(not(target_os = "windows"))]
fn run_hidden(program: &str, args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run {}: {}", program, e))
}

pub fn is_admin() -> bool {
    #[cfg(target_os = "windows")]
    {
        run_hidden("net", &["session"])
            .map(|out| out.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn restart_as_admin() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy().replace('\'', "''");
        let ps = format!("Start-Process -FilePath '{}' -Verb RunAs", exe_str);
        let out = run_hidden("powershell", &["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])?;
        if !out.status.success() {
            return Err("Запуск от имени администратора отменён пользователем".to_string());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Доступно только в Windows".to_string())
    }
}

pub fn set_system_proxy(enable: bool, http_port: u16, bypass: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        if enable {
            let server = format!("127.0.0.1:{}", http_port);
            run_hidden("reg", &["add", key, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "1", "/f"])?;
            run_hidden("reg", &["add", key, "/v", "ProxyServer", "/t", "REG_SZ", "/d", &server, "/f"])?;
            if !bypass.trim().is_empty() {
                run_hidden("reg", &["add", key, "/v", "ProxyOverride", "/t", "REG_SZ", "/d", bypass, "/f"])?;
            }
        } else {
            run_hidden("reg", &["add", key, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "0", "/f"])?;
        }

        unsafe {
            const INTERNET_OPTION_SETTINGS_CHANGED: u32 = 39;
            const INTERNET_OPTION_REFRESH: u32 = 37;
            InternetSetOptionW(std::ptr::null_mut(), INTERNET_OPTION_SETTINGS_CHANGED, std::ptr::null_mut(), 0);
            InternetSetOptionW(std::ptr::null_mut(), INTERNET_OPTION_REFRESH, std::ptr::null_mut(), 0);
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enable, http_port, bypass);
        Ok(())
    }
}

pub fn set_autostart(enable: bool, start_minimized: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let val = if start_minimized {
                format!("\"{}\" --minimized", exe.to_string_lossy())
            } else {
                format!("\"{}\"", exe.to_string_lossy())
            };
            run_hidden("reg", &["add", key, "/v", "Selenia", "/t", "REG_SZ", "/d", &val, "/f"])?;
        } else {
            let _ = run_hidden("reg", &["delete", key, "/v", "Selenia", "/f"]);
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enable, start_minimized);
        Ok(())
    }
}

pub fn get_default_route_info() -> Result<DefaultRouteInfo, String> {
    #[cfg(target_os = "windows")]
    {
        let script = r#"
$r = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue |
  Where-Object { $_.NextHop -ne '0.0.0.0' -and $_.InterfaceAlias -notlike '*Selenia*' -and $_.InterfaceAlias -notlike '*Wintun*' } |
  Sort-Object RouteMetric, InterfaceMetric |
  Select-Object -First 1
if ($r) {
  Write-Output "$($r.NextHop)|$($r.InterfaceIndex)|$($r.InterfaceAlias)"
}
"#;
        let out = run_hidden("powershell", &["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let parts: Vec<&str> = text.splitn(3, '|').collect();
        if parts.len() == 3 && !parts[0].is_empty() {
            let if_index: u32 = parts[1].trim().parse().unwrap_or(0);
            return Ok(DefaultRouteInfo {
                gateway: parts[0].trim().to_string(),
                if_index,
                if_alias: parts[2].trim().to_string(),
            });
        }
        Err("Не удалось определить основной сетевой шлюз Windows".to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("TUN доступен только в Windows".to_string())
    }
}

pub fn add_host_route(ip: &str, gateway: &str, if_index: u32) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let idx_str = if_index.to_string();
        let _ = run_hidden("route", &["delete", ip]);
        let out = run_hidden(
            "route",
            &["add", ip, "mask", "255.255.255.255", gateway, "metric", "1", "if", &idx_str],
        )?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Ошибка добавления маршрута {}: {}", ip, err.trim()));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (ip, gateway, if_index);
        Ok(())
    }
}

pub fn delete_host_route(ip: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = run_hidden("route", &["delete", ip]);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = ip;
    }
}

pub fn configure_tun_interface(if_name: &str, mtu: u16, intercept_dns: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let name_arg = format!("name={}", if_name);
        let out = run_hidden(
            "netsh",
            &[
                "interface", "ip", "set", "address",
                &name_arg,
                "source=static",
                "addr=198.18.0.1",
                "mask=255.254.0.0",
                "gateway=198.18.0.2",
                "gwmetric=5",
            ],
        )?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            return Err(format!("netsh set address failed: {} {}", stdout.trim(), stderr.trim()));
        }

        let mtu_arg = format!("mtu={}", mtu);
        let _ = run_hidden(
            "netsh",
            &["interface", "ipv4", "set", "subinterface", if_name, &mtu_arg, "store=active"],
        );

        if intercept_dns {
            let _ = run_hidden(
                "netsh",
                &[
                    "interface", "ip", "set", "dnsservers",
                    &name_arg,
                    "source=static",
                    "address=1.1.1.1",
                    "validate=no",
                ],
            );
            let _ = run_hidden(
                "netsh",
                &[
                    "interface", "ip", "add", "dnsservers",
                    &name_arg,
                    "address=8.8.8.8",
                    "index=2",
                    "validate=no",
                ],
            );
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (if_name, mtu, intercept_dns);
        Ok(())
    }
}

pub fn reset_kill_switch() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let _ = run_hidden(
            "netsh",
            &["advfirewall", "firewall", "delete", "rule", "name=SeleniaKillSwitchBlock"],
        );
        let _ = run_hidden(
            "netsh",
            &["advfirewall", "firewall", "delete", "rule", "name=SeleniaKillSwitchAllowServer"],
        );
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}
