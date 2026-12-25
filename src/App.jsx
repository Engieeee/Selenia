import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  AlertTriangle,
  Check,
  ChevronLeft,
  ChevronRight,
  Copy,
  Cpu,
  Download,
  Globe,
  HardDrive,
  Info,
  KeyRound,
  Link2,
  Lock,
  Minus,
  Palette,
  Plus,
  Power,
  RefreshCw,
  RotateCcw,
  Search,
  Server,
  Settings,
  Shield,
  ShieldAlert,
  Sliders,
  Square,
  Terminal,
  Trash2,
  Upload,
  Wifi,
  X,
  Zap,
} from "lucide-react";
import { callBackend, isTauriEnv, subscribeEvent, windowControls } from "./tauriBridge";

const ACCENTS = [
  { id: "silver", label: "Серебро", hex: "#e5e7eb", rgb: "229, 231, 235" },
  { id: "lime", label: "Лайм", hex: "#b5f542", rgb: "181, 245, 66" },
  { id: "ice", label: "Лёд", hex: "#7dd3fc", rgb: "125, 211, 252" },
  { id: "lavender", label: "Лаванда", hex: "#c4b5fd", rgb: "196, 181, 253" },
  { id: "amber", label: "Янтарь", hex: "#fcd34d", rgb: "252, 211, 77" },
];

const DEFAULT_SETTINGS = {
  accent: "silver",
  glassStrength: 75,
  mode: "proxy",
  routingMode: "rules",
  autoConnect: false,
  killSwitch: false,
  interceptDns: true,
  allowLan: true,
  hotspotAccess: false,
  lanViaProxy: false,
  showProxyOnlyBtn: false,
  bypassAddresses: "localhost;127.*;10.*;172.16.*;192.168.*;*.local;<local>",
  localPort: 10808,
  socksAuth: false,
  socksUser: "selenia_867e8b28",
  socksPass: "SlN9k2mVx8qP4wZ",
  blockUdp: false,
  httpAuth: false,
  bypassRu: true,
  blockQuic: true,
  blockAds: true,
  fragmentEnabled: false,
  fragmentPackets: "tlshello",
  fragmentLength: "10-20",
  fragmentInterval: "10-20",
  muxEnabled: false,
  muxConcurrency: 8,
  tunMtu: 1500,
  remoteDns: "https://1.1.1.1/dns-query",
  localDns: "8.8.8.8",
  fakeDns: false,
  fakeDnsExclusions: "stun.*;*.local;time.windows.com",
  subAutoUpdate: true,
  subIntervalHours: 1,
  subNotifyUpdate: false,
  subUpdateOnStart: true,
  pingOnStart: true,
  sendHwid: true,
  sortMode: "default",
  expireNotify: true,
  expireNotifyDays: 3,
  pingTimeoutMs: 3000,
  disconnectOnSleep: false,
  memoryMonitor: false,
  logLevel: "warning",
  minimizeToTray: true,
  startMinimized: false,
  autostart: false,
};

function SeleniaLogo({ size = 34 }) {
  return (
    <div
      style={{ width: size, height: size }}
      className="relative flex items-center justify-center rounded-[11px] bg-gradient-to-b from-zinc-800 via-zinc-950 to-black border border-white/20 shadow-[inset_0_1px_0_rgba(255,255,255,0.45),0_6px_18px_rgba(0,0,0,0.85)] shrink-0"
    >
      <svg viewBox="0 0 64 64" width={size * 0.72} height={size * 0.72} fill="none">
        <defs>
          <linearGradient id="selMoon" x1="16" y1="10" x2="50" y2="54" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#ffffff" />
            <stop offset="100%" stopColor="#8d929c" />
          </linearGradient>
          <linearGradient id="selCloud" x1="12" y1="30" x2="40" y2="52" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#ffffff" />
            <stop offset="100%" stopColor="#cfd3db" />
          </linearGradient>
        </defs>
        <path
          d="M35.5 11.5C24.2 13.1 15.5 22.8 15.5 34.5C15.5 47.4 25.9 57.5 38.8 57.5C45.9 57.5 52.3 54.3 56.5 49.2C53.7 50.1 50.7 50.5 47.5 50.5C34.8 50.5 24.5 40.2 24.5 27.5C24.5 21.1 27.1 15.3 31.4 11.1C32.7 11.1 34.1 11.3 35.5 11.5Z"
          fill="url(#selMoon)"
        />
        <path
          d="M17 49H35.5C39.6 49 43 45.7 43 41.6C43 37.9 40.3 34.8 36.7 34.3C35.5 29.8 31.4 26.5 26.5 26.5C20.9 26.5 16.3 30.8 16 36.3C12.6 37 10 40 10 43.6C10 46.6 13.1 49 17 49Z"
          fill="url(#selCloud)"
          stroke="#050507"
          strokeWidth="2.8"
          strokeLinejoin="round"
        />
      </svg>
    </div>
  );
}

function GlassToggle({ checked, onChange, disabled }) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative w-11 h-6 rounded-full transition-all duration-300 shrink-0 border ${
        checked
          ? "border-white/40 shadow-[inset_0_1px_1px_rgba(255,255,255,0.5),0_0_14px_rgba(var(--accent-rgb),0.35)]"
          : "bg-white/[0.06] border-white/15 shadow-inner"
      } ${disabled ? "opacity-40 cursor-not-allowed" : "cursor-pointer"}`}
      style={checked ? { backgroundColor: "var(--accent)" } : undefined}
    >
      <span
        className={`absolute top-0.5 left-0.5 w-[18px] h-[18px] rounded-full transition-transform duration-300 shadow-[0_2px_6px_rgba(0,0,0,0.65)] ${
          checked ? "translate-x-5 bg-black" : "translate-x-0 bg-zinc-200"
        }`}
      />
    </button>
  );
}

function SettingRow({ title, subtitle, right, onClick, icon: Icon, danger }) {
  const Tag = onClick ? "button" : "div";
  return (
    <Tag
      type={onClick ? "button" : undefined}
      onClick={onClick}
      className={`w-full flex items-center justify-between gap-4 px-4 py-3.5 text-left transition-colors ${
        onClick ? "hover:bg-white/[0.045] cursor-pointer" : ""
      }`}
    >
      <div className="flex items-center gap-3.5 min-w-0">
        {Icon && (
          <div className="w-8 h-8 rounded-[10px] bg-white/[0.06] border border-white/10 flex items-center justify-center shrink-0">
            <Icon className="w-4 h-4 text-zinc-200" style={danger ? { color: "#f87171" } : undefined} />
          </div>
        )}
        <div className="min-w-0">
          <div className={`text-[13.5px] font-medium truncate ${danger ? "text-red-400" : "text-zinc-100"}`}>
            {title}
          </div>
          {subtitle && <div className="text-[11.5px] text-zinc-500 mt-0.5 leading-snug">{subtitle}</div>}
        </div>
      </div>
      <div className="flex items-center gap-2 shrink-0">{right}</div>
    </Tag>
  );
}

function formatBytes(bytes) {
  if (!bytes || bytes <= 0) return "0 ГБ";
  const gb = bytes / (1024 * 1024 * 1024);
  if (gb >= 1) return `${gb.toFixed(1)} ГБ`;
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(0)} МБ`;
}

function formatDuration(sec) {
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;
  return [h, m, s].map((v) => String(v).padStart(2, "0")).join(":");
}

function pingColor(ms) {
  if (ms == null) return "text-zinc-500";
  if (ms < 85) return "text-emerald-400";
  if (ms < 190) return "text-amber-300";
  return "text-rose-400";
}

export default function App() {
  const [tab, setTab] = useState("home");
  const [subPage, setSubPage] = useState(null);
  const [settings, setSettings] = useState(DEFAULT_SETTINGS);
  const [subscriptions, setSubscriptions] = useState([]);
  const [servers, setServers] = useState([]);
  const [activeServerId, setActiveServerId] = useState(null);
  const [connection, setConnection] = useState({
    status: "disconnected",
    serverId: null,
    mode: "proxy",
    connectedSince: null,
    localPort: 10808,
  });
  const [isAdmin, setIsAdmin] = useState(false);
  const [xrayVersion, setXrayVersion] = useState("...");
  const [coreReady, setCoreReady] = useState(false);
  const [tunReady, setTunReady] = useState(false);
  const [logs, setLogs] = useState([]);
  const [ipInfo, setIpInfo] = useState(null);
  const [checkingIp, setCheckingIp] = useState(false);

  const [quickOpen, setQuickOpen] = useState(false);
  const [spotlightOpen, setSpotlightOpen] = useState(false);
  const [spotlightQuery, setSpotlightQuery] = useState("");
  const [addModalOpen, setAddModalOpen] = useState(false);
  const [addInput, setAddInput] = useState("");
  const [addName, setAddName] = useState("");
  const [busyAction, setBusyAction] = useState(null);
  const [toast, setToast] = useState(null);
  const [serverSearch, setServerSearch] = useState("");
  const [logSearch, setLogSearch] = useState("");
  const [backupText, setBackupText] = useState("");
  const [copiedKey, setCopiedKey] = useState(null);
  const [elapsedSec, setElapsedSec] = useState(0);

  // Sliding dock indicator refs
  const navContainerRef = useRef(null);
  const navBtnRefs = useRef({});
  const [pillPos, setPillPos] = useState({ top: 0, height: 42, ready: false });

  const showToast = (message, kind = "info") => {
    setToast({ message, kind, id: Date.now() });
  };

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), 4200);
    return () => clearTimeout(t);
  }, [toast]);

  // Sync CSS custom properties for accent & optical glass intensity
  useEffect(() => {
    const acc = ACCENTS.find((a) => a.id === settings.accent) || ACCENTS[0];
    document.documentElement.style.setProperty("--accent", acc.hex);
    document.documentElement.style.setProperty("--accent-rgb", acc.rgb);
    document.documentElement.style.setProperty("--glass-alpha", String((settings.glassStrength || 75) / 100));
  }, [settings.accent, settings.glassStrength]);

  // Measure active dock button position cleanly
  useLayoutEffect(() => {
    const btn = navBtnRefs.current[tab];
    const container = navContainerRef.current;
    if (!btn || !container) return;
    const top = btn.offsetTop;
    const height = btn.offsetHeight;
    setPillPos({ top, height, ready: true });
  }, [tab]);

  // Keyboard shortcut Ctrl+K / Cmd+K for Spotlight
  useEffect(() => {
    const onKey = (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setSpotlightOpen((v) => !v);
      } else if (e.key === "Escape") {
        setSpotlightOpen(false);
        setQuickOpen(false);
        setAddModalOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Load initial state from Rust backend
  const loadState = async () => {
    if (!isTauriEnv()) return;
    try {
      const snap = await callBackend("get_state");
      setSettings({ ...DEFAULT_SETTINGS, ...snap.settings });
      setSubscriptions(snap.subscriptions || []);
      setServers(snap.servers || []);
      setActiveServerId(snap.activeServerId || null);
      setConnection(snap.connection);
      setIsAdmin(Boolean(snap.isAdmin));
      setXrayVersion(snap.xrayVersion || "—");
      setCoreReady(Boolean(snap.coreReady));
      setTunReady(Boolean(snap.tunReady));
      setLogs(snap.logs || []);
    } catch (e) {
      showToast(String(e), "error");
    }
  };

  useEffect(() => {
    loadState();
    let unsubLog = () => {};
    let unsubStatus = () => {};
    (async () => {
      unsubLog = await subscribeEvent("selenia-log", (entry) => {
        setLogs((prev) => [...prev.slice(-399), entry]);
      });
      unsubStatus = await subscribeEvent("selenia-status", (info) => {
        setConnection(info);
      });
    })();
    return () => {
      unsubLog();
      unsubStatus();
    };
  }, []);

  // Live session timer
  useEffect(() => {
    if (connection.status !== "connected" || !connection.connectedSince) {
      setElapsedSec(0);
      return;
    }
    const tick = () => {
      const now = Math.floor(Date.now() / 1000);
      setElapsedSec(Math.max(0, now - connection.connectedSince));
    };
    tick();
    const id = setInterval(tick, 1000);
    return () => clearInterval(id);
  }, [connection.status, connection.connectedSince]);

  const updateSettings = async (patch) => {
    const next = { ...settings, ...patch };
    setSettings(next);
    if (!isTauriEnv()) return;
    try {
      await callBackend("save_settings", { settings: next });
    } catch (e) {
      showToast(String(e), "error");
    }
  };

  const activeServer = useMemo(
    () => servers.find((s) => s.id === activeServerId) || servers[0] || null,
    [servers, activeServerId]
  );

  const sortedServers = useMemo(() => {
    let list = [...servers];
    if (serverSearch.trim()) {
      const q = serverSearch.toLowerCase();
      list = list.filter(
        (s) =>
          s.name.toLowerCase().includes(q) ||
          s.host.toLowerCase().includes(q) ||
          s.protocol.toLowerCase().includes(q)
      );
    }
    if (settings.sortMode === "ping") {
      list.sort((a, b) => (a.ping ?? 99999) - (b.ping ?? 99999));
    } else if (settings.sortMode === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }
    return list;
  }, [servers, serverSearch, settings.sortMode]);

  const handleCheckIp = async () => {
    if (!isTauriEnv()) return;
    setCheckingIp(true);
    try {
      const info = await callBackend("check_external_ip");
      setIpInfo(info);
    } catch (e) {
      showToast(String(e), "error");
    } finally {
      setCheckingIp(false);
    }
  };

  const handleToggleConnect = async (overrideServerId) => {
    if (!isTauriEnv()) {
      showToast("Запустите собранный Selenia.exe для подключения", "info");
      return;
    }
    if (connection.status === "connected" && !overrideServerId) {
      setBusyAction("disconnect");
      try {
        await callBackend("disconnect");
        setIpInfo(null);
      } catch (e) {
        showToast(String(e), "error");
      } finally {
        setBusyAction(null);
      }
      return;
    }

    const targetId = overrideServerId || activeServer?.id;
    if (!targetId) {
      setTab("servers");
      setAddModalOpen(true);
      showToast("Сначала добавьте подписку или сервер", "info");
      return;
    }

    setBusyAction("connect");
    setConnection((prev) => ({ ...prev, status: "connecting" }));
    try {
      const info = await callBackend("connect", { serverId: targetId });
      setConnection(info);
      setActiveServerId(targetId);
      setTimeout(() => {
        handleCheckIp();
      }, 650);
    } catch (e) {
      setConnection((prev) => ({ ...prev, status: "disconnected" }));
      showToast(String(e), "error");
    } finally {
      setBusyAction(null);
    }
  };

  const handleSelectServer = async (id) => {
    setActiveServerId(id);
    if (isTauriEnv()) {
      await callBackend("set_active_server", { serverId: id }).catch(() => {});
      if (connection.status === "connected" && connection.serverId !== id) {
        await handleToggleConnect(id);
      }
    }
  };

  const handleAddSubscription = async (e) => {
    e.preventDefault();
    if (!addInput.trim()) return;
    setBusyAction("addSub");
    try {
      const res = await callBackend("add_subscription", {
        input: addInput.trim(),
        name: addName.trim() || null,
      });
      setServers(res.servers);
      setSubscriptions(res.subscriptions);
      setActiveServerId(res.activeServerId);
      setAddInput("");
      setAddName("");
      setAddModalOpen(false);
      showToast(`Добавлено серверов: ${res.addedCount}`, "success");
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      setBusyAction(null);
    }
  };

  const handleRefreshSub = async (subId) => {
    setBusyAction(`sub-${subId}`);
    try {
      const res = await callBackend("refresh_subscription", { subId });
      setServers(res.servers);
      setSubscriptions(res.subscriptions);
      setActiveServerId(res.activeServerId);
      showToast(`Подписка обновлена (${res.addedCount} серв.)`, "success");
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      setBusyAction(null);
    }
  };

  const handleDeleteSub = async (subId) => {
    try {
      const snap = await callBackend("delete_subscription", { subId });
      setServers(snap.servers);
      setSubscriptions(snap.subscriptions);
      setActiveServerId(snap.activeServerId);
      showToast("Подписка удалена", "info");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handleDeleteServer = async (serverId) => {
    try {
      const snap = await callBackend("delete_server", { serverId });
      setServers(snap.servers);
      setActiveServerId(snap.activeServerId);
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handlePingAll = async () => {
    if (!isTauriEnv() || servers.length === 0) return;
    setBusyAction("pingAll");
    try {
      const updated = await callBackend("ping_all_servers");
      setServers(updated);
      showToast("Пинг всех серверов обновлён", "success");
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      setBusyAction(null);
    }
  };

  const handleUpdateCore = async () => {
    setBusyAction("updateCore");
    try {
      const ver = await callBackend("update_xray_core");
      setXrayVersion(ver);
      setCoreReady(true);
      showToast(`Ядро обновлено до ${ver}`, "success");
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      setBusyAction(null);
    }
  };

  const handleRestartAdmin = async () => {
    try {
      await callBackend("restart_as_admin");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handleResetKillSwitch = async () => {
    try {
      const msg = await callBackend("reset_kill_switch");
      showToast(msg, "success");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handleCopy = (key, value) => {
    navigator.clipboard?.writeText(value);
    setCopiedKey(key);
    setTimeout(() => setCopiedKey(null), 1600);
  };

  const handleRegenSocks = () => {
    const rand = (len) =>
      Array.from({ length: len }, () => "abcdefghijklmnopqrstuvwxyz0123456789"[Math.floor(Math.random() * 36)]).join("");
    updateSettings({
      socksUser: `selenia_${rand(8)}`,
      socksPass: rand(14),
    });
    showToast("Новые логин и пароль SOCKS5 созданы", "info");
  };

  const handleExportBackup = async () => {
    try {
      const json = await callBackend("export_backup");
      setBackupText(json);
      navigator.clipboard?.writeText(json);
      showToast("Резервная копия скопирована в буфер обмена", "success");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handleImportBackup = async () => {
    if (!backupText.trim()) return;
    try {
      const snap = await callBackend("import_backup", { jsonStr: backupText.trim() });
      setSettings({ ...DEFAULT_SETTINGS, ...snap.settings });
      setSubscriptions(snap.subscriptions);
      setServers(snap.servers);
      setActiveServerId(snap.activeServerId);
      showToast("Настройки и подписки восстановлены", "success");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  const handleResetAll = async () => {
    try {
      const snap = await callBackend("reset_all_settings");
      setSettings({ ...DEFAULT_SETTINGS, ...snap.settings });
      showToast("Настройки сброшены", "info");
    } catch (err) {
      showToast(String(err), "error");
    }
  };

  // Spotlight search items
  const spotlightItems = useMemo(() => {
    const q = spotlightQuery.trim().toLowerCase();
    const base = [
      { id: "act-add", label: "Добавить подписку или vless://", group: "Действия", run: () => { setTab("servers"); setAddModalOpen(true); } },
      { id: "act-ping", label: "Проверить пинг всех серверов", group: "Действия", run: () => { setTab("servers"); handlePingAll(); } },
      { id: "act-ip", label: "Проверить внешний IP", group: "Действия", run: () => { setTab("home"); handleCheckIp(); } },
      { id: "act-logs", label: "Открыть логи туннеля", group: "Отладка", run: () => { setTab("settings"); setSubPage("logs"); } },
      { id: "act-conn", label: "Настройки соединения и SOCKS5", group: "Настройки", run: () => { setTab("settings"); setSubPage("connection"); } },
      { id: "act-tun", label: "Настройки туннеля и маршрутизации", group: "Настройки", run: () => { setTab("settings"); setSubPage("tunnel"); } },
      { id: "act-about", label: "Обновить ядро Xray-core", group: "Приложение", run: () => { setTab("settings"); setSubPage("about"); } },
      ...servers.map((s) => ({
        id: `srv-${s.id}`,
        label: s.name,
        sub: `${s.protocol.toUpperCase()} • ${s.host}:${s.port}`,
        group: "Серверы",
        run: () => {
          setTab("home");
          handleSelectServer(s.id);
        },
      })),
    ];
    if (!q) return base.slice(0, 8);
    return base.filter((i) => i.label.toLowerCase().includes(q) || (i.sub && i.sub.toLowerCase().includes(q))).slice(0, 10);
  }, [spotlightQuery, servers]);

  const isConnected = connection.status === "connected";
  const isConnecting = connection.status === "connecting";

  const filteredLogs = useMemo(() => {
    if (!logSearch.trim()) return logs;
    const q = logSearch.toLowerCase();
    return logs.filter(
      (l) => l.message.toLowerCase().includes(q) || l.tag.toLowerCase().includes(q) || l.level.toLowerCase().includes(q)
    );
  }, [logs, logSearch]);

  // ---------------------------------------------------------
  // SETTINGS SUBPAGES
  // ---------------------------------------------------------
  const renderSettingsSubPage = () => {
    const header = (title) => (
      <div className="flex items-center gap-3 mb-5">
        <button
          type="button"
          onClick={() => setSubPage(null)}
          className="w-9 h-9 rounded-full optical-pill flex items-center justify-center hover:brightness-125 transition cursor-pointer"
        >
          <ChevronLeft className="w-4 h-4 text-zinc-200" />
        </button>
        <h2 className="text-[19px] font-semibold tracking-tight text-white">{title}</h2>
      </div>
    );

    if (subPage === "appearance") {
      return (
        <div>
          {header("Оформление")}
          <div className="optical-glass rounded-[22px] p-5 space-y-5">
            <div>
              <div className="text-[12px] uppercase tracking-wider text-zinc-500 mb-3">Акцентный оттенок</div>
              <div className="grid grid-cols-5 gap-2.5">
                {ACCENTS.map((a) => {
                  const active = settings.accent === a.id;
                  return (
                    <button
                      key={a.id}
                      type="button"
                      onClick={() => updateSettings({ accent: a.id })}
                      className={`p-3 rounded-[16px] border transition flex flex-col items-center gap-2 cursor-pointer ${
                        active ? "bg-white/10 border-white/40" : "bg-white/[0.03] border-white/10 hover:bg-white/[0.06]"
                      }`}
                    >
                      <span
                        className="w-6 h-6 rounded-full shadow-md border border-white/25"
                        style={{ backgroundColor: a.hex }}
                      />
                      <span className="text-[11.5px] text-zinc-200">{a.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>
            <div className="border-t border-white/[0.07] pt-4">
              <div className="flex items-center justify-between text-[13px] mb-2">
                <span className="text-zinc-200">Интенсивность оптического стекла</span>
                <span className="font-mono text-zinc-400">{settings.glassStrength}%</span>
              </div>
              <input
                type="range"
                min={35}
                max={100}
                value={settings.glassStrength}
                onChange={(e) => updateSettings({ glassStrength: Number(e.target.value) })}
                className="w-full accent-white cursor-pointer"
              />
            </div>
          </div>
        </div>
      );
    }

    if (subPage === "connection") {
      return (
        <div>
          {header("Соединение")}
          <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Соединение</div>
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden mb-5">
            <SettingRow
              title="Автоподключение"
              subtitle="Подключаться автоматически при запуске"
              right={<GlassToggle checked={settings.autoConnect} onChange={(v) => updateSettings({ autoConnect: v })} />}
            />
            <SettingRow
              title="Аварийное отключение (Kill Switch)"
              subtitle="Блокировать трафик при обрыве VPN"
              right={<GlassToggle checked={settings.killSwitch} onChange={(v) => updateSettings({ killSwitch: v })} />}
            />
            <SettingRow
              title="Перехватывать системный DNS"
              subtitle="Направлять DNS-запросы ОС через туннель (режим TUN)"
              right={<GlassToggle checked={settings.interceptDns} onChange={(v) => updateSettings({ interceptDns: v })} />}
            />
            <SettingRow
              title="Сбросить Kill Switch"
              subtitle="Удалить правила фаервола, если интернет заблокирован после сбоя"
              onClick={handleResetKillSwitch}
              right={<RotateCcw className="w-4 h-4 text-zinc-300" />}
            />
            <SettingRow
              title="Разрешить LAN подключения"
              subtitle="Исключить локальную сеть из VPN туннеля"
              right={<GlassToggle checked={settings.allowLan} onChange={(v) => updateSettings({ allowLan: v })} />}
            />
            <SettingRow
              title="Доступ через хотспот"
              subtitle="Открыть локальный прокси на 0.0.0.0 для других устройств в сети"
              right={<GlassToggle checked={settings.hotspotAccess} onChange={(v) => updateSettings({ hotspotAccess: v })} />}
            />
            <SettingRow
              title="LAN через прокси"
              subtitle="Направить локальный трафик через VPN прокси"
              right={<GlassToggle checked={settings.lanViaProxy} onChange={(v) => updateSettings({ lanViaProxy: v })} />}
            />
            <SettingRow
              title='Кнопка "Только прокси"'
              subtitle="Показывать быстрый переключатель прокси на главном экране"
              right={
                <GlassToggle checked={settings.showProxyOnlyBtn} onChange={(v) => updateSettings({ showProxyOnlyBtn: v })} />
              }
            />
            <div className="px-4 py-3.5">
              <div className="text-[13.5px] font-medium text-zinc-100">Дополнительные адреса в обход прокси</div>
              <div className="text-[11.5px] text-zinc-500 mt-0.5 mb-2">Хосты через точку с запятой (напр. *.local)</div>
              <input
                type="text"
                value={settings.bypassAddresses}
                onChange={(e) => updateSettings({ bypassAddresses: e.target.value })}
                className="w-full optical-input rounded-[12px] px-3 py-2 text-[12.5px] font-mono text-zinc-200"
              />
            </div>
            <div className="px-4 py-3.5 flex items-center justify-between gap-4">
              <div>
                <div className="text-[13.5px] font-medium text-zinc-100">Локальный прокси-порт</div>
                <div className="text-[11.5px] text-zinc-500 mt-0.5">
                  SOCKS5: {settings.localPort}, HTTP: {settings.localPort + 1}. Применяется после переподключения.
                </div>
              </div>
              <input
                type="number"
                min={1024}
                max={65530}
                value={settings.localPort}
                onChange={(e) => updateSettings({ localPort: Math.max(1024, Math.min(65530, Number(e.target.value) || 10808)) })}
                className="w-24 optical-input rounded-[11px] px-3 py-1.5 text-right font-mono text-[13px] text-white"
              />
            </div>
          </div>

          <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">SOCKS5 / Прокси</div>
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
            <SettingRow
              title="SOCKS5 авторизация"
              subtitle="Защищает локальный SOCKS5-порт от сканирования другими приложениями"
              right={<GlassToggle checked={settings.socksAuth} onChange={(v) => updateSettings({ socksAuth: v })} />}
            />
            <SettingRow
              title="Логин"
              right={
                <button
                  type="button"
                  onClick={() => handleCopy("user", settings.socksUser)}
                  className="flex items-center gap-2 font-mono text-[12.5px] text-zinc-200 hover:text-white cursor-pointer"
                >
                  <span>{settings.socksUser}</span>
                  {copiedKey === "user" ? <Check className="w-3.5 h-3.5 text-emerald-400" /> : <Copy className="w-3.5 h-3.5 text-zinc-400" />}
                </button>
              }
            />
            <SettingRow
              title="Пароль"
              right={
                <button
                  type="button"
                  onClick={() => handleCopy("pass", settings.socksPass)}
                  className="flex items-center gap-2 font-mono text-[12.5px] text-zinc-200 hover:text-white cursor-pointer"
                >
                  <span>••••••••••••</span>
                  {copiedKey === "pass" ? <Check className="w-3.5 h-3.5 text-emerald-400" /> : <Copy className="w-3.5 h-3.5 text-zinc-400" />}
                </button>
              }
            />
            <SettingRow
              title="Сбросить логин/пароль"
              onClick={handleRegenSocks}
              right={<RefreshCw className="w-4 h-4 text-zinc-300" />}
            />
            <SettingRow
              title="Блокировать UDP"
              subtitle="Отключает DNS-over-UDP, QUIC, голосовые звонки и игры. Включайте осознанно"
              right={<GlassToggle checked={settings.blockUdp} onChange={(v) => updateSettings({ blockUdp: v })} />}
            />
            <SettingRow
              title="HTTP-прокси авторизация"
              subtitle="Защитить локальный HTTP-прокси тем же логином и паролем"
              right={<GlassToggle checked={settings.httpAuth} onChange={(v) => updateSettings({ httpAuth: v })} />}
            />
          </div>
        </div>
      );
    }

    if (subPage === "tunnel") {
      return (
        <div>
          {header("Туннель")}
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden mb-5">
            <SettingRow
              title="Обходить российские сайты и IP"
              subtitle="Направлять geosite:category-ru и geoip:ru напрямую (в режиме «Правила»)"
              right={<GlassToggle checked={settings.bypassRu} onChange={(v) => updateSettings({ bypassRu: v })} />}
            />
            <SettingRow
              title="Блокировать QUIC (UDP/443)"
              subtitle="Убирает 3–5 сек задержки (скелетоны) в браузере и на YouTube"
              right={<GlassToggle checked={settings.blockQuic} onChange={(v) => updateSettings({ blockQuic: v })} />}
            />
            <SettingRow
              title="Блокировка рекламы"
              subtitle="Фильтрация доменов geosite:category-ads-all через blackhole"
              right={<GlassToggle checked={settings.blockAds} onChange={(v) => updateSettings({ blockAds: v })} />}
            />
            <div className="px-4 py-3.5 flex items-center justify-between gap-4">
              <div>
                <div className="text-[13.5px] font-medium text-zinc-100">MTU интерфейса TUN</div>
                <div className="text-[11.5px] text-zinc-500 mt-0.5">По умолчанию 1500 (для нестабильных сетей можно 1380–1420)</div>
              </div>
              <input
                type="number"
                min={1280}
                max={9000}
                value={settings.tunMtu}
                onChange={(e) => updateSettings({ tunMtu: Number(e.target.value) || 1500 })}
                className="w-24 optical-input rounded-[11px] px-3 py-1.5 text-right font-mono text-[13px] text-white"
              />
            </div>
          </div>

          <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Фрагментация и Mux</div>
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
            <SettingRow
              title="Фрагментация TLS-пакетов"
              subtitle="Дробит ClientHello для обхода DPI (включайте только при проблемах с TLS)"
              right={<GlassToggle checked={settings.fragmentEnabled} onChange={(v) => updateSettings({ fragmentEnabled: v })} />}
            />
            {settings.fragmentEnabled && (
              <div className="px-4 py-3.5 grid grid-cols-3 gap-3">
                <div>
                  <div className="text-[11px] text-zinc-500 mb-1">Packets</div>
                  <input
                    value={settings.fragmentPackets}
                    onChange={(e) => updateSettings({ fragmentPackets: e.target.value })}
                    className="w-full optical-input rounded-[10px] px-2.5 py-1.5 text-[12px] font-mono text-zinc-100"
                  />
                </div>
                <div>
                  <div className="text-[11px] text-zinc-500 mb-1">Length</div>
                  <input
                    value={settings.fragmentLength}
                    onChange={(e) => updateSettings({ fragmentLength: e.target.value })}
                    className="w-full optical-input rounded-[10px] px-2.5 py-1.5 text-[12px] font-mono text-zinc-100"
                  />
                </div>
                <div>
                  <div className="text-[11px] text-zinc-500 mb-1">Interval (ms)</div>
                  <input
                    value={settings.fragmentInterval}
                    onChange={(e) => updateSettings({ fragmentInterval: e.target.value })}
                    className="w-full optical-input rounded-[10px] px-2.5 py-1.5 text-[12px] font-mono text-zinc-100"
                  />
                </div>
              </div>
            )}
            <SettingRow
              title="Мультиплексирование (Mux)"
              subtitle="Автоматически отключается для серверов с XTLS-Vision"
              right={<GlassToggle checked={settings.muxEnabled} onChange={(v) => updateSettings({ muxEnabled: v })} />}
            />
          </div>
        </div>
      );
    }

    if (subPage === "fakedns") {
      return (
        <div>
          {header("Исключения FakeDNS")}
          <div className="optical-glass rounded-[22px] p-5">
            <div className="text-[13px] text-zinc-300 mb-2">
              Домены, которые всегда получают реальный IP (через точку с запятой):
            </div>
            <textarea
              rows={4}
              value={settings.fakeDnsExclusions}
              onChange={(e) => updateSettings({ fakeDnsExclusions: e.target.value })}
              className="w-full optical-input rounded-[14px] p-3 font-mono text-[12.5px] text-zinc-100 resize-none"
            />
          </div>
        </div>
      );
    }

    if (subPage === "ping") {
      return (
        <div>
          {header("Настройки пинга")}
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
            <div className="px-4 py-3.5 flex items-center justify-between gap-4">
              <div>
                <div className="text-[13.5px] font-medium text-zinc-100">Таймаут TCP-пинга (мс)</div>
                <div className="text-[11.5px] text-zinc-500 mt-0.5">Максимальное ожидание ответа от узла</div>
              </div>
              <input
                type="number"
                min={500}
                max={10000}
                step={250}
                value={settings.pingTimeoutMs}
                onChange={(e) => updateSettings({ pingTimeoutMs: Number(e.target.value) || 3000 })}
                className="w-24 optical-input rounded-[11px] px-3 py-1.5 text-right font-mono text-[13px] text-white"
              />
            </div>
          </div>
        </div>
      );
    }

    if (subPage === "advanced") {
      return (
        <div>
          {header("Расширенные настройки")}
          <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
            <SettingRow
              title="Уровень логирования ядра"
              subtitle="Подробность журнала Xray-core"
              right={
                <select
                  value={settings.logLevel}
                  onChange={(e) => updateSettings({ logLevel: e.target.value })}
                  className="optical-input rounded-[10px] px-3 py-1.5 text-[12.5px] text-zinc-100 bg-zinc-950"
                >
                  <option value="none">none</option>
                  <option value="warning">warning</option>
                  <option value="info">info</option>
                  <option value="debug">debug</option>
                </select>
              }
            />
            <SettingRow
              title="Права администратора Windows"
              subtitle={isAdmin ? "Запущено с повышенными правами (TUN готов)" : "Обычный режим (для TUN требуется перезапуск)"}
              right={
                isAdmin ? (
                  <span className="text-[12px] text-emerald-400 font-medium">Активно</span>
                ) : (
                  <button
                    type="button"
                    onClick={handleRestartAdmin}
                    className="px-3 py-1.5 rounded-full optical-pill text-[12px] text-white hover:brightness-125 cursor-pointer"
                  >
                    Перезапустить
                  </button>
                )
              }
            />
          </div>
        </div>
      );
    }

    if (subPage === "logs") {
      return (
        <div className="flex flex-col h-full">
          <div className="flex items-center justify-between mb-4">
            <div className="flex items-center gap-3">
              <button
                type="button"
                onClick={() => setSubPage(null)}
                className="w-9 h-9 rounded-full optical-pill flex items-center justify-center hover:brightness-125 transition cursor-pointer"
              >
                <ChevronLeft className="w-4 h-4 text-zinc-200" />
              </button>
              <div>
                <h2 className="text-[18px] font-semibold text-white leading-tight">Логи туннеля</h2>
                <div className="text-[11.5px] text-zinc-500 font-mono">selenia.log • {logs.length} записей</div>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <select
                value={settings.logLevel}
                onChange={(e) => updateSettings({ logLevel: e.target.value })}
                className="optical-input rounded-full px-3 py-1.5 text-[12px] text-zinc-200 bg-zinc-950"
              >
                <option value="none">None</option>
                <option value="warning">Warning</option>
                <option value="info">Info</option>
                <option value="debug">Debug</option>
              </select>
              <button
                type="button"
                onClick={() =>
                  handleCopy(
                    "logs",
                    logs.map((l) => `${l.ts} [${l.level}/${l.tag}] ${l.message}`).join("\n")
                  )
                }
                className="px-3 py-1.5 rounded-full optical-pill text-[12px] text-zinc-200 hover:text-white cursor-pointer"
              >
                {copiedKey === "logs" ? "Скопировано" : "Копировать"}
              </button>
              <button
                type="button"
                onClick={async () => {
                  if (isTauriEnv()) await callBackend("clear_logs").catch(() => {});
                  setLogs([]);
                }}
                className="px-3 py-1.5 rounded-full bg-white/[0.06] border border-white/10 text-[12px] text-zinc-400 hover:text-red-400 cursor-pointer"
              >
                Очистить
              </button>
            </div>
          </div>

          <div className="relative mb-3">
            <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
            <input
              value={logSearch}
              onChange={(e) => setLogSearch(e.target.value)}
              placeholder="Фильтр по тексту, IP или домену..."
              className="w-full optical-input rounded-full pl-9 pr-4 py-2 text-[12.5px] text-zinc-200"
            />
          </div>

          <div className="optical-glass rounded-[20px] p-4 font-mono text-[11.5px] leading-relaxed overflow-y-auto max-h-[420px] space-y-1 selectable">
            {filteredLogs.length === 0 ? (
              <div className="text-zinc-600 text-center py-10">Журнал пуст</div>
            ) : (
              filteredLogs.map((l, idx) => (
                <div key={idx} className="flex gap-2.5 break-all">
                  <span className="text-zinc-600 shrink-0">{l.ts.slice(11)}</span>
                  <span
                    className={`shrink-0 ${
                      l.level === "ERR"
                        ? "text-rose-400"
                        : l.level === "WARN"
                        ? "text-amber-300"
                        : l.level === "CORE"
                        ? "text-sky-300"
                        : "text-zinc-400"
                    }`}
                  >
                    [{l.tag}]
                  </span>
                  <span className="text-zinc-200">{l.message}</span>
                </div>
              ))
            )}
          </div>
        </div>
      );
    }

    if (subPage === "backup") {
      return (
        <div>
          {header("Резервное копирование")}
          <div className="optical-glass rounded-[22px] p-5 space-y-4">
            <div className="flex items-center gap-3">
              <button
                type="button"
                onClick={handleExportBackup}
                className="px-4 py-2 rounded-full optical-pill text-[13px] text-white flex items-center gap-2 hover:brightness-125 cursor-pointer"
              >
                <Download className="w-4 h-4" /> Экспортировать JSON
              </button>
              <button
                type="button"
                onClick={handleImportBackup}
                className="px-4 py-2 rounded-full bg-white/[0.06] border border-white/15 text-[13px] text-zinc-200 flex items-center gap-2 hover:bg-white/10 cursor-pointer"
              >
                <Upload className="w-4 h-4" /> Восстановить из JSON
              </button>
            </div>
            <textarea
              rows={9}
              value={backupText}
              onChange={(e) => setBackupText(e.target.value)}
              placeholder="Нажмите «Экспортировать JSON» или вставьте сохранённый JSON для восстановления..."
              className="w-full optical-input rounded-[14px] p-3 font-mono text-[11.5px] text-zinc-200 resize-none"
            />
          </div>
        </div>
      );
    }

    if (subPage === "urlschemes") {
      return (
        <div>
          {header("URL-схемы")}
          <div className="optical-glass rounded-[22px] p-5 space-y-3 text-[13px] text-zinc-300">
            <div className="font-mono text-[12px] p-3 rounded-[12px] bg-black/60 border border-white/10 selectable">
              selenia://import?url=&lt;subscription_url&gt;
            </div>
            <div className="font-mono text-[12px] p-3 rounded-[12px] bg-black/60 border border-white/10 selectable">
              selenia://connect
            </div>
            <p className="text-[12px] text-zinc-500">
              Схемы позволяют передавать ссылки подписок и команды управления напрямую в клиент.
            </p>
          </div>
        </div>
      );
    }

    if (subPage === "about") {
      return (
        <div>
          {header("О приложении")}
          <div className="optical-glass rounded-[22px] p-6 space-y-5">
            <div className="flex items-center gap-4">
              <SeleniaLogo size={52} />
              <div>
                <div className="text-[18px] font-semibold text-white">Selenia</div>
                <div className="text-[12.5px] text-zinc-400">Версия 1.0.0 • Windows x64 (Tauri + Rust)</div>
              </div>
            </div>

            <div className="rounded-[16px] bg-black/50 border border-white/[0.08] p-4 flex items-center justify-between gap-4">
              <div>
                <div className="text-[13px] font-medium text-zinc-200">Ядро Xray-core</div>
                <div className="text-[12px] font-mono text-zinc-400 mt-0.5">
                  {coreReady ? `Установлено: ${xrayVersion}` : "Ядро не найдено в папке bin"}
                  {" • "}
                  {tunReady ? "Wintun TUN готов" : "TUN-драйвер не найден"}
                </div>
              </div>
              <button
                type="button"
                disabled={busyAction === "updateCore"}
                onClick={handleUpdateCore}
                className="px-4 py-2 rounded-full optical-pill text-[12.5px] font-medium text-white flex items-center gap-2 hover:brightness-125 disabled:opacity-50 cursor-pointer"
              >
                <RefreshCw className={`w-3.5 h-3.5 ${busyAction === "updateCore" ? "animate-spin" : ""}`} />
                {busyAction === "updateCore" ? "Загрузка..." : "Обновить ядро"}
              </button>
            </div>
          </div>
        </div>
      );
    }

    return null;
  };

  // ---------------------------------------------------------
  // MAIN RENDER
  // ---------------------------------------------------------
  return (
    <div className="relative w-full h-full bg-black text-white flex flex-col overflow-hidden">
      {/* Smoky Silk AMOLED Background */}
      <div className="silk-bg">
        <div className="silk-wave silk-wave-1" />
        <div className="silk-wave silk-wave-2" />
        <div className="silk-wave silk-wave-3" />
        <div className="silk-grain" />
      </div>

      {/* Custom Frameless Titlebar */}
      <div
        data-tauri-drag-region
        onMouseDown={(e) => {
          if (e.target === e.currentTarget) windowControls.startDragging();
        }}
        className="relative z-30 h-11 px-4 flex items-center justify-between shrink-0"
      >
        <div className="flex items-center gap-2.5 pointer-events-none">
          <span className="text-[12.5px] font-medium tracking-wide text-zinc-400">Selenia</span>
          {isAdmin && (
            <span className="text-[10px] px-2 py-0.5 rounded-full bg-white/[0.06] border border-white/10 text-zinc-400">
              Admin
            </span>
          )}
        </div>

        {/* Center Spotlight Bar */}
        <button
          type="button"
          onClick={() => setSpotlightOpen(true)}
          className="optical-pill h-7 px-3.5 rounded-full flex items-center gap-2.5 text-[12px] text-zinc-400 hover:text-zinc-200 transition w-64 justify-between cursor-pointer"
        >
          <span className="flex items-center gap-2 truncate">
            <Search className="w-3.5 h-3.5 text-zinc-400" />
            <span>Поиск или команда...</span>
          </span>
          <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/[0.07] text-zinc-400">Ctrl K</span>
        </button>

        {/* Window Controls */}
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={windowControls.minimize}
            className="w-8 h-7 rounded-lg flex items-center justify-center text-zinc-400 hover:bg-white/[0.08] hover:text-white transition cursor-pointer"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={windowControls.toggleMaximize}
            className="w-8 h-7 rounded-lg flex items-center justify-center text-zinc-400 hover:bg-white/[0.08] hover:text-white transition cursor-pointer"
          >
            <Square className="w-3 h-3" />
          </button>
          <button
            type="button"
            onClick={windowControls.close}
            className="w-8 h-7 rounded-lg flex items-center justify-center text-zinc-400 hover:bg-rose-500/80 hover:text-white transition cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Body Layout: Floating Vertical Dock + Content */}
      <div className="relative z-10 flex-1 flex gap-4 px-4 pb-4 pt-1 min-h-0">
        {/* Left Floating Vertical Dock */}
        <aside className="relative w-[68px] optical-glass rounded-[34px] py-3.5 flex flex-col items-center justify-between shrink-0 z-20">
          {/* Top: Logo + Quick Action (+) */}
          <div className="flex flex-col items-center gap-3">
            <SeleniaLogo size={38} />
            <div className="relative">
              <button
                type="button"
                onClick={() => setQuickOpen((v) => !v)}
                title="Быстрые действия"
                className={`w-10 h-10 rounded-full flex items-center justify-center transition-all duration-300 cursor-pointer border ${
                  quickOpen
                    ? "rotate-45 bg-white text-black border-white shadow-[0_0_20px_rgba(255,255,255,0.45)]"
                    : "optical-pill text-white hover:brightness-125"
                }`}
              >
                <Plus className="w-4 h-4" />
              </button>

              {quickOpen && (
                <div className="absolute left-14 top-0 w-56 optical-glass rounded-[22px] p-2 shadow-2xl z-50 border border-white/20">
                  {[
                    {
                      icon: Plus,
                      label: "Добавить подписку",
                      action: () => {
                        setTab("servers");
                        setAddModalOpen(true);
                      },
                    },
                    {
                      icon: Zap,
                      label: "Пинг всех серверов",
                      action: () => {
                        setTab("servers");
                        handlePingAll();
                      },
                    },
                    {
                      icon: Globe,
                      label: "Проверить мой IP",
                      action: () => {
                        setTab("home");
                        handleCheckIp();
                      },
                    },
                    {
                      icon: Terminal,
                      label: "Логи туннеля",
                      action: () => {
                        setTab("settings");
                        setSubPage("logs");
                      },
                    },
                  ].map((item) => (
                    <button
                      key={item.label}
                      type="button"
                      onClick={() => {
                        setQuickOpen(false);
                        item.action();
                      }}
                      className="w-full flex items-center gap-3 px-3 py-2.5 rounded-[14px] text-[13px] text-zinc-200 hover:bg-white/[0.09] hover:text-white transition cursor-pointer"
                    >
                      <item.icon className="w-4 h-4 text-zinc-400" />
                      <span>{item.label}</span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          </div>

          {/* Center: 3 Navigation Tabs with Sliding Optical Pill */}
          <div ref={navContainerRef} className="relative flex flex-col items-center gap-2 w-full px-2.5">
            {pillPos.ready && (
              <div
                style={{
                  transform: `translateY(${pillPos.top}px)`,
                  height: pillPos.height,
                }}
                className="pointer-events-none absolute left-2.5 right-2.5 top-0 rounded-full optical-pill transition-transform duration-300 ease-[cubic-bezier(0.22,1,0.36,1)]"
              />
            )}
            {[
              { id: "home", icon: Shield, title: "Главная" },
              { id: "servers", icon: Server, title: "Серверы" },
              { id: "settings", icon: Settings, title: "Настройки" },
            ].map((item) => {
              const active = tab === item.id;
              return (
                <button
                  key={item.id}
                  ref={(el) => {
                    navBtnRefs.current[item.id] = el;
                  }}
                  type="button"
                  title={item.title}
                  onClick={() => {
                    setTab(item.id);
                    if (item.id !== "settings") setSubPage(null);
                  }}
                  className={`relative z-10 w-11 h-11 rounded-full flex items-center justify-center transition-colors cursor-pointer ${
                    active ? "text-white" : "text-zinc-500 hover:text-zinc-200"
                  }`}
                >
                  <item.icon className="w-[19px] h-[19px]" />
                </button>
              );
            })}
          </div>

          {/* Bottom: Live Status Dot Pill (no Exit button) */}
          <button
            type="button"
            onClick={() => setTab("home")}
            title={isConnected ? "Подключено" : "Отключено"}
            className="w-10 h-10 rounded-full optical-pill flex items-center justify-center cursor-pointer"
          >
            <span
              className={`w-2.5 h-2.5 rounded-full transition-all duration-500 ${
                isConnected
                  ? "bg-emerald-400 shadow-[0_0_12px_#34d399]"
                  : isConnecting
                  ? "bg-amber-300 animate-pulse shadow-[0_0_10px_#fcd34d]"
                  : "bg-zinc-600"
              }`}
            />
          </button>
        </aside>

        {/* Main Content Viewport */}
        <main className="flex-1 min-w-0 overflow-y-auto pr-1">
          {/* ---------------- HOME TAB ---------------- */}
          {tab === "home" && (
            <div className="h-full flex flex-col items-center justify-center max-w-2xl mx-auto py-4">
              {/* Top Active Server Selector Pill */}
              <button
                type="button"
                onClick={() => setTab("servers")}
                className="optical-pill px-4 py-2 rounded-full flex items-center gap-3 mb-8 hover:brightness-115 transition cursor-pointer max-w-full"
              >
                <span className="text-[11px] font-mono px-2 py-0.5 rounded-full bg-white/10 text-zinc-200">
                  {activeServer ? activeServer.country : "—"}
                </span>
                <span className="text-[13.5px] font-medium text-white truncate max-w-[260px]">
                  {activeServer ? activeServer.name : "Добавить подписку или сервер"}
                </span>
                {activeServer?.ping != null && (
                  <span className={`text-[11.5px] font-mono ${pingColor(activeServer.ping)}`}>
                    {activeServer.ping} мс
                  </span>
                )}
                <ChevronRight className="w-3.5 h-3.5 text-zinc-400 shrink-0" />
              </button>

              {/* Hero Optical Power Button */}
              <div className="relative flex items-center justify-center mb-7">
                {isConnected && (
                  <div
                    className="absolute w-52 h-52 rounded-full animate-pulse-ring pointer-events-none"
                    style={{
                      background: "radial-gradient(circle, rgba(var(--accent-rgb), 0.24) 0%, transparent 70%)",
                    }}
                  />
                )}
                <button
                  type="button"
                  disabled={busyAction === "connect" || busyAction === "disconnect"}
                  onClick={() => handleToggleConnect()}
                  className={`relative w-40 h-40 rounded-full optical-pill flex flex-col items-center justify-center gap-2 transition-all duration-500 cursor-pointer active:scale-95 ${
                    isConnected
                      ? "border-white/50 shadow-[inset_0_2px_2px_rgba(255,255,255,0.65),0_0_50px_rgba(var(--accent-rgb),0.28)]"
                      : "hover:brightness-115"
                  }`}
                >
                  <Power
                    className={`w-11 h-11 transition-all duration-500 ${
                      isConnecting ? "animate-pulse text-amber-300" : isConnected ? "text-white" : "text-zinc-400"
                    }`}
                    style={isConnected ? { color: "var(--accent)", filter: "drop-shadow(0 0 12px rgba(var(--accent-rgb), 0.55))" } : undefined}
                  />
                  <span className="text-[11.5px] uppercase tracking-[0.2em] text-zinc-400 font-medium">
                    {isConnecting ? "Запуск" : isConnected ? "Активен" : "Подключить"}
                  </span>
                </button>
              </div>

              {/* Status & Live Timer */}
              <div className="text-center mb-7">
                <div className="text-[22px] font-semibold tracking-tight text-white">
                  {isConnected ? formatDuration(elapsedSec) : isConnecting ? "Установка туннеля..." : "Отключено"}
                </div>
                <div className="flex items-center justify-center gap-2.5 mt-1.5 text-[12.5px] text-zinc-400">
                  {ipInfo ? (
                    <>
                      <span className="font-mono text-zinc-200">{ipInfo.ip}</span>
                      <span>•</span>
                      <span>{[ipInfo.country, ipInfo.city].filter(Boolean).join(", ")}</span>
                    </>
                  ) : (
                    <span>
                      {isConnected
                        ? `${connection.mode === "tun" ? "Wintun TUN" : `Прокси 127.0.0.1:${settings.localPort + 1}`}`
                        : "Выберите сервер и нажмите кнопку питания"}
                    </span>
                  )}
                  <button
                    type="button"
                    onClick={handleCheckIp}
                    disabled={checkingIp}
                    title="Проверить внешний IP"
                    className="p-1 rounded-full hover:bg-white/10 text-zinc-400 hover:text-white transition cursor-pointer"
                  >
                    <RefreshCw className={`w-3.5 h-3.5 ${checkingIp ? "animate-spin" : ""}`} />
                  </button>
                </div>
              </div>

              {/* Mode & Routing Segmented Optical Pills */}
              <div className="w-full max-w-lg grid grid-cols-2 gap-3">
                {/* Mode Toggle */}
                <div className="optical-glass rounded-[22px] p-1.5 flex items-center gap-1">
                  {[
                    { id: "proxy", label: "Прокси" },
                    { id: "tun", label: "TUN" },
                  ].map((m) => {
                    const active = settings.mode === m.id;
                    return (
                      <button
                        key={m.id}
                        type="button"
                        onClick={() => updateSettings({ mode: m.id })}
                        className={`flex-1 py-2 rounded-[16px] text-[12.5px] font-medium transition cursor-pointer ${
                          active ? "optical-pill text-white" : "text-zinc-500 hover:text-zinc-200"
                        }`}
                      >
                        {m.label}
                      </button>
                    );
                  })}
                </div>

                {/* Routing Toggle */}
                <div className="optical-glass rounded-[22px] p-1.5 flex items-center gap-1">
                  {[
                    { id: "rules", label: "Правила" },
                    { id: "global", label: "Глобально" },
                  ].map((r) => {
                    const active = settings.routingMode === r.id;
                    return (
                      <button
                        key={r.id}
                        type="button"
                        onClick={() => updateSettings({ routingMode: r.id })}
                        className={`flex-1 py-2 rounded-[16px] text-[12.5px] font-medium transition cursor-pointer ${
                          active ? "optical-pill text-white" : "text-zinc-500 hover:text-zinc-200"
                        }`}
                      >
                        {r.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Admin Hint if TUN selected without Admin */}
              {settings.mode === "tun" && !isAdmin && (
                <div className="mt-4 w-full max-w-lg optical-glass rounded-[18px] px-4 py-3 flex items-center justify-between gap-3 border-amber-400/25">
                  <div className="flex items-center gap-2.5 text-[12px] text-amber-200/90">
                    <AlertTriangle className="w-4 h-4 shrink-0 text-amber-300" />
                    <span>Для режима TUN требуются права администратора Windows</span>
                  </div>
                  <button
                    type="button"
                    onClick={handleRestartAdmin}
                    className="px-3 py-1 rounded-full optical-pill text-[11.5px] text-white shrink-0 hover:brightness-125 cursor-pointer"
                  >
                    От админа
                  </button>
                </div>
              )}

              {/* Optional "Proxy Only" Quick Button */}
              {settings.showProxyOnlyBtn && (
                <div className="mt-3 text-[12px] text-zinc-400 font-mono">
                  SOCKS5 127.0.0.1:{settings.localPort} • HTTP 127.0.0.1:{settings.localPort + 1}
                </div>
              )}

              {/* Optional Memory / Core Strip */}
              {settings.memoryMonitor && (
                <div className="mt-4 optical-glass rounded-full px-4 py-1.5 flex items-center gap-4 text-[11.5px] text-zinc-400 font-mono">
                  <span>QUIC: {settings.blockQuic ? "REJECT" : "ALLOW"}</span>
                  <span>•</span>
                  <span>РФ: {settings.bypassRu && settings.routingMode === "rules" ? "DIRECT" : "VPN"}</span>
                  <span>•</span>
                  <span>Порт: {settings.localPort}</span>
                </div>
              )}
            </div>
          )}

          {/* ---------------- SERVERS TAB ---------------- */}
          {tab === "servers" && (
            <div className="max-w-3xl mx-auto py-2 space-y-5">
              <div className="flex items-center justify-between gap-3">
                <div>
                  <h1 className="text-[22px] font-semibold tracking-tight text-white">Серверы</h1>
                  <div className="text-[12px] text-zinc-500">
                    Подписок: {subscriptions.length} • Узлов: {servers.length}
                  </div>
                </div>
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    disabled={busyAction === "pingAll" || servers.length === 0}
                    onClick={handlePingAll}
                    className="px-3.5 py-2 rounded-full optical-pill text-[12.5px] text-zinc-200 hover:text-white flex items-center gap-2 disabled:opacity-40 cursor-pointer"
                  >
                    <Activity className={`w-3.5 h-3.5 ${busyAction === "pingAll" ? "animate-pulse" : ""}`} />
                    Пинг
                  </button>
                  <button
                    type="button"
                    onClick={() => setAddModalOpen(true)}
                    className="px-4 py-2 rounded-full optical-pill text-[12.5px] font-medium text-white flex items-center gap-1.5 hover:brightness-125 cursor-pointer"
                  >
                    <Plus className="w-4 h-4" /> Добавить
                  </button>
                </div>
              </div>

              {/* Subscriptions List */}
              {subscriptions.length > 0 && (
                <div className="space-y-2.5">
                  {subscriptions.map((sub) => {
                    const used = sub.uploadBytes + sub.downloadBytes;
                    const pct = sub.totalBytes > 0 ? Math.min(100, Math.round((used / sub.totalBytes) * 100)) : 0;
                    const expireDate = sub.expireTs
                      ? new Date(sub.expireTs * 1000).toLocaleDateString("ru-RU")
                      : null;
                    return (
                      <div key={sub.id} className="optical-glass rounded-[22px] p-4">
                        <div className="flex items-center justify-between gap-3">
                          <div className="min-w-0">
                            <div className="text-[14.5px] font-semibold text-white truncate">{sub.name}</div>
                            <div className="text-[11.5px] text-zinc-500 mt-0.5 flex items-center gap-2 flex-wrap">
                              <span>{sub.serverCount} серв.</span>
                              <span>•</span>
                              <span>Обновлено {sub.updatedAt.slice(11, 16)}</span>
                              {expireDate && (
                                <>
                                  <span>•</span>
                                  <span>до {expireDate}</span>
                                </>
                              )}
                            </div>
                          </div>
                          <div className="flex items-center gap-1.5 shrink-0">
                            <button
                              type="button"
                              onClick={() => handleRefreshSub(sub.id)}
                              disabled={busyAction === `sub-${sub.id}`}
                              className="w-8 h-8 rounded-full optical-pill flex items-center justify-center text-zinc-200 hover:text-white cursor-pointer"
                              title="Обновить подписку"
                            >
                              <RefreshCw className={`w-3.5 h-3.5 ${busyAction === `sub-${sub.id}` ? "animate-spin" : ""}`} />
                            </button>
                            <button
                              type="button"
                              onClick={() => handleDeleteSub(sub.id)}
                              className="w-8 h-8 rounded-full bg-white/[0.05] border border-white/10 flex items-center justify-center text-zinc-400 hover:text-rose-400 cursor-pointer"
                              title="Удалить подписку"
                            >
                              <Trash2 className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>
                        {sub.totalBytes > 0 && (
                          <div className="mt-3">
                            <div className="flex justify-between text-[11px] text-zinc-400 mb-1">
                              <span>Использовано {formatBytes(used)}</span>
                              <span>из {formatBytes(sub.totalBytes)}</span>
                            </div>
                            <div className="h-1.5 rounded-full bg-white/[0.08] overflow-hidden">
                              <div
                                className="h-full rounded-full transition-all duration-500"
                                style={{ width: `${pct}%`, backgroundColor: "var(--accent)" }}
                              />
                            </div>
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>
              )}

              {/* Search & Sort Bar */}
              {servers.length > 0 && (
                <div className="flex items-center gap-2.5">
                  <div className="relative flex-1">
                    <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
                    <input
                      value={serverSearch}
                      onChange={(e) => setServerSearch(e.target.value)}
                      placeholder="Поиск сервера..."
                      className="w-full optical-input rounded-full pl-9 pr-4 py-2 text-[12.5px] text-zinc-200"
                    />
                  </div>
                  <select
                    value={settings.sortMode}
                    onChange={(e) => updateSettings({ sortMode: e.target.value })}
                    className="optical-input rounded-full px-3.5 py-2 text-[12.5px] text-zinc-200 bg-zinc-950"
                  >
                    <option value="default">По умолчанию</option>
                    <option value="ping">По пингу</option>
                    <option value="name">По имени</option>
                  </select>
                </div>
              )}

              {/* Server Cards */}
              {sortedServers.length === 0 ? (
                <div className="optical-glass rounded-[24px] p-10 text-center">
                  <Server className="w-9 h-9 text-zinc-600 mx-auto mb-3" />
                  <div className="text-[15px] font-medium text-zinc-200">Нет добавленных серверов</div>
                  <div className="text-[12.5px] text-zinc-500 mt-1 mb-5">
                    Вставьте вашу ссылку-подписку (https://...) или ключ vless:// / trojan:// / vmess:// / ss://
                  </div>
                  <button
                    type="button"
                    onClick={() => setAddModalOpen(true)}
                    className="px-5 py-2.5 rounded-full optical-pill text-[13px] font-medium text-white hover:brightness-125 cursor-pointer"
                  >
                    Добавить подписку
                  </button>
                </div>
              ) : (
                <div className="space-y-2">
                  {sortedServers.map((s) => {
                    const selected = activeServer?.id === s.id;
                    return (
                      <div
                        key={s.id}
                        onClick={() => handleSelectServer(s.id)}
                        className={`rounded-[20px] px-4 py-3 flex items-center justify-between gap-3 transition-all cursor-pointer ${
                          selected
                            ? "optical-pill border-white/35"
                            : "optical-glass hover:bg-white/[0.06]"
                        }`}
                      >
                        <div className="flex items-center gap-3.5 min-w-0">
                          <div className="w-9 h-9 rounded-full bg-white/[0.07] border border-white/10 flex items-center justify-center font-mono text-[11px] text-zinc-200 shrink-0">
                            {s.country}
                          </div>
                          <div className="min-w-0">
                            <div className="text-[13.5px] font-medium text-white truncate">{s.name}</div>
                            <div className="text-[11px] font-mono text-zinc-500 flex items-center gap-1.5 mt-0.5">
                              <span className="uppercase">{s.protocol}</span>
                              {s.security !== "none" && (
                                <>
                                  <span>•</span>
                                  <span className="uppercase">{s.security}</span>
                                </>
                              )}
                              {s.flow && (
                                <>
                                  <span>•</span>
                                  <span>{s.flow.replace("xtls-rprx-", "")}</span>
                                </>
                              )}
                            </div>
                          </div>
                        </div>

                        <div className="flex items-center gap-3 shrink-0">
                          <span className={`text-[12px] font-mono ${pingColor(s.ping)}`}>
                            {s.ping != null ? `${s.ping} мс` : "—"}
                          </span>
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              handleDeleteServer(s.id);
                            }}
                            className="p-1.5 rounded-full text-zinc-600 hover:text-rose-400 hover:bg-white/[0.06] transition cursor-pointer"
                          >
                            <Trash2 className="w-3.5 h-3.5" />
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          )}

          {/* ---------------- SETTINGS TAB ---------------- */}
          {tab === "settings" && (
            <div className="max-w-3xl mx-auto py-2 pb-8">
              {subPage ? (
                renderSettingsSubPage()
              ) : (
                <div className="space-y-5">
                  <div>
                    <h1 className="text-[22px] font-semibold tracking-tight text-white">Настройки</h1>
                    <div className="text-[12px] text-zinc-500">Selenia</div>
                  </div>

                  {/* ОФОРМЛЕНИЕ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Оформление</div>
                    <div className="optical-glass rounded-[22px] overflow-hidden">
                      <SettingRow
                        icon={Palette}
                        title="Оформление"
                        subtitle={`${ACCENTS.find((a) => a.id === settings.accent)?.label || "Серебро"} • Стекло ${settings.glassStrength}%`}
                        onClick={() => setSubPage("appearance")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* СОЕДИНЕНИЕ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Соединение</div>
                    <div className="optical-glass rounded-[22px] overflow-hidden">
                      <SettingRow
                        icon={Wifi}
                        title="Соединение"
                        subtitle="Автоподключение, kill switch, LAN, SOCKS5"
                        onClick={() => setSubPage("connection")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* ТУННЕЛЬ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Туннель</div>
                    <div className="optical-glass rounded-[22px] overflow-hidden">
                      <SettingRow
                        icon={Lock}
                        title="Туннель"
                        subtitle="Маршрутизация, обход РФ, QUIC REJECT, фрагментация, Mux"
                        onClick={() => setSubPage("tunnel")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* DNS */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">DNS</div>
                    <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
                      <div className="px-4 py-3.5 flex items-center justify-between gap-4">
                        <span className="text-[13.5px] font-medium text-zinc-100">Удалённый DNS</span>
                        <input
                          value={settings.remoteDns}
                          onChange={(e) => updateSettings({ remoteDns: e.target.value })}
                          className="w-60 optical-input rounded-[10px] px-3 py-1.5 text-right font-mono text-[12px] text-zinc-200"
                        />
                      </div>
                      <div className="px-4 py-3.5 flex items-center justify-between gap-4">
                        <span className="text-[13.5px] font-medium text-zinc-100">Локальный DNS</span>
                        <input
                          value={settings.localDns}
                          onChange={(e) => updateSettings({ localDns: e.target.value })}
                          className="w-40 optical-input rounded-[10px] px-3 py-1.5 text-right font-mono text-[12px] text-zinc-200"
                        />
                      </div>
                      <SettingRow
                        title="FakeDNS"
                        subtitle="Использовать FakeDNS для быстрого разрешения имён"
                        right={<GlassToggle checked={settings.fakeDns} onChange={(v) => updateSettings({ fakeDns: v })} />}
                      />
                      <SettingRow
                        title="Домены с настоящими IP (FakeDNS-исключения)"
                        subtitle="Домены, получающие реальные адреса"
                        onClick={() => setSubPage("fakedns")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* ПОДПИСКИ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Подписки</div>
                    <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
                      <div className="px-4 py-3.5 space-y-2.5">
                        <div className="flex items-center justify-between">
                          <div>
                            <div className="text-[13.5px] font-medium text-zinc-100">Автообновление</div>
                            <div className="text-[11.5px] text-zinc-500">Обновлять подписки автоматически</div>
                          </div>
                          <GlassToggle
                            checked={settings.subAutoUpdate}
                            onChange={(v) => updateSettings({ subAutoUpdate: v })}
                          />
                        </div>
                        {settings.subAutoUpdate && (
                          <div className="flex items-center gap-1.5 flex-wrap pt-1">
                            {[
                              { h: 1, l: "1 час" },
                              { h: 2, l: "2 часа" },
                              { h: 6, l: "6 часов" },
                              { h: 12, l: "12 часов" },
                              { h: 24, l: "24 часа" },
                            ].map((opt) => (
                              <button
                                key={opt.h}
                                type="button"
                                onClick={() => updateSettings({ subIntervalHours: opt.h })}
                                className={`px-2.5 py-1 rounded-full text-[11.5px] transition cursor-pointer ${
                                  settings.subIntervalHours === opt.h
                                    ? "optical-pill text-white"
                                    : "text-zinc-500 hover:text-zinc-200"
                                }`}
                              >
                                {opt.l}
                              </button>
                            ))}
                          </div>
                        )}
                      </div>
                      <SettingRow
                        title="Обновлять при запуске"
                        subtitle="Обновлять подписки при старте приложения"
                        right={
                          <GlassToggle checked={settings.subUpdateOnStart} onChange={(v) => updateSettings({ subUpdateOnStart: v })} />
                        }
                      />
                      <SettingRow
                        title="Пинг при запуске"
                        subtitle="Тестировать задержку серверов при открытии"
                        right={<GlassToggle checked={settings.pingOnStart} onChange={(v) => updateSettings({ pingOnStart: v })} />}
                      />
                      <SettingRow
                        title="Отправлять HWID"
                        subtitle="Передавать ID устройства в заголовках подписки"
                        right={<GlassToggle checked={settings.sendHwid} onChange={(v) => updateSettings({ sendHwid: v })} />}
                      />
                      <SettingRow
                        icon={Activity}
                        title="Настройки пинга"
                        subtitle={`TCP-пинг • таймаут ${settings.pingTimeoutMs} мс`}
                        onClick={() => setSubPage("ping")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* ПРОИЗВОДИТЕЛЬНОСТЬ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Производительность</div>
                    <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
                      <SettingRow
                        icon={Cpu}
                        title="Расширенные настройки"
                        subtitle="Уровень логов ядра, права администратора"
                        onClick={() => setSubPage("advanced")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                      <SettingRow
                        title="Отключать при сне"
                        subtitle="Останавливать туннель при переходе ПК в спящий режим"
                        right={
                          <GlassToggle checked={settings.disconnectOnSleep} onChange={(v) => updateSettings({ disconnectOnSleep: v })} />
                        }
                      />
                      <SettingRow
                        title="Монитор параметров"
                        subtitle="Показывать краткую сводку правил на главном экране"
                        right={<GlassToggle checked={settings.memoryMonitor} onChange={(v) => updateSettings({ memoryMonitor: v })} />}
                      />
                    </div>
                  </div>

                  {/* РАБОЧИЙ СТОЛ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Рабочий стол</div>
                    <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
                      <SettingRow
                        title="Сворачивать в трей"
                        subtitle="Продолжать работу в системном трее при закрытии окна"
                        right={
                          <GlassToggle checked={settings.minimizeToTray} onChange={(v) => updateSettings({ minimizeToTray: v })} />
                        }
                      />
                      <SettingRow
                        title="Запуск свёрнутым"
                        subtitle="Запускать приложение свёрнутым в трей"
                        right={
                          <GlassToggle checked={settings.startMinimized} onChange={(v) => updateSettings({ startMinimized: v })} />
                        }
                      />
                      <SettingRow
                        title="Автозапуск"
                        subtitle="Запускать Selenia при входе в Windows"
                        right={<GlassToggle checked={settings.autostart} onChange={(v) => updateSettings({ autostart: v })} />}
                      />
                    </div>
                  </div>

                  {/* ОТЛАДКА */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Отладка</div>
                    <div className="optical-glass rounded-[22px] overflow-hidden">
                      <SettingRow
                        icon={Terminal}
                        title="Логи туннеля"
                        subtitle="Терминальный просмотрщик событий ядра и сети"
                        onClick={() => setSubPage("logs")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* ПРИЛОЖЕНИЕ */}
                  <div>
                    <div className="text-[11px] uppercase tracking-widest text-zinc-500 px-1 mb-2">Приложение</div>
                    <div className="optical-glass rounded-[22px] divide-y divide-white/[0.06] overflow-hidden">
                      <SettingRow
                        icon={Link2}
                        title="URL-схемы"
                        subtitle="Команды управления через ссылки selenia://"
                        onClick={() => setSubPage("urlschemes")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                      <SettingRow
                        icon={HardDrive}
                        title="Резервное копирование"
                        subtitle="Экспорт и восстановление подписок и настроек"
                        onClick={() => setSubPage("backup")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                      <SettingRow
                        icon={Info}
                        title="О приложении"
                        subtitle="Selenia v1.0.0 • Обновление ядра"
                        onClick={() => setSubPage("about")}
                        right={<ChevronRight className="w-4 h-4 text-zinc-500" />}
                      />
                    </div>
                  </div>

                  {/* Reset Button */}
                  <button
                    type="button"
                    onClick={handleResetAll}
                    className="w-full py-3 rounded-[18px] bg-rose-500/10 border border-rose-500/25 text-rose-400 text-[13.5px] font-medium hover:bg-rose-500/20 transition cursor-pointer"
                  >
                    Сбросить настройки
                  </button>
                </div>
              )}
            </div>
          )}
        </main>
      </div>

      {/* Add Subscription / Server Modal */}
      {addModalOpen && (
        <div
          onClick={() => setAddModalOpen(false)}
          className="fixed inset-0 z-50 bg-black/70 backdrop-blur-md flex items-center justify-center p-4"
        >
          <form
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleAddSubscription}
            className="w-full max-w-md optical-glass rounded-[26px] p-6 space-y-4 border border-white/20"
          >
            <div className="flex items-center justify-between">
              <h3 className="text-[17px] font-semibold text-white">Добавить подписку или ключ</h3>
              <button
                type="button"
                onClick={() => setAddModalOpen(false)}
                className="p-1.5 rounded-full hover:bg-white/10 text-zinc-400 cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
            <div>
              <label className="block text-[12px] text-zinc-400 mb-1.5">Название (необязательно)</label>
              <input
                value={addName}
                onChange={(e) => setAddName(e.target.value)}
                placeholder="Например: Мой VPS"
                className="w-full optical-input rounded-[14px] px-3.5 py-2.5 text-[13px] text-white"
              />
            </div>
            <div>
              <label className="block text-[12px] text-zinc-400 mb-1.5">Ссылка подписки или конфиг</label>
              <textarea
                rows={4}
                required
                value={addInput}
                onChange={(e) => setAddInput(e.target.value)}
                placeholder="https://... или vless://... / trojan://... / vmess://... / ss://..."
                className="w-full optical-input rounded-[14px] px-3.5 py-2.5 text-[12.5px] font-mono text-white resize-none"
              />
            </div>
            <div className="flex justify-end gap-2 pt-1">
              <button
                type="button"
                onClick={() => setAddModalOpen(false)}
                className="px-4 py-2 rounded-full bg-white/[0.06] text-[13px] text-zinc-300 hover:bg-white/10 cursor-pointer"
              >
                Отмена
              </button>
              <button
                type="submit"
                disabled={busyAction === "addSub"}
                className="px-5 py-2 rounded-full optical-pill text-[13px] font-medium text-white hover:brightness-125 disabled:opacity-50 cursor-pointer"
              >
                {busyAction === "addSub" ? "Загрузка..." : "Добавить"}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* Spotlight Overlay */}
      {spotlightOpen && (
        <div
          onClick={() => setSpotlightOpen(false)}
          className="fixed inset-0 z-50 bg-black/65 backdrop-blur-md flex items-start justify-center pt-20 p-4"
        >
          <div
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-lg space-y-2.5"
          >
            <div className="optical-pill rounded-full px-4 py-3 flex items-center gap-3">
              <Search className="w-4 h-4 text-zinc-300" />
              <input
                autoFocus
                value={spotlightQuery}
                onChange={(e) => setSpotlightQuery(e.target.value)}
                placeholder="Найти сервер, настройку или действие..."
                className="flex-1 bg-transparent text-[14px] text-white outline-none placeholder:text-zinc-500"
              />
              <button
                type="button"
                onClick={() => setSpotlightOpen(false)}
                className="text-[11px] font-mono text-zinc-400 px-2 py-0.5 rounded bg-white/10 cursor-pointer"
              >
                ESC
              </button>
            </div>

            <div className="optical-glass rounded-[24px] p-2 max-h-80 overflow-y-auto divide-y divide-white/[0.05]">
              {spotlightItems.map((it) => (
                <button
                  key={it.id}
                  type="button"
                  onClick={() => {
                    setSpotlightOpen(false);
                    setSpotlightQuery("");
                    it.run();
                  }}
                  className="w-full px-3.5 py-2.5 rounded-[14px] flex items-center justify-between text-left hover:bg-white/[0.08] transition cursor-pointer"
                >
                  <div className="min-w-0">
                    <div className="text-[13.5px] text-white truncate">{it.label}</div>
                    {it.sub && <div className="text-[11px] font-mono text-zinc-500 truncate">{it.sub}</div>}
                  </div>
                  <span className="text-[11px] text-zinc-500 shrink-0 ml-3">{it.group}</span>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* Floating Toast */}
      {toast && (
        <div
          className={`fixed bottom-5 right-5 z-50 max-w-sm optical-pill rounded-full px-4 py-2.5 flex items-center gap-2.5 text-[12.5px] shadow-2xl border ${
            toast.kind === "error"
              ? "border-rose-400/40 text-rose-200"
              : toast.kind === "success"
              ? "border-emerald-400/40 text-emerald-200"
              : "border-white/25 text-zinc-100"
          }`}
        >
          {toast.kind === "error" ? (
            <ShieldAlert className="w-4 h-4 text-rose-400 shrink-0" />
          ) : (
            <Check className="w-4 h-4 text-emerald-400 shrink-0" />
          )}
          <span className="leading-snug">{toast.message}</span>
        </div>
      )}
    </div>
  );
}
