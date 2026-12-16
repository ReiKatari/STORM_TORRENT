(() => {
  "use strict";

  const THEMES = window.STORM_THEMES || [];
  const ACCENTS = window.STORM_ACCENTS || [];
  const FONTS = window.STORM_FONTS || [];
  const LANGS = window.STORM_LANGS || [];

  const EXTRA_TEXT = {
    ru: {
      sidebar_tags: "ТЕГИ",
      health_ram: "Память процесса",
      kpi_traffic: "Трафик сессии",
      detail_first_last: "Сначала первый и последний фрагмент",
      detail_limits: "Лимиты (КБ/с):",
      boost_trackers: "Ускорить трекерами",
      reannounce: "Переанонс",
      copy_hash: "Копировать хеш",
      rename: "Переименовать",
      set_category: "Назначить категорию",
      add_tag: "Добавить тег",
      create_category: "Создать категорию",
      add_file_source: "Файл .torrent",
      view_mode: "Режим списка",
      watch_dir: "Папка отслеживания (.torrent)",
      watch_enabled: "Автоматически добавлять .torrent из папки",
      watch_delete: "Удалять файл .torrent после добавления",
      fastresume: "Быстрое возобновление (Fastresume)",
      auto_boost: "Автоматически добавлять публичные трекеры для ускорения",
      extra_trackers: "Дополнительные трекеры (по одному в строке)",
      schedule_limits: "Расписание альтернативных лимитов скорости",
      schedule_from: "С (часы : минуты)",
      schedule_to: "До (часы : минуты)",
      queue_enable: "Включить очередь торрентов",
      seed_time_limit: "Лимит времени раздачи (мин)",
      max_peers: "Максимум пиров на торрент",
      enable_utp: "Включить протокол uTP (uTorrent Transport)",
      ipv4_only: "Только IPv4 соединения",
      disable_upload: "Отключить отдачу (только скачивание)",
      web_allow_lan: "Разрешить доступ из локальной сети (LAN)",
      web_bypass_local: "Пропускать авторизацию для localhost",
      web_pin: "Быстрый мобильный PIN-код",
      local_url: "Локальный адрес",
      lan_url: "Адрес в локальной сети (LAN)",
      open_btn: "Открыть",
      minerva_auto_sync: "Автоматическая синхронизация с STORM MINERVA",
      minerva_send_settings: "Отправить настройки в STORM MINERVA",
      minerva_open: "Открыть STORM MINERVA",
      long_paths_title: "Длинные пути Windows (MAX_PATH > 260 символов)",
      long_paths_desc: "Позволяет сохранять торренты с глубокой структурой папок без ошибок пути",
      long_paths_btn: "Снять ограничение 260 символов",
      firewall_title: "Брандмауэр Windows",
      firewall_desc: "Разрешить входящие и исходящие соединения BitTorrent и веб-удалённого доступа",
      firewall_btn: "Добавить исключения брандмауэра",
      assoc_title: "Ассоциации файлов (.torrent и magnet:)",
      assoc_desc: "Открывать ссылки magnet: и файлы .torrent в STORM TORRENT",
      assoc_btn: "Зарегистрировать ассоциации",
      check_updates_auto: "Проверять обновления автоматически",
      check_updates_btn: "Проверить обновления",
      update_available: "Доступно обновление",
      up_to_date: "Установлена актуальная версия",
      status_enabled: "Включено",
      status_disabled: "Выключено",
      status_registered: "Настроено",
      status_not_registered: "Не настроено",
      stream_btn: "Поток",
      no_tags: "Нет тегов",
      no_categories: "Нет категорий",
      no_trackers: "Трекеры отсутствуют",
      no_peers: "Подключённых пиров пока нет",
      files_count: "файлов",
      days: ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"],
      dl_limit_label: "Лимит загрузки",
      ul_limit_label: "Лимит отдачи",
      private_torrent: "Приватная раздача",
      yes: "Да",
      no: "Нет"
    },
    en: {
      sidebar_tags: "TAGS",
      health_ram: "Process Memory",
      kpi_traffic: "Session Traffic",
      detail_first_last: "First and last piece first",
      detail_limits: "Limits (KiB/s):",
      boost_trackers: "Boost Trackers",
      reannounce: "Reannounce",
      copy_hash: "Copy Hash",
      rename: "Rename",
      set_category: "Set Category",
      add_tag: "Add Tag",
      create_category: "Create Category",
      add_file_source: "Torrent File",
      view_mode: "List View Mode",
      watch_dir: "Watch Folder (.torrent)",
      watch_enabled: "Automatically add .torrent files from folder",
      watch_delete: "Delete .torrent file after adding",
      fastresume: "Fastresume state persistence",
      auto_boost: "Automatically append public trackers on add",
      extra_trackers: "Extra Trackers (one per line)",
      schedule_limits: "Alternative Speed Limits Schedule",
      schedule_from: "From (hours : minutes)",
      schedule_to: "To (hours : minutes)",
      queue_enable: "Enable torrent queueing",
      seed_time_limit: "Seed Time Limit (minutes)",
      max_peers: "Maximum peers per torrent",
      enable_utp: "Enable uTP protocol (uTorrent Transport)",
      ipv4_only: "IPv4 connections only",
      disable_upload: "Disable upload (download only)",
      web_allow_lan: "Allow LAN access",
      web_bypass_local: "Bypass authentication for localhost",
      web_pin: "Quick Mobile PIN",
      local_url: "Local Address",
      lan_url: "LAN Address",
      open_btn: "Open",
      minerva_auto_sync: "Automatically sync with STORM MINERVA",
      minerva_send_settings: "Send settings to STORM MINERVA",
      minerva_open: "Open STORM MINERVA",
      long_paths_title: "Windows Long Paths (MAX_PATH > 260 chars)",
      long_paths_desc: "Allows saving torrents with deeply nested folders without path errors",
      long_paths_btn: "Remove 260-char MAX_PATH Limit",
      firewall_title: "Windows Firewall",
      firewall_desc: "Allow inbound and outbound BitTorrent and Web Remote traffic",
      firewall_btn: "Add Firewall Exclusions",
      assoc_title: "File Associations (.torrent and magnet:)",
      assoc_desc: "Open magnet: links and .torrent files with STORM TORRENT",
      assoc_btn: "Register Associations",
      check_updates_auto: "Check for updates automatically",
      check_updates_btn: "Check for Updates",
      update_available: "Update available",
      up_to_date: "Up to date",
      status_enabled: "Enabled",
      status_disabled: "Disabled",
      status_registered: "Configured",
      status_not_registered: "Not Configured",
      stream_btn: "Stream",
      no_tags: "No tags",
      no_categories: "No categories",
      no_trackers: "No trackers",
      no_peers: "No connected peers yet",
      files_count: "files",
      days: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
      dl_limit_label: "DL Limit",
      ul_limit_label: "UL Limit",
      private_torrent: "Private Torrent",
      yes: "Yes",
      no: "No"
    }
  };

  let appState = null;
  let uiReadySent = false;
  let currentDetail = null;
  let selectedHash = null;
  let selectedHashes = new Set();
  let activeFilter = "all";
  let activeCategory = "";
  let activeTag = "";
  let searchQuery = "";
  let activeDetailTab = "general";
  let activeSettingsTab = "appearance";
  let activeAddTab = "magnet";
  let pendingInspectPreview = null;
  let pendingTorrentBase64 = null;
  let pendingDeleteHashes = [];
  let contextTargetHash = null;
  let dragEnterDepth = 0;

  // Per-torrent speed ring buffer for the drawer Graph tab
  const torrentSpeedHistory = new Map();

  // Render signatures to avoid clobbering DOM on identical updates
  let lastRenderedOrderKey = "";
  let lastRenderedViewMode = "";
  let lastDetailFilesKey = "";
  let lastDetailTrackersKey = "";
  let lastDetailPeersKey = "";
  let lastLogsKey = "";
  let lastQrSvg = "";

  // Storm Canvas animation state (runs ONLY when theme === "storm")
  let stormRafId = null;
  let stormParticles = [];
  let stormTime = 0;

  function currentLang() {
    return (appState && appState.settings && appState.settings.language) || window.STORM_CURRENT_LANG || "ru";
  }

  function tr(key) {
    if (typeof window.STORM_TR === "function") {
      const val = window.STORM_TR(key, currentLang());
      if (val && val !== key) return val;
    }
    const dict = (window.STORM_I18N && (window.STORM_I18N[currentLang()] || window.STORM_I18N.en)) || {};
    return dict[key] || (window.STORM_I18N && window.STORM_I18N.en && window.STORM_I18N.en[key]) || key;
  }

  function trEx(key) {
    const lang = currentLang();
    const bucket = lang === "ru" ? EXTRA_TEXT.ru : EXTRA_TEXT.en;
    return bucket[key] || EXTRA_TEXT.en[key] || key;
  }

  function sendIpc(cmd, payload = {}) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify({ cmd, payload }));
    }
  }

  function escapeHtml(str) {
    return String(str == null ? "" : str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function hexToRgbTuple(hex) {
    const s = String(hex || "#8B5CF6").replace("#", "").trim();
    if (s.length !== 6) return "139, 92, 246";
    const r = parseInt(s.slice(0, 2), 16);
    const g = parseInt(s.slice(2, 4), 16);
    const b = parseInt(s.slice(4, 6), 16);
    if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) return "139, 92, 246";
    return `${r}, ${g}, ${b}`;
  }

  function formatBytes(bytes) {
    const b = Math.max(0, Number(bytes) || 0);
    if (b < 1024) return `${Math.round(b)} ${tr("unit_bytes")}`;
    const units = [tr("unit_kb"), tr("unit_mb"), tr("unit_gb"), tr("unit_tb")];
    let val = b / 1024;
    let idx = 0;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx += 1;
    }
    const digits = val >= 100 ? 0 : val >= 10 ? 1 : 2;
    return `${val.toFixed(digits)} ${units[idx]}`;
  }

  function formatSpeed(bps) {
    const b = Math.max(0, Number(bps) || 0);
    if (b < 1024) return `${Math.round(b)} ${tr("unit_bps")}`;
    const units = [tr("unit_kbps"), tr("unit_mbps"), tr("unit_gbps")];
    let val = b / 1024;
    let idx = 0;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx += 1;
    }
    const digits = val >= 100 ? 0 : val >= 10 ? 1 : 2;
    return `${val.toFixed(digits)} ${units[idx]}`;
  }

  function formatEta(secs) {
    if (secs == null || !Number.isFinite(secs) || secs < 0) return tr("eta_infinity");
    const s = Math.floor(secs);
    if (s >= 86400 * 30) return tr("eta_infinity");
    const d = Math.floor(s / 86400);
    const h = Math.floor((s % 86400) / 3600);
    const m = Math.floor((s % 3600) / 60);
    const rem = s % 60;
    const isRu = currentLang() === "ru";
    const uD = isRu ? "д" : "d";
    const uH = isRu ? "ч" : "h";
    const uM = isRu ? "м" : "m";
    const uS = isRu ? "с" : "s";
    if (d > 0) return `${d}${uD} ${h}${uH}`;
    if (h > 0) return `${h}${uH} ${m}${uM}`;
    if (m > 0) return `${m}${uM} ${rem}${uS}`;
    return `${rem}${uS}`;
  }

  function formatTime(unixSecs) {
    if (!unixSecs) return "-";
    const d = new Date(unixSecs * 1000);
    if (Number.isNaN(d.getTime())) return "-";
    return d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  }

  function formatDateTime(unixSecs) {
    if (!unixSecs) return "-";
    const d = new Date(unixSecs * 1000);
    if (Number.isNaN(d.getTime())) return "-";
    return d.toLocaleString();
  }

  function classifyState(t) {
    const raw = String(t.state || "").toLowerCase();
    if (raw === "error") return "error";
    if (raw === "checking") return "checking";
    if (raw === "metadl" || raw === "metadata") return "metadata";
    if (raw === "queueddl" || raw === "queued") return "queued";
    if (raw === "pausedup" && t.progress >= 0.9999) return "completed";
    if (raw === "pauseddl" || raw === "pausedup" || raw === "paused") return "paused";
    if (raw === "uploading" || raw === "stalledup" || raw === "seeding") return "seeding";
    if (raw === "downloading" || raw === "stalleddl") return "downloading";
    return t.progress >= 0.9999 ? "completed" : "downloading";
  }

  function stateLabel(bucket) {
    const map = {
      downloading: tr("state_downloading"),
      seeding: tr("state_seeding"),
      completed: tr("state_completed"),
      paused: tr("state_paused"),
      checking: tr("state_checking"),
      queued: tr("state_queued"),
      metadata: tr("state_metadata"),
      error: tr("state_error")
    };
    return map[bucket] || bucket;
  }

  function isTorrentPaused(t) {
    const raw = String(t.state || "").toLowerCase();
    return raw.startsWith("paused") || raw === "queueddl";
  }

  function matchesFilter(t, filterName) {
    const bucket = classifyState(t);
    if (filterName === "all") return true;
    if (filterName === "downloading") return bucket === "downloading" || bucket === "metadata" || bucket === "checking";
    if (filterName === "seeding") return bucket === "seeding";
    if (filterName === "completed") return t.progress >= 0.9999 || bucket === "completed" || bucket === "seeding";
    if (filterName === "paused") return bucket === "paused" || bucket === "queued";
    if (filterName === "active") return t.dl_speed_bps > 0 || t.up_speed_bps > 0;
    if (filterName === "error") return bucket === "error" || !!t.error;
    return true;
  }

  function getFilteredTorrents() {
    const list = (appState && appState.torrents) || [];
    const q = searchQuery.trim().toLowerCase();
    const filtered = list.filter((t) => {
      if (!matchesFilter(t, activeFilter)) return false;
      if (activeCategory && t.category !== activeCategory) return false;
      if (activeTag && !(t.tags || []).includes(activeTag)) return false;
      if (q) {
        const hay = `${t.name} ${t.hash} ${t.category} ${(t.tags || []).join(" ")}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const settings = (appState && appState.settings) || {};
    const sortBy = settings.sort_by || "added";
    const desc = settings.sort_desc !== false;
    const dir = desc ? -1 : 1;

    return filtered.slice().sort((a, b) => {
      let cmp = 0;
      switch (sortBy) {
        case "name":
          cmp = String(a.name || "").localeCompare(String(b.name || ""));
          break;
        case "progress":
          cmp = (a.progress || 0) - (b.progress || 0);
          break;
        case "dl_speed":
          cmp = (a.dl_speed_bps || 0) - (b.dl_speed_bps || 0);
          break;
        case "ul_speed":
          cmp = (a.up_speed_bps || 0) - (b.up_speed_bps || 0);
          break;
        case "size":
          cmp = (a.size_bytes || 0) - (b.size_bytes || 0);
          break;
        case "ratio":
          cmp = (a.ratio || 0) - (b.ratio || 0);
          break;
        default:
          cmp = (a.added_on || 0) - (b.added_on || 0);
          break;
      }
      if (cmp !== 0) return cmp * dir;
      return String(a.hash || "").localeCompare(String(b.hash || ""));
    });
  }

  function copyToClipboard(text) {
    const val = String(text || "");
    if (!val) return;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(val).catch(() => {});
    }
    sendIpc("copy_text", { text: val });
    window.__stormToast("success", tr("toast_copied"));
  }

  // =========================================================================
  // Procedural Storm Canvas (runs ONLY when theme === "storm")
  // =========================================================================

  function stopStormCanvas() {
    if (stormRafId !== null) {
      cancelAnimationFrame(stormRafId);
      stormRafId = null;
    }
    const canvas = document.getElementById("storm-canvas");
    if (canvas) {
      const ctx = canvas.getContext("2d");
      if (ctx) ctx.clearRect(0, 0, canvas.width, canvas.height);
    }
  }

  function ensureStormParticles(w, h) {
    if (stormParticles.length > 0) return;
    for (let i = 0; i < 42; i += 1) {
      stormParticles.push({
        x: Math.random() * w,
        y: Math.random() * h,
        vx: 0.25 + Math.random() * 0.55,
        vy: 0.35 + Math.random() * 0.85,
        r: 1 + Math.random() * 2.2,
        alpha: 0.14 + Math.random() * 0.34
      });
    }
  }

  function startStormCanvas() {
    if (stormRafId !== null) return;
    const canvas = document.getElementById("storm-canvas");
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const tick = () => {
      if (!document.body.classList.contains("theme-storm")) {
        stopStormCanvas();
        return;
      }
      const w = window.innerWidth || 1280;
      const h = window.innerHeight || 720;
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      ensureStormParticles(w, h);
      stormTime += 0.012;

      ctx.clearRect(0, 0, w, h);

      // Subtle aurora wave bands
      for (let b = 0; b < 2; b += 1) {
        const yBase = h * (0.28 + b * 0.32);
        const grad = ctx.createLinearGradient(0, yBase - 120, w, yBase + 120);
        grad.addColorStop(0, "rgba(56, 189, 248, 0.03)");
        grad.addColorStop(0.5, b === 0 ? "rgba(139, 92, 246, 0.09)" : "rgba(16, 185, 129, 0.06)");
        grad.addColorStop(1, "rgba(56, 189, 248, 0.02)");
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.moveTo(0, h);
        for (let x = 0; x <= w; x += 64) {
          const y = yBase + Math.sin(x * 0.004 + stormTime + b * 1.8) * 34 + Math.cos(x * 0.009 - stormTime * 0.7) * 16;
          ctx.lineTo(x, y);
        }
        ctx.lineTo(w, h);
        ctx.closePath();
        ctx.fill();
      }

      // Drifting electric particles
      for (let i = 0; i < stormParticles.length; i += 1) {
        const p = stormParticles[i];
        p.x += p.vx;
        p.y += p.vy;
        if (p.x > w + 10) p.x = -10;
        if (p.y > h + 10) {
          p.y = -10;
          p.x = Math.random() * w;
        }
        ctx.fillStyle = `rgba(147, 197, 253, ${p.alpha.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        ctx.fill();
      }

      stormRafId = requestAnimationFrame(tick);
    };

    stormRafId = requestAnimationFrame(tick);
  }

  // =========================================================================
  // Smooth 60fps Canvas Spline Charts & Piece Map
  // =========================================================================

  function drawSplineChart(canvas, samples, dlColor, ulColor) {
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 10 || rect.height < 10) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.round(rect.width * dpr);
    const h = Math.round(rect.height * dpr);
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }

    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.save();
    ctx.scale(dpr, dpr);

    const cw = rect.width;
    const ch = rect.height;
    ctx.clearRect(0, 0, cw, ch);

    const data = samples && samples.length > 1
      ? samples
      : [{ dl_bps: 0, up_bps: 0 }, { dl_bps: 0, up_bps: 0 }];

    let maxRate = 1024;
    for (let i = 0; i < data.length; i += 1) {
      if (data[i].dl_bps > maxRate) maxRate = data[i].dl_bps;
      if (data[i].up_bps > maxRate) maxRate = data[i].up_bps;
    }
    maxRate = maxRate * 1.15;

    const padTop = 10;
    const padBottom = 8;
    const padLeft = 4;
    const padRight = 64;
    const plotW = Math.max(20, cw - padLeft - padRight);
    const plotH = Math.max(20, ch - padTop - padBottom);

    const isLight = document.body.classList.contains("theme-day");
    const gridColor = isLight ? "rgba(15, 23, 42, 0.08)" : "rgba(255, 255, 255, 0.07)";
    const labelColor = isLight ? "#5a647a" : "#9cb0db";

    ctx.strokeStyle = gridColor;
    ctx.lineWidth = 1;
    ctx.font = '600 10px "Inter", "Segoe UI", sans-serif';
    ctx.fillStyle = labelColor;
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";

    const lines = 3;
    for (let g = 0; g <= lines; g += 1) {
      const y = padTop + (plotH * g) / lines;
      ctx.beginPath();
      ctx.moveTo(padLeft, y);
      ctx.lineTo(padLeft + plotW, y);
      ctx.stroke();
      const rateAtLine = maxRate * (1 - g / lines);
      ctx.fillText(formatSpeed(rateAtLine), cw - 4, y);
    }

    const drawSeries = (getter, strokeHex, fillRgbaTop, fillRgbaBottom) => {
      const pts = [];
      const count = data.length;
      for (let i = 0; i < count; i += 1) {
        const x = padLeft + (plotW * i) / Math.max(1, count - 1);
        const norm = Math.min(1, Math.max(0, getter(data[i]) / maxRate));
        const y = padTop + plotH * (1 - norm);
        pts.push({ x, y });
      }

      const grad = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
      grad.addColorStop(0, fillRgbaTop);
      grad.addColorStop(1, fillRgbaBottom);

      ctx.beginPath();
      ctx.moveTo(pts[0].x, pts[0].y);
      for (let i = 0; i < pts.length - 1; i += 1) {
        const xc = (pts[i].x + pts[i + 1].x) / 2;
        const yc = (pts[i].y + pts[i + 1].y) / 2;
        ctx.quadraticCurveTo(pts[i].x, pts[i].y, xc, yc);
      }
      ctx.lineTo(pts[pts.length - 1].x, pts[pts.length - 1].y);

      ctx.strokeStyle = strokeHex;
      ctx.lineWidth = 2;
      ctx.stroke();

      ctx.lineTo(pts[pts.length - 1].x, padTop + plotH);
      ctx.lineTo(pts[0].x, padTop + plotH);
      ctx.closePath();
      ctx.fillStyle = grad;
      ctx.fill();
    };

    drawSeries((s) => s.up_bps || 0, ulColor, "rgba(16, 185, 129, 0.25)", "rgba(16, 185, 129, 0.01)");
    drawSeries((s) => s.dl_bps || 0, dlColor, "rgba(56, 189, 248, 0.30)", "rgba(56, 189, 248, 0.02)");

    ctx.restore();
  }

  function drawPieceMap(canvas, pieceStates) {
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 10 || rect.height < 4) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.round(rect.width * dpr);
    const h = Math.round(rect.height * dpr);
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }

    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.save();
    ctx.scale(dpr, dpr);
    const cw = rect.width;
    const ch = rect.height;
    ctx.clearRect(0, 0, cw, ch);

    const states = Array.isArray(pieceStates) && pieceStates.length > 0 ? pieceStates : [];
    const total = states.length;
    if (total === 0) {
      ctx.restore();
      return;
    }

    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#8b5cf6";
    const isLight = document.body.classList.contains("theme-day");
    const emptyColor = isLight ? "rgba(15, 23, 42, 0.12)" : "rgba(255, 255, 255, 0.08)";
    const segW = cw / total;
    const gap = segW > 3 ? 1 : 0;

    for (let i = 0; i < total; i += 1) {
      const val = states[i];
      ctx.fillStyle = val === 2 ? "#10b981" : val === 1 ? "#f59e0b" : emptyColor;
      if (val === 2 && total <= 160 && i % 8 === 0) {
        ctx.fillStyle = accent;
      }
      const x = i * segW;
      const bw = Math.max(1, segW - gap);
      ctx.fillRect(x, 0, bw, ch);
    }
    ctx.restore();
  }

  // =========================================================================
  // Appearance & Translations
  // =========================================================================

  function applyAppearance(settings) {
    if (!settings) return;
    const theme = settings.theme || "midnight";
    const compact = !!settings.compact_mode;
    document.body.className = `theme-${theme}${compact ? " compact-mode" : ""}`;

    const accent = settings.accent || "#8B5CF6";
    document.documentElement.style.setProperty("--accent", accent);
    document.documentElement.style.setProperty("--accent-rgb", hexToRgbTuple(accent));

    const fontEntry = FONTS.find((f) => f.id === settings.font) || FONTS[0];
    if (fontEntry) {
      document.documentElement.style.setProperty("--font-family", fontEntry.family);
    }

    const rawScale = settings.ui_scale || "auto";
    const scaleVal = rawScale === "auto" ? 1 : (parseInt(rawScale, 10) || 100) / 100;
    document.documentElement.style.setProperty("--ui-scale", String(scaleVal));

    window.STORM_CURRENT_LANG = settings.language || "ru";
    document.documentElement.lang = window.STORM_CURRENT_LANG;

    document.getElementById("btnCompact").classList.toggle("active", compact);

    if (theme === "storm") {
      startStormCanvas();
    } else {
      stopStormCanvas();
    }
  }

  function translateStaticUi() {
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (k) el.textContent = tr(k);
    });

    document.getElementById("searchInput").placeholder = tr("search_placeholder");
    document.getElementById("addTags").placeholder = tr("add_tags_placeholder");
    document.getElementById("addMagnetInput").placeholder = tr("add_magnet_placeholder");

    document.getElementById("btnTitleAltSpeed").title = tr("speed_limit_toggle");
    document.getElementById("btnTitleAdd").title = tr("add_torrent");
    document.getElementById("btnCompact").title = tr("tip_compact");
    document.getElementById("btnSettings").title = tr("tip_settings");
    document.getElementById("btnWinMin").title = tr("tip_min");
    document.getElementById("btnWinMax").title = tr("tip_max");
    document.getElementById("btnWinClose").title = tr("tip_close");

    // Extra bilingual labels
    const map = [
      ["lblSidebarTags", "sidebar_tags"],
      ["lblHealthRam", "health_ram"],
      ["lblKpiTraffic", "kpi_traffic"],
      ["lblDetailFirstLast", "detail_first_last"],
      ["lblDetailLimits", "detail_limits"],
      ["lblBoostTrackers", "boost_trackers"],
      ["lblReannounce", "reannounce"],
      ["ctxCopyHash", "copy_hash"],
      ["ctxRename", "rename"],
      ["ctxSetCategory", "set_category"],
      ["ctxAddTag", "add_tag"],
      ["ctxBoostTrackers", "boost_trackers"],
      ["lblCategoryModalTitle", "create_category"],
      ["lblAddFileSource", "add_file_source"],
      ["lblAddFirstLast", "detail_first_last"],
      ["lblSetViewMode", "view_mode"],
      ["lblSetWatchDir", "watch_dir"],
      ["lblWatchEnabled", "watch_enabled"],
      ["lblWatchDelete", "watch_delete"],
      ["lblFastresume", "fastresume"],
      ["lblFirstLastDefault", "detail_first_last"],
      ["lblAutoBoost", "auto_boost"],
      ["lblExtraTrackers", "extra_trackers"],
      ["lblScheduleEnabled", "schedule_limits"],
      ["lblScheduleFrom", "schedule_from"],
      ["lblScheduleTo", "schedule_to"],
      ["lblQueueEnabled", "queue_enable"],
      ["lblSeedTimeLimit", "seed_time_limit"],
      ["lblMaxPeers", "max_peers"],
      ["lblSetUtp", "enable_utp"],
      ["lblSetIpv4Only", "ipv4_only"],
      ["lblSetDisableUpload", "disable_upload"],
      ["lblWebAllowLan", "web_allow_lan"],
      ["lblWebBypassLocal", "web_bypass_local"],
      ["lblWebPin", "web_pin"],
      ["lblLocalWebUrl", "local_url"],
      ["lblLanWebUrl", "lan_url"],
      ["btnOpenLocalUrl", "open_btn"],
      ["btnOpenLanUrl", "open_btn"],
      ["lblMinervaAutoSync", "minerva_auto_sync"],
      ["lblMinervaSendSettings", "minerva_send_settings"],
      ["lblMinervaOpen", "minerva_open"],
      ["lblLongPathsTitle", "long_paths_title"],
      ["lblLongPathsDesc", "long_paths_desc"],
      ["btnEnableLongPaths", "long_paths_btn"],
      ["lblFirewallTitle", "firewall_title"],
      ["lblFirewallDesc", "firewall_desc"],
      ["btnAddFirewall", "firewall_btn"],
      ["lblAssocTitle", "assoc_title"],
      ["lblAssocDesc", "assoc_desc"],
      ["btnRegisterAssoc", "assoc_btn"],
      ["lblCheckUpdates", "check_updates_auto"],
      ["btnCheckUpdates", "check_updates_btn"]
    ];
    for (let i = 0; i < map.length; i += 1) {
      const el = document.getElementById(map[i][0]);
      if (el) el.textContent = trEx(map[i][1]);
    }
  }

  function updateSettingsPatch(patch) {
    if (!appState || !appState.settings) return;
    const merged = Object.assign({}, appState.settings, patch);
    appState.settings = merged;
    applyAppearance(merged);
    translateStaticUi();
    sendIpc("update_settings", merged);
    renderAll();
  }

  // =========================================================================
  // Rendering: Titlebar, Sidebar, KPIs, Charts, Torrent List/Table
  // =========================================================================

  function renderHeaderAndKpis() {
    if (!appState) return;
    const ver = appState.version || "1.0.1";
    document.getElementById("titleText").textContent = `STORM TORRENT ${ver}`;

    const dl = appState.total_dl_bps || 0;
    const ul = appState.total_up_bps || 0;
    const dht = appState.dht_nodes || 0;
    document.getElementById("titleLiveStats").textContent =
      `↓ ${formatSpeed(dl)} | ↑ ${formatSpeed(ul)} | DHT ${dht}`;

    const iconSrc = appState.app_icon_data_uri || "/icon.png";
    const tIcon = document.getElementById("titleIcon");
    const bIcon = document.getElementById("bodyIcon");
    if (tIcon && tIcon.getAttribute("src") !== iconSrc && appState.app_icon_data_uri) {
      tIcon.src = iconSrc;
    }
    if (bIcon && bIcon.getAttribute("src") !== iconSrc && appState.app_icon_data_uri) {
      bIcon.src = iconSrc;
    }

    const upd = appState.update_info;
    const updPill = document.getElementById("btnUpdatePill");
    if (upd && upd.update_available && upd.latest_version) {
      updPill.classList.remove("hidden");
      document.getElementById("updatePillText").textContent =
        `${trEx("update_available")}: ${upd.latest_version}`;
    } else {
      updPill.classList.add("hidden");
    }

    const altOn = !!(appState.settings && appState.settings.alt_speed_enabled);
    const altBtn = document.getElementById("btnTitleAltSpeed");
    altBtn.classList.toggle("active", altOn);
    altBtn.title = altOn ? tr("alt_speed_on") : tr("alt_speed_off");

    const torrents = appState.torrents || [];
    let activeCount = 0;
    let peersSum = 0;
    for (let i = 0; i < torrents.length; i += 1) {
      if (torrents[i].dl_speed_bps > 0 || torrents[i].up_speed_bps > 0) activeCount += 1;
      peersSum += (torrents[i].peers_connected || 0) + (torrents[i].seeds_connected || 0);
    }

    document.getElementById("kpiDlSpeed").textContent = formatSpeed(dl);
    document.getElementById("kpiUlSpeed").textContent = formatSpeed(ul);
    const s = appState.settings || {};
    const effDlLim = s.alt_speed_enabled ? s.alt_dl_limit_kib : s.dl_limit_kib;
    const effUlLim = s.alt_speed_enabled ? s.alt_up_limit_kib : s.up_limit_kib;
    document.getElementById("kpiDlSub").textContent = effDlLim > 0 ? `${trEx("dl_limit_label")}: ${effDlLim} ${tr("unit_kbps")}` : tr("unlimited_hint");
    document.getElementById("kpiUlSub").textContent = effUlLim > 0 ? `${trEx("ul_limit_label")}: ${effUlLim} ${tr("unit_kbps")}` : tr("unlimited_hint");

    document.getElementById("kpiActiveTorrents").textContent = `${activeCount} / ${torrents.length}`;
    document.getElementById("kpiPeersSub").textContent = `${tr("kpi_peers_connected")}: ${peersSum}`;

    const sesDl = appState.session_downloaded_bytes || 0;
    const sesUl = appState.session_uploaded_bytes || 0;
    const sesRatio = sesDl > 0 ? (sesUl / sesDl).toFixed(2) : "0.00";
    document.getElementById("kpiSessionTraffic").textContent = `${formatBytes(sesDl)} / ${formatBytes(sesUl)}`;
    document.getElementById("kpiSessionRatio").textContent = `${tr("kpi_session_ratio")}: ${sesRatio}`;

    document.getElementById("chartDlLive").textContent = formatSpeed(dl);
    document.getElementById("chartUlLive").textContent = formatSpeed(ul);

    // Graph visibility & collapse
    const showGraph = s.show_speed_graph !== false;
    const chartCard = document.getElementById("speedChartCard");
    chartCard.classList.toggle("hidden", !showGraph);
    document.getElementById("btnToggleGraph").classList.toggle("active", showGraph);
    if (showGraph && !chartCard.classList.contains("collapsed")) {
      drawSplineChart(
        document.getElementById("speedChart"),
        appState.speed_history || [],
        "#38bdf8",
        "#10b981"
      );
    }
  }

  function renderSidebar() {
    if (!appState) return;
    const torrents = appState.torrents || [];

    const counts = { all: torrents.length, downloading: 0, seeding: 0, completed: 0, paused: 0, active: 0, error: 0 };
    const catCounts = {};
    const tagCounts = {};

    for (let i = 0; i < torrents.length; i += 1) {
      const t = torrents[i];
      if (matchesFilter(t, "downloading")) counts.downloading += 1;
      if (matchesFilter(t, "seeding")) counts.seeding += 1;
      if (matchesFilter(t, "completed")) counts.completed += 1;
      if (matchesFilter(t, "paused")) counts.paused += 1;
      if (matchesFilter(t, "active")) counts.active += 1;
      if (matchesFilter(t, "error")) counts.error += 1;

      if (t.category) {
        catCounts[t.category] = (catCounts[t.category] || 0) + 1;
      }
      const tTags = t.tags || [];
      for (let j = 0; j < tTags.length; j += 1) {
        tagCounts[tTags[j]] = (tagCounts[tTags[j]] || 0) + 1;
      }
    }

    document.getElementById("badgeAll").textContent = String(counts.all);
    document.getElementById("badgeDownloading").textContent = String(counts.downloading);
    document.getElementById("badgeSeeding").textContent = String(counts.seeding);
    document.getElementById("badgeCompleted").textContent = String(counts.completed);
    document.getElementById("badgePaused").textContent = String(counts.paused);
    document.getElementById("badgeActive").textContent = String(counts.active);
    document.getElementById("badgeError").textContent = String(counts.error);

    document.querySelectorAll("#statusFilterNav .nav-pill").forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-filter") === activeFilter);
    });

    // Categories
    const cats = appState.categories || [];
    const catEl = document.getElementById("sidebarCategories");
    if (cats.length === 0) {
      catEl.innerHTML = `<div class="card-sub" style="padding:2px 6px;">${escapeHtml(trEx("no_categories"))}</div>`;
    } else {
      catEl.innerHTML = cats
        .map((c) => {
          const isAct = activeCategory === c.name;
          const cnt = catCounts[c.name] || 0;
          return `
            <div class="cat-item-wrap">
              <button class="nav-pill ${isAct ? "active" : ""}" data-select-cat="${escapeHtml(c.name)}" type="button" title="${escapeHtml(c.save_path || "")}">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                  <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>
                </svg>
                <span class="cat-item-name">${escapeHtml(c.name)}</span>
                <span class="nav-badge">${cnt}</span>
              </button>
              <button class="btn-icon-sm danger" data-delete-cat="${escapeHtml(c.name)}" type="button" title="${escapeHtml(tr("btn_delete"))}">
                <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M4 4l8 8M12 4l-8 8"/></svg>
              </button>
            </div>`;
        })
        .join("");
    }

    // Tags
    const allTags = Array.from(new Set([...(appState.tags || []), ...Object.keys(tagCounts)])).sort();
    const tagEl = document.getElementById("sidebarTags");
    if (allTags.length === 0) {
      tagEl.innerHTML = `<div class="card-sub" style="padding:2px 6px;">${escapeHtml(trEx("no_tags"))}</div>`;
    } else {
      tagEl.innerHTML = allTags
        .map((tag) => {
          const isAct = activeTag === tag;
          const cnt = tagCounts[tag] || 0;
          return `<button class="tag-chip ${isAct ? "active" : ""}" data-select-tag="${escapeHtml(tag)}" type="button">${escapeHtml(tag)} (${cnt})</button>`;
        })
        .join("");
    }

    // Engine Health & MINERVA footer
    const sys = appState.system || {};
    document.getElementById("healthRam").textContent = formatBytes(sys.process_memory_bytes || 0);
    document.getElementById("healthDht").textContent = String(appState.dht_nodes || 0);
    let activePeers = 0;
    for (let i = 0; i < torrents.length; i += 1) {
      activePeers += torrents[i].peers_connected || 0;
    }
    document.getElementById("healthPeers").textContent = String(activePeers);
    document.getElementById("healthDiskFree").textContent = formatBytes(sys.disk_free_bytes || 0);

    const minerva = appState.minerva || {};
    document.getElementById("sidebarMinervaDot").classList.toggle("online", !!minerva.connected);
    document.getElementById("sidebarMinervaState").textContent = minerva.connected
      ? tr("minerva_status_online")
      : tr("minerva_status_offline");
  }

  function renderToolbarState() {
    const s = (appState && appState.settings) || {};
    const sortSel = document.getElementById("sortSelect");
    if (sortSel && sortSel.value !== (s.sort_by || "added")) {
      sortSel.value = s.sort_by || "added";
    }
    const sortDirSvg = document.getElementById("sortDirIcon");
    if (sortDirSvg) {
      sortDirSvg.style.transform = s.sort_desc === false ? "rotate(180deg)" : "rotate(0deg)";
    }

    const mode = s.view_mode || "cards";
    document.getElementById("btnViewCards").classList.toggle("active", mode === "cards");
    document.getElementById("btnViewTable").classList.toggle("active", mode === "table");

    const hasSel = selectedHashes.size > 0;
    document.getElementById("btnToolbarStart").disabled = !hasSel;
    document.getElementById("btnToolbarPause").disabled = !hasSel;
    document.getElementById("btnToolbarForceStart").disabled = !hasSel;
    document.getElementById("btnToolbarRecheck").disabled = !hasSel;
    document.getElementById("btnToolbarDelete").disabled = !hasSel;
  }

  function cardInnerHtml(t) {
    const bucket = classifyState(t);
    const pct = Math.min(100, Math.max(0, (t.progress || 0) * 100));
    const paused = isTorrentPaused(t);
    const tagsHtml = (t.tags || [])
      .slice(0, 4)
      .map((tag) => `<span class="mini-chip">${escapeHtml(tag)}</span>`)
      .join("");
    const catHtml = t.category ? `<span class="mini-chip">${escapeHtml(t.category)}</span>` : "";

    return `
      <div class="torrent-card-top">
        <div class="torrent-title-group">
          <div class="torrent-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
              <polyline points="7 10 12 15 17 10"/>
              <line x1="12" y1="15" x2="12" y2="3"/>
            </svg>
          </div>
          <div class="torrent-name-wrap">
            <div class="torrent-name" title="${escapeHtml(t.name)}">${escapeHtml(t.name)}</div>
            <div class="torrent-subline">
              <span>${escapeHtml(formatBytes(t.downloaded_bytes))} / ${escapeHtml(formatBytes(t.size_bytes))}</span>
              <span class="torrent-tags-inline">${catHtml}${tagsHtml}</span>
            </div>
          </div>
        </div>
        <div class="torrent-actions">
          <span class="state-badge ${bucket}">${escapeHtml(stateLabel(bucket))}</span>
          <button class="btn-icon-sm" data-card-act="${paused ? "resume" : "pause"}" data-hash="${escapeHtml(t.hash)}" type="button" title="${escapeHtml(paused ? tr("resume_torrent") : tr("pause_torrent"))}">
            ${paused
              ? `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><polygon points="6 4 20 12 6 20 6 4"/></svg>`
              : `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/></svg>`
            }
          </button>
          <button class="btn-icon-sm" data-card-act="open_folder" data-hash="${escapeHtml(t.hash)}" type="button" title="${escapeHtml(tr("open_folder"))}">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
          </button>
          <button class="btn-icon-sm danger" data-card-act="delete" data-hash="${escapeHtml(t.hash)}" type="button" title="${escapeHtml(tr("remove_torrent"))}">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>
          </button>
        </div>
      </div>

      <div class="torrent-progress-row">
        <div class="torrent-progress-track">
          <div class="torrent-progress-fill ${bucket}" style="width:${pct.toFixed(1)}%;"></div>
        </div>
        <span class="torrent-pct-label">${pct.toFixed(1)}%</span>
      </div>

      <div class="torrent-meta-grid">
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_download_speed"))}</span>
          <span class="torrent-meta-val">${escapeHtml(formatSpeed(t.dl_speed_bps))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_upload_speed"))}</span>
          <span class="torrent-meta-val">${escapeHtml(formatSpeed(t.up_speed_bps))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_eta"))}</span>
          <span class="torrent-meta-val">${escapeHtml(t.progress >= 0.9999 ? tr("state_completed") : formatEta(t.eta_secs))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_peers"))}</span>
          <span class="torrent-meta-val">${t.peers_connected || 0} (${t.peers_total || 0}) / ${t.seeds_connected || 0} (${t.seeds_total || 0})</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_ratio"))}</span>
          <span class="torrent-meta-val">${(t.ratio || 0).toFixed(2)}</span>
        </div>
      </div>`;
  }

  function tableRowInnerHtml(t) {
    const bucket = classifyState(t);
    const pct = Math.min(100, Math.max(0, (t.progress || 0) * 100));
    const paused = isTorrentPaused(t);
    return `
      <td class="col-name" title="${escapeHtml(t.name)}">${escapeHtml(t.name)}</td>
      <td class="num">${escapeHtml(formatBytes(t.size_bytes))}</td>
      <td>
        <div class="table-progress">
          <div class="torrent-progress-track">
            <div class="torrent-progress-fill ${bucket}" style="width:${pct.toFixed(1)}%;"></div>
          </div>
          <span>${pct.toFixed(1)}%</span>
        </div>
      </td>
      <td><span class="state-badge ${bucket}">${escapeHtml(stateLabel(bucket))}</span></td>
      <td class="num">${escapeHtml(formatSpeed(t.dl_speed_bps))}</td>
      <td class="num">${escapeHtml(formatSpeed(t.up_speed_bps))}</td>
      <td class="num">${escapeHtml(t.progress >= 0.9999 ? tr("state_completed") : formatEta(t.eta_secs))}</td>
      <td class="num">${t.peers_connected || 0} (${t.peers_total || 0})</td>
      <td class="num">${t.seeds_connected || 0} (${t.seeds_total || 0})</td>
      <td class="num">${(t.ratio || 0).toFixed(2)}</td>
      <td class="num">
        <button class="btn-icon-sm" data-card-act="${paused ? "resume" : "pause"}" data-hash="${escapeHtml(t.hash)}" type="button" title="${escapeHtml(paused ? tr("resume_torrent") : tr("pause_torrent"))}">
          ${paused
            ? `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><polygon points="6 4 20 12 6 20 6 4"/></svg>`
            : `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/></svg>`
          }
        </button>
        <button class="btn-icon-sm danger" data-card-act="delete" data-hash="${escapeHtml(t.hash)}" type="button" title="${escapeHtml(tr("remove_torrent"))}">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg>
        </button>
      </td>`;
  }

  function renderTorrentsList() {
    const list = getFilteredTorrents();
    const totalCount = ((appState && appState.torrents) || []).length;
    const viewMode = (appState && appState.settings && appState.settings.view_mode) || "cards";

    const cardsEl = document.getElementById("torrentCardsList");
    const tableWrapEl = document.getElementById("torrentTableWrap");
    const tableBodyEl = document.getElementById("torrentTableBody");
    const emptyEl = document.getElementById("emptyState");

    if (list.length === 0) {
      cardsEl.classList.add("hidden");
      tableWrapEl.classList.add("hidden");
      emptyEl.classList.remove("hidden");
      document.getElementById("emptyTitle").textContent = totalCount === 0 ? tr("empty_title") : tr("empty_filter_title");
      document.getElementById("emptyDesc").textContent = totalCount === 0 ? tr("empty_desc") : tr("empty_filter_desc");
      lastRenderedOrderKey = "";
      return;
    }

    emptyEl.classList.add("hidden");
    const orderKey = list.map((t) => t.hash).join("|");

    if (viewMode === "table") {
      cardsEl.classList.add("hidden");
      tableWrapEl.classList.remove("hidden");
      if (lastRenderedOrderKey !== orderKey || lastRenderedViewMode !== "table") {
        tableBodyEl.innerHTML = list
          .map((t) => `<tr data-hash="${escapeHtml(t.hash)}" class="${selectedHashes.has(t.hash) ? "selected" : ""}">${tableRowInnerHtml(t)}</tr>`)
          .join("");
      } else {
        const rows = tableBodyEl.querySelectorAll("tr[data-hash]");
        for (let i = 0; i < list.length; i += 1) {
          const row = rows[i];
          const t = list[i];
          if (row) {
            row.classList.toggle("selected", selectedHashes.has(t.hash));
            row.innerHTML = tableRowInnerHtml(t);
          }
        }
      }
    } else {
      tableWrapEl.classList.add("hidden");
      cardsEl.classList.remove("hidden");
      if (lastRenderedOrderKey !== orderKey || lastRenderedViewMode !== "cards") {
        cardsEl.innerHTML = list
          .map((t) => `<article class="torrent-card ${selectedHashes.has(t.hash) ? "selected" : ""}" data-hash="${escapeHtml(t.hash)}">${cardInnerHtml(t)}</article>`)
          .join("");
      } else {
        const cards = cardsEl.querySelectorAll(".torrent-card[data-hash]");
        for (let i = 0; i < list.length; i += 1) {
          const card = cards[i];
          const t = list[i];
          if (card) {
            card.classList.toggle("selected", selectedHashes.has(t.hash));
            card.innerHTML = cardInnerHtml(t);
          }
        }
      }
    }

    lastRenderedOrderKey = orderKey;
    lastRenderedViewMode = viewMode;
  }

  // =========================================================================
  // Details Drawer Rendering
  // =========================================================================

  function renderDetailsDrawer() {
    const emptyMsg = document.getElementById("detailEmptyMsg");
    const genContent = document.getElementById("detailGeneralContent");
    const titlePill = document.getElementById("detailSelectedTitle");

    const torrent = selectedHash
      ? ((appState && appState.torrents) || []).find((x) => x.hash === selectedHash)
      : null;

    if (!torrent) {
      emptyMsg.classList.remove("hidden");
      genContent.classList.add("hidden");
      titlePill.classList.add("hidden");
      lastDetailFilesKey = "";
      lastDetailTrackersKey = "";
      lastDetailPeersKey = "";
      document.getElementById("detailFilesList").innerHTML = "";
      document.getElementById("detailTrackersBody").innerHTML = "";
      document.getElementById("detailPeersBody").innerHTML = "";
      renderLogsTab();
      return;
    }

    emptyMsg.classList.add("hidden");
    genContent.classList.remove("hidden");
    titlePill.classList.remove("hidden");
    titlePill.textContent = torrent.name;

    const detail = currentDetail && currentDetail.torrent && currentDetail.torrent.hash === torrent.hash
      ? currentDetail
      : null;
    const t = detail ? detail.torrent : torrent;

    document.getElementById("detailPieceStats").textContent =
      `${t.pieces_completed || 0} / ${t.pieces_count || 0} (${formatBytes(t.piece_length || 0)})`;

    drawPieceMap(document.getElementById("pieceMapCanvas"), detail ? detail.piece_states : []);

    const chkSeq = document.getElementById("chkDetailSequential");
    const chkFirstLast = document.getElementById("chkDetailFirstLast");
    if (chkSeq && document.activeElement !== chkSeq) chkSeq.checked = !!t.sequential;
    if (chkFirstLast && document.activeElement !== chkFirstLast) chkFirstLast.checked = !!t.first_last_piece;

    const dlInput = document.getElementById("inpDetailDlLimit");
    const ulInput = document.getElementById("inpDetailUlLimit");
    if (dlInput && document.activeElement !== dlInput) {
      dlInput.value = t.dl_limit_bps > 0 ? String(Math.round(t.dl_limit_bps / 1024)) : "0";
    }
    if (ulInput && document.activeElement !== ulInput) {
      ulInput.value = t.up_limit_bps > 0 ? String(Math.round(t.up_limit_bps / 1024)) : "0";
    }

    const kvItems = [
      [tr("detail_info_hash"), t.hash],
      [tr("detail_save_path"), t.save_path || "-"],
      [tr("detail_total_size"), formatBytes(t.size_bytes)],
      [tr("detail_downloaded"), formatBytes(t.downloaded_bytes)],
      [tr("detail_uploaded"), formatBytes(t.uploaded_bytes)],
      [tr("meta_ratio"), (t.ratio || 0).toFixed(3)],
      [tr("meta_eta"), t.progress >= 0.9999 ? tr("state_completed") : formatEta(t.eta_secs)],
      [tr("detail_pieces"), `${t.pieces_completed || 0} / ${t.pieces_count || 0}`],
      [tr("detail_created_by"), (detail && detail.created_by) || "-"],
      [tr("detail_comment"), (detail && detail.comment) || "-"]
    ];
    document.getElementById("detailInfoGrid").innerHTML = kvItems
      .map(([k, v]) => `<div class="detail-kv"><span class="detail-k">${escapeHtml(k)}</span><span class="detail-v">${escapeHtml(v)}</span></div>`)
      .join("");

    // Files tab
    const files = (detail && detail.files) || [];
    const filesKey = JSON.stringify(files.map((f) => [f.index, Math.round(f.progress * 1000), f.priority, f.included]));
    if (filesKey !== lastDetailFilesKey) {
      lastDetailFilesKey = filesKey;
      const filesEl = document.getElementById("detailFilesList");
      if (files.length === 0) {
        filesEl.innerHTML = `<div class="card-sub">${escapeHtml(tr("state_metadata"))}...</div>`;
      } else {
        filesEl.innerHTML = files
          .map((f) => {
            const pct = Math.min(100, Math.max(0, (f.progress || 0) * 100));
            return `
              <div class="file-row-ext">
                <input class="storm-checkbox" type="checkbox" data-file-check="${f.index}" ${f.included ? "checked" : ""}/>
                <span class="file-name" title="${escapeHtml(f.relative_path)}">${escapeHtml(f.relative_path || f.name)}</span>
                <span class="file-size">${escapeHtml(formatBytes(f.size_bytes))}</span>
                <div class="file-progress-wrap">
                  <div class="file-progress-track"><div class="file-progress-fill" style="width:${pct.toFixed(1)}%;"></div></div>
                  <span style="min-width:40px;text-align:right;">${pct.toFixed(0)}%</span>
                </div>
                <select class="storm-select file-priority-select" data-file-prio="${f.index}">
                  <option value="0" ${f.priority === 0 ? "selected" : ""}>${escapeHtml(tr("priority_skip"))}</option>
                  <option value="1" ${f.priority === 1 ? "selected" : ""}>${escapeHtml(tr("priority_low"))}</option>
                  <option value="2" ${f.priority === 2 ? "selected" : ""}>${escapeHtml(tr("priority_normal"))}</option>
                  <option value="3" ${f.priority === 3 ? "selected" : ""}>${escapeHtml(tr("priority_high"))}</option>
                </select>
                <button class="btn-3d btn-ghost btn-sm" data-file-stream="${f.index}" type="button">${escapeHtml(trEx("stream_btn"))}</button>
              </div>`;
          })
          .join("");
      }
    }

    // Trackers tab
    const trackers = (detail && detail.trackers) || [];
    const trackersKey = JSON.stringify(trackers);
    if (trackersKey !== lastDetailTrackersKey) {
      lastDetailTrackersKey = trackersKey;
      const tb = document.getElementById("detailTrackersBody");
      if (trackers.length === 0) {
        tb.innerHTML = `<tr><td colspan="5" style="color:var(--muted);">${escapeHtml(trEx("no_trackers"))}</td></tr>`;
      } else {
        tb.innerHTML = trackers
          .map((trItem) => `
            <tr>
              <td>${escapeHtml(trItem.url)}</td>
              <td>${escapeHtml(trItem.error || trItem.status || "-")}</td>
              <td class="num">${trItem.seeds || 0}</td>
              <td class="num">${trItem.peers || 0}</td>
              <td>${escapeHtml(trItem.next_announce ? formatTime(trItem.next_announce) : "-")}</td>
            </tr>`)
          .join("");
      }
    }

    // Peers tab
    const peers = (detail && detail.peers) || [];
    const peersKey = JSON.stringify(peers);
    if (peersKey !== lastDetailPeersKey) {
      lastDetailPeersKey = peersKey;
      const pb = document.getElementById("detailPeersBody");
      if (peers.length === 0) {
        pb.innerHTML = `<tr><td colspan="8" style="color:var(--muted);">${escapeHtml(trEx("no_peers"))}</td></tr>`;
      } else {
        pb.innerHTML = peers
          .map((p) => `
            <tr>
              <td class="mono">${escapeHtml(p.address)}</td>
              <td>${escapeHtml(p.client || "-")}</td>
              <td>${escapeHtml(p.flags || p.state || "-")}</td>
              <td class="num">${Math.round((p.progress || 0) * 100)}%</td>
              <td class="num">${escapeHtml(formatSpeed(p.dl_speed_bps))}</td>
              <td class="num">${escapeHtml(formatSpeed(p.up_speed_bps))}</td>
              <td class="num">${escapeHtml(formatBytes(p.downloaded_bytes))}</td>
              <td class="num">${escapeHtml(formatBytes(p.uploaded_bytes))}</td>
            </tr>`)
          .join("");
      }
    }

    // Selected torrent graph tab
    if (activeDetailTab === "graph") {
      const series = torrentSpeedHistory.get(t.hash) || [];
      drawSplineChart(document.getElementById("detailSpeedChart"), series, "#38bdf8", "#10b981");
    }

    renderLogsTab();
  }

  function renderLogsTab() {
    const logs = (appState && appState.logs) || [];
    const key = logs.length > 0 ? `${logs.length}:${logs[logs.length - 1].id}` : "0";
    if (key === lastLogsKey) return;
    lastLogsKey = key;

    document.getElementById("lblLogCount").textContent = `${logs.length}`;
    const viewer = document.getElementById("logViewer");
    if (logs.length === 0) {
      viewer.innerHTML = `<div class="card-sub">${escapeHtml(tr("log_empty"))}</div>`;
      return;
    }
    viewer.innerHTML = logs
      .slice(-150)
      .map((entry) => {
        const lvl = (entry.level || "info").toLowerCase();
        return `<div class="log-line ${escapeHtml(lvl)}"><span class="log-time">[${escapeHtml(formatTime(entry.timestamp))}]</span><span class="log-msg">${escapeHtml(entry.message)}</span></div>`;
      })
      .join("");
    viewer.scrollTop = viewer.scrollHeight;
  }

  // =========================================================================
  // Modals: Settings, Add Torrent, Category, Rename, Confirm Delete
  // =========================================================================

  function renderSettingsModal() {
    if (!appState) return;
    const s = appState.settings || {};
    const sys = appState.system || {};

    // Language select
    const langSel = document.getElementById("setLang");
    if (langSel.options.length === 0) {
      langSel.innerHTML = LANGS.map((l) => `<option value="${escapeHtml(l.code)}">${escapeHtml(l.nativeName)}</option>`).join("");
    }
    langSel.value = s.language || "ru";
    document.getElementById("setScale").value = s.ui_scale || "auto";
    document.getElementById("setViewMode").value = s.view_mode || "cards";
    document.getElementById("setAlwaysOnTop").checked = !!s.always_on_top;

    // 9 Themes
    document.getElementById("themeChips").innerHTML = THEMES.map((t) => {
      const act = (s.theme || "midnight") === t.id;
      return `<button class="theme-chip ${act ? "active" : ""}" data-set-theme="${escapeHtml(t.id)}" type="button"><span class="theme-swatch" style="background:${escapeHtml(t.swatch)};"></span>${escapeHtml(t.name)}</button>`;
    }).join("");

    // 13 Accents
    const curAcc = String(s.accent || "#8B5CF6").toUpperCase();
    document.getElementById("accentDots").innerHTML = ACCENTS.map((a) => {
      const act = curAcc === a.hex.toUpperCase();
      return `<button class="accent-dot ${act ? "active" : ""}" data-set-accent="${escapeHtml(a.hex)}" type="button" style="background:${escapeHtml(a.hex)};" title="${escapeHtml(a.name)}"></button>`;
    }).join("");

    // 10 Fonts
    document.getElementById("fontPills").innerHTML = FONTS.map((f) => {
      const act = (s.font || "Inter") === f.id;
      return `<button class="font-pill ${act ? "active" : ""}" data-set-font="${escapeHtml(f.id)}" type="button" style="font-family:${f.family};">${escapeHtml(f.name)}</button>`;
    }).join("");

    // Downloads tab
    document.getElementById("setDownloadDir").value = s.download_dir || "";
    document.getElementById("setWatchDir").value = s.watch_dir || "";
    document.getElementById("setWatchEnabled").checked = !!s.watch_enabled;
    document.getElementById("setWatchDelete").checked = !!s.watch_delete_torrent;
    document.getElementById("setAutoStart").checked = s.auto_start_torrents !== false;
    document.getElementById("setFastresume").checked = s.fastresume !== false;
    document.getElementById("setSeqDefault").checked = !!s.sequential_default;
    document.getElementById("setFirstLastDefault").checked = s.first_last_piece_default !== false;
    document.getElementById("setAutoBoost").checked = s.auto_boost_trackers !== false;
    document.getElementById("setExtraTrackers").value = (s.extra_trackers || []).join("\n");

    // Speed & Queue tab
    document.getElementById("setDlLimit").value = String(s.dl_limit_kib || 0);
    document.getElementById("setUlLimit").value = String(s.up_limit_kib || 0);
    document.getElementById("setAltDlLimit").value = String(s.alt_dl_limit_kib || 0);
    document.getElementById("setAltUlLimit").value = String(s.alt_up_limit_kib || 0);
    document.getElementById("setScheduleEnabled").checked = !!s.schedule_enabled;
    document.getElementById("setSchedFromHour").value = String(s.schedule_from_hour ?? 23);
    document.getElementById("setSchedFromMin").value = String(s.schedule_from_min ?? 0);
    document.getElementById("setSchedToHour").value = String(s.schedule_to_hour ?? 7);
    document.getElementById("setSchedToMin").value = String(s.schedule_to_min ?? 0);

    const dayNames = trEx("days");
    const activeDays = new Set(s.schedule_days || [0, 1, 2, 3, 4, 5, 6]);
    document.getElementById("scheduleDaysPills").innerHTML = dayNames
      .map((label, idx) => `<button class="day-pill ${activeDays.has(idx) ? "active" : ""}" data-sched-day="${idx}" type="button">${escapeHtml(label)}</button>`)
      .join("");

    document.getElementById("setQueueEnabled").checked = !!s.queueing_enabled;
    document.getElementById("setMaxActiveDl").value = String(s.max_active_downloads || 5);
    document.getElementById("setMaxActiveUl").value = String(s.max_active_uploads || 5);
    document.getElementById("setMaxActiveTotal").value = String(s.max_active_torrents || 8);
    document.getElementById("setSeedRatioEnabled").checked = !!s.seed_ratio_limit_enabled;
    document.getElementById("setSeedRatioVal").value = String(s.seed_ratio_limit ?? 2.0);
    document.getElementById("setSeedTimeEnabled").checked = !!s.seed_time_limit_enabled;
    document.getElementById("setSeedTimeVal").value = String(s.seed_time_limit_mins ?? 1440);

    // Network tab
    document.getElementById("setListenPort").value = String(s.listen_port || 51413);
    document.getElementById("setMaxPeers").value = String(s.max_peers_per_torrent || 128);
    document.getElementById("setDht").checked = s.enable_dht !== false;
    document.getElementById("setPex").checked = s.enable_pex !== false;
    document.getElementById("setLsd").checked = s.enable_lsd !== false;
    document.getElementById("setUpnp").checked = s.enable_upnp !== false;
    document.getElementById("setUtp").checked = s.enable_utp !== false;
    document.getElementById("setIpv4Only").checked = !!s.ipv4_only;
    document.getElementById("setDisableUpload").checked = !!s.disable_upload;

    // Mobile & Web tab
    document.getElementById("setWebEnabled").checked = s.web_enabled !== false;
    document.getElementById("setWebAllowLan").checked = s.web_allow_lan !== false;
    document.getElementById("setWebBypassLocal").checked = s.web_bypass_localhost !== false;
    document.getElementById("setWebPort").value = String(s.web_port || 18090);
    document.getElementById("setWebUser").value = s.web_username || "admin";
    const passInput = document.getElementById("setWebPass");
    passInput.value = "";
    passInput.placeholder = s.web_password_set ? "••••••••" : "";
    const pinInput = document.getElementById("setWebPin");
    pinInput.value = "";
    pinInput.placeholder = s.web_pin_set ? "••••" : "";

    const localUrl = `http://127.0.0.1:${s.web_port || 18090}`;
    const lanUrl = appState.web_url || (appState.lan_ip ? `http://${appState.lan_ip}:${s.web_port || 18090}` : localUrl);
    document.getElementById("txtLocalWebUrl").value = localUrl;
    document.getElementById("txtLanWebUrl").value = lanUrl;

    const qrSvg = appState.web_qr_svg || "";
    if (qrSvg !== lastQrSvg) {
      lastQrSvg = qrSvg;
      document.getElementById("qrBox").innerHTML = qrSvg || `<div class="card-sub">-</div>`;
    }

    // MINERVA tab
    document.getElementById("setMinervaUrl").value = s.minerva_url || "http://127.0.0.1:3800";
    document.getElementById("setMinervaAutoSync").checked = !!s.minerva_auto_sync;
    const minStatus = appState.minerva || {};
    const minBadge = document.getElementById("minervaStatusBadge");
    minBadge.classList.toggle("offline", !minStatus.connected);
    document.getElementById("minervaStatusText").textContent = minStatus.connected
      ? tr("minerva_status_online")
      : tr("minerva_status_offline");
    const minParts = [minStatus.url || s.minerva_url || "http://127.0.0.1:3800"];
    if (minStatus.version) minParts.push(`version ${minStatus.version}`);
    if (minStatus.indexed_items) minParts.push(`items: ${minStatus.indexed_items}`);
    if (minStatus.last_sync) minParts.push(`sync: ${formatDateTime(minStatus.last_sync)}`);
    if (minStatus.error && !minStatus.connected) minParts.push(minStatus.error);
    document.getElementById("minervaMetaLine").textContent = minParts.join(" | ");

    // System tab
    const lpBadge = document.getElementById("badgeLongPaths");
    lpBadge.textContent = sys.long_paths_enabled ? trEx("status_enabled") : trEx("status_disabled");
    lpBadge.className = `pill-tag ${sys.long_paths_enabled ? "pill-emerald" : "pill-amber"}`;

    const fwBadge = document.getElementById("badgeFirewall");
    fwBadge.textContent = sys.firewall_rules_installed ? trEx("status_registered") : trEx("status_not_registered");
    fwBadge.className = `pill-tag ${sys.firewall_rules_installed ? "pill-emerald" : "pill-amber"}`;

    const assocOk = !!(appState.magnet_associated && appState.torrent_associated);
    const assocBadge = document.getElementById("badgeAssoc");
    assocBadge.textContent = assocOk ? trEx("status_registered") : trEx("status_not_registered");
    assocBadge.className = `pill-tag ${assocOk ? "pill-emerald" : "pill-amber"}`;

    document.getElementById("setStartWithWin").checked = !!s.start_with_windows;
    document.getElementById("setStartMinimized").checked = !!s.start_minimized;
    document.getElementById("setCloseToTray").checked = s.close_to_tray !== false;
    document.getElementById("setConfirmDelete").checked = s.confirm_delete !== false;
    document.getElementById("setNotifyComplete").checked = s.notify_on_complete !== false;
    document.getElementById("setCheckUpdates").checked = s.check_updates !== false;

    const ver = appState.version || "1.0.1";
    document.getElementById("badgeSystemVersion").textContent = `STORM TORRENT ${ver}`;
    const upd = appState.update_info || {};
    document.getElementById("lblUpdateStatusText").textContent = upd.update_available && upd.latest_version
      ? `${trEx("update_available")}: ${upd.latest_version}`
      : (upd.checked_at ? trEx("up_to_date") : "");
  }

  function openSettingsModal(tabName) {
    if (tabName) {
      activeSettingsTab = tabName;
    }
    document.querySelectorAll("#settingsTabs .settings-tab").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-stab") === activeSettingsTab);
    });
    const tabIdMap = {
      appearance: "stabAppearance",
      downloads: "stabDownloads",
      speed: "stabSpeed",
      network: "stabNetwork",
      mobile: "stabMobile",
      minerva: "stabMinerva",
      system: "stabSystem"
    };
    document.querySelectorAll(".settings-panel").forEach((p) => {
      p.classList.toggle("active", p.id === tabIdMap[activeSettingsTab]);
    });
    renderSettingsModal();
    document.getElementById("settingsModal").classList.remove("hidden");
  }

  function populateAddCategorySelect() {
    const sel = document.getElementById("addCategory");
    const cats = (appState && appState.categories) || [];
    sel.innerHTML = `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
      cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
  }

  function openAddModal(tab, prefillUrl) {
    activeAddTab = tab || "magnet";
    pendingInspectPreview = null;
    pendingTorrentBase64 = null;
    document.getElementById("addFileNameDisplay").value = "";
    document.getElementById("addPreviewWrap").classList.add("hidden");
    document.getElementById("addPreviewList").innerHTML = "";
    document.getElementById("addMagnetInput").value = prefillUrl || "";
    document.getElementById("addTags").value = "";

    const s = (appState && appState.settings) || {};
    document.getElementById("addSavePath").value = s.download_dir || "";
    document.getElementById("addStartImmediate").checked = s.auto_start_torrents !== false;
    document.getElementById("addSequential").checked = !!s.sequential_default;
    document.getElementById("addFirstLast").checked = s.first_last_piece_default !== false;

    populateAddCategorySelect();
    switchAddModalTab(activeAddTab);
    document.getElementById("addModal").classList.remove("hidden");
    if (activeAddTab === "magnet") {
      document.getElementById("addMagnetInput").focus();
    }
  }

  function switchAddModalTab(tab) {
    activeAddTab = tab;
    document.querySelectorAll("[data-add-tab]").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-add-tab") === tab);
    });
    document.getElementById("addTabMagnet").classList.toggle("hidden", tab !== "magnet");
    document.getElementById("addTabFile").classList.toggle("hidden", tab !== "file");
  }

  function renderAddPreview(preview) {
    pendingInspectPreview = preview;
    const wrap = document.getElementById("addPreviewWrap");
    const listEl = document.getElementById("addPreviewList");
    if (!preview || !Array.isArray(preview.files) || preview.files.length === 0) {
      wrap.classList.add("hidden");
      return;
    }
    wrap.classList.remove("hidden");
    listEl.innerHTML = preview.files
      .map((f) => `
        <label class="add-file-row">
          <input class="storm-checkbox" type="checkbox" data-add-file-idx="${f.index}" data-add-file-size="${f.size_bytes}" checked/>
          <span class="add-file-name" title="${escapeHtml(f.relative_path)}">${escapeHtml(f.relative_path || f.name)}</span>
          <span class="add-file-size">${escapeHtml(formatBytes(f.size_bytes))}</span>
        </label>`)
      .join("");
    updateAddPreviewSummary();
  }

  function updateAddPreviewSummary() {
    let count = 0;
    let totalBytes = 0;
    document.querySelectorAll("[data-add-file-idx]").forEach((chk) => {
      if (chk.checked) {
        count += 1;
        totalBytes += Number(chk.getAttribute("data-add-file-size")) || 0;
      }
    });
    document.getElementById("addPreviewSummary").textContent = `${count} ${trEx("files_count")} - ${formatBytes(totalBytes)}`;
  }

  function handleTorrentFileObject(file) {
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const bytes = new Uint8Array(reader.result);
      let bin = "";
      const chunk = 0x8000;
      for (let i = 0; i < bytes.length; i += chunk) {
        bin += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
      }
      const b64 = btoa(bin);
      openAddModal("file");
      pendingTorrentBase64 = b64;
      document.getElementById("addFileNameDisplay").value = file.name;
      sendIpc("inspect_torrent_bytes", { base64: b64, file_name: file.name });
    };
    reader.readAsArrayBuffer(file);
  }

  function requestDeleteTorrents(hashes) {
    if (!hashes || hashes.length === 0) return;
    const confirmNeeded = !appState || !appState.settings || appState.settings.confirm_delete !== false;
    if (!confirmNeeded) {
      sendIpc("delete", { hashes, delete_files: false });
      return;
    }
    pendingDeleteHashes = hashes.slice();
    document.getElementById("chkDeleteFiles").checked = false;
    const box = document.getElementById("confirmDeleteTargetBox");
    const nameEl = document.getElementById("confirmDeleteTargetName");
    if (hashes.length === 1) {
      const t = ((appState && appState.torrents) || []).find((x) => x.hash === hashes[0]);
      if (t) {
        box.classList.remove("hidden");
        nameEl.textContent = t.name;
      } else {
        box.classList.add("hidden");
      }
    } else {
      box.classList.remove("hidden");
      nameEl.textContent = `${hashes.length}`;
    }
    document.getElementById("confirmDeleteModal").classList.remove("hidden");
  }

  function openActionModal(mode, hash) {
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (!t) return;
    document.getElementById("renameMode").value = mode;
    document.getElementById("renameHash").value = hash;
    const textGrp = document.getElementById("renameTextGroup");
    const selGrp = document.getElementById("renameSelectGroup");
    const input = document.getElementById("renameInput");

    if (mode === "set_category") {
      document.getElementById("renameModalTitle").textContent = trEx("set_category");
      textGrp.classList.add("hidden");
      selGrp.classList.remove("hidden");
      const cats = (appState && appState.categories) || [];
      const sel = document.getElementById("renameCategorySelect");
      sel.innerHTML = `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
        cats.map((c) => `<option value="${escapeHtml(c.name)}" ${t.category === c.name ? "selected" : ""}>${escapeHtml(c.name)}</option>`).join("");
    } else if (mode === "add_tag") {
      document.getElementById("renameModalTitle").textContent = trEx("add_tag");
      document.getElementById("renameFieldLabel").textContent = tr("add_tags");
      selGrp.classList.add("hidden");
      textGrp.classList.remove("hidden");
      input.value = (t.tags || []).join(", ");
    } else {
      document.getElementById("renameModalTitle").textContent = trEx("rename");
      document.getElementById("renameFieldLabel").textContent = tr("col_name");
      selGrp.classList.add("hidden");
      textGrp.classList.remove("hidden");
      input.value = t.name || "";
    }
    document.getElementById("renameModal").classList.remove("hidden");
    if (!textGrp.classList.contains("hidden")) {
      input.focus();
      input.select();
    }
  }

  function closeContextMenu() {
    document.getElementById("contextMenu").classList.add("hidden");
    contextTargetHash = null;
  }

  function closeAllModals() {
    closeContextMenu();
    document.getElementById("dropOverlay").classList.add("hidden");
    document.querySelectorAll(".modal-backdrop").forEach((m) => m.classList.add("hidden"));
  }

  function renderAll() {
    if (!appState) return;
    applyAppearance(appState.settings);
    translateStaticUi();
    renderHeaderAndKpis();
    renderSidebar();
    renderToolbarState();
    renderTorrentsList();
    renderDetailsDrawer();
    if (!document.getElementById("settingsModal").classList.contains("hidden")) {
      renderSettingsModal();
    }
  }

  // =========================================================================
  // Global Callbacks Pushed from Rust
  // =========================================================================

  window.__stormReceiveState = function (state) {
    appState = state;

    // Track per-torrent speed samples for selected torrent graph
    const torrents = (state && state.torrents) || [];
    for (let i = 0; i < torrents.length; i += 1) {
      const t = torrents[i];
      let arr = torrentSpeedHistory.get(t.hash);
      if (!arr) {
        arr = [];
        torrentSpeedHistory.set(t.hash, arr);
      }
      arr.push({ dl_bps: t.dl_speed_bps || 0, up_bps: t.up_speed_bps || 0 });
      if (arr.length > 90) arr.shift();
    }

    // Prune deleted selections
    const valid = new Set(torrents.map((t) => t.hash));
    for (const h of Array.from(selectedHashes)) {
      if (!valid.has(h)) selectedHashes.delete(h);
    }
    if (selectedHash && !valid.has(selectedHash)) {
      selectedHash = selectedHashes.size > 0 ? Array.from(selectedHashes)[0] : null;
      currentDetail = null;
      if (!selectedHash) {
        const drawer = document.getElementById("detailsDrawer");
        if (drawer) drawer.classList.add("collapsed");
      }
    }

    renderAll();

    if (!uiReadySent) {
      uiReadySent = true;
      requestAnimationFrame(() => requestAnimationFrame(() => sendIpc("ui_ready", {})));
    }
  };

  window.__stormReceiveDetail = function (detail) {
    currentDetail = detail;
    if (detail && detail.torrent && detail.torrent.hash === selectedHash) {
      renderDetailsDrawer();
    }
  };

  window.__stormToast = function (kind, msg) {
    const stack = document.getElementById("toastStack");
    if (!stack) return;
    const el = document.createElement("div");
    el.className = `toast ${kind || "info"}`;
    el.textContent = String(msg || "");
    stack.appendChild(el);
    setTimeout(() => el.remove(), 4200);
  };

  window.__stormBrowseResult = function (target, path) {
    if (!path) return;
    if (target === "add_save_path") {
      document.getElementById("addSavePath").value = path;
    } else if (target === "set_download_dir") {
      document.getElementById("setDownloadDir").value = path;
      updateSettingsPatch({ download_dir: path });
    } else if (target === "set_watch_dir") {
      document.getElementById("setWatchDir").value = path;
      updateSettingsPatch({ watch_dir: path });
    } else if (target === "cat_save_path") {
      document.getElementById("catPathInput").value = path;
    } else if (target === "move_location" && selectedHashes.size > 0) {
      sendIpc("set_location", { hashes: Array.from(selectedHashes), location: path });
    }
  };

  window.__stormInspectResult = function (preview) {
    if (!preview) return;
    renderAddPreview(preview);
    if (preview.source_uri && activeAddTab === "magnet" && !document.getElementById("addMagnetInput").value.trim()) {
      document.getElementById("addMagnetInput").value = preview.source_uri;
    }
  };

  window.__stormOpenAddUrl = function (url) {
    openAddModal("magnet", url || "");
  };

  window.__stormOpenAddFile = function (data) {
    openAddModal("file");
    if (!data) return;
    if (typeof data === "string") {
      document.getElementById("addFileNameDisplay").value = data;
      return;
    }
    if (data.base64) pendingTorrentBase64 = data.base64;
    if (data.name || data.file_name) {
      document.getElementById("addFileNameDisplay").value = data.name || data.file_name;
    }
    if (data.preview) {
      renderAddPreview(data.preview);
    }
  };

  // =========================================================================
  // Event Wiring
  // =========================================================================

  // Window drag & caption controls
  document.addEventListener("mousedown", (e) => {
    if (e.button === 0 && e.target.closest("[data-drag-region]") && !e.target.closest("button")) {
      sendIpc("window_drag", {});
    }
    if (!e.target.closest("#contextMenu")) {
      closeContextMenu();
    }
  });

  document.getElementById("btnWinMin").addEventListener("click", () => sendIpc("window_minimize", {}));
  document.getElementById("btnWinMax").addEventListener("click", () => sendIpc("window_toggle_maximize", {}));
  document.getElementById("btnWinClose").addEventListener("click", () => sendIpc("window_hide_to_tray", {}));
  document.getElementById("btnCompact").addEventListener("click", () => {
    if (appState && appState.settings) {
      updateSettingsPatch({ compact_mode: !appState.settings.compact_mode });
    }
    sendIpc("window_toggle_compact", {});
  });
  document.getElementById("btnTitleAltSpeed").addEventListener("click", () => sendIpc("toggle_alt_speed", {}));
  document.getElementById("btnTitleAdd").addEventListener("click", () => openAddModal("magnet"));
  document.getElementById("btnSettings").addEventListener("click", () => openSettingsModal("appearance"));
  document.getElementById("btnUpdatePill").addEventListener("click", () => {
    const url = appState && appState.update_info && (appState.update_info.release_url || appState.update_info.download_url);
    if (url) sendIpc("open_url", { url });
  });

  // Sidebar navigation, categories, tags, MINERVA footer
  document.getElementById("statusFilterNav").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-filter]");
    if (!btn) return;
    activeFilter = btn.getAttribute("data-filter") || "all";
    renderSidebar();
    renderTorrentsList();
  });

  document.getElementById("btnCreateCategory").addEventListener("click", () => {
    document.getElementById("catNameInput").value = "";
    document.getElementById("catPathInput").value = (appState && appState.settings && appState.settings.download_dir) || "";
    document.getElementById("categoryModal").classList.remove("hidden");
    document.getElementById("catNameInput").focus();
  });

  document.getElementById("sidebarCategories").addEventListener("click", (e) => {
    const del = e.target.closest("[data-delete-cat]");
    if (del) {
      const name = del.getAttribute("data-delete-cat");
      if (activeCategory === name) activeCategory = "";
      sendIpc("delete_category", { name });
      return;
    }
    const sel = e.target.closest("[data-select-cat]");
    if (sel) {
      const name = sel.getAttribute("data-select-cat");
      activeCategory = activeCategory === name ? "" : name;
      renderSidebar();
      renderTorrentsList();
    }
  });

  document.getElementById("sidebarTags").addEventListener("click", (e) => {
    const chip = e.target.closest("[data-select-tag]");
    if (!chip) return;
    const tag = chip.getAttribute("data-select-tag");
    activeTag = activeTag === tag ? "" : tag;
    renderSidebar();
    renderTorrentsList();
  });

  document.getElementById("sidebarMinervaPill").addEventListener("click", () => openSettingsModal("minerva"));

  // Main toolbar
  document.getElementById("btnToolbarAddFile").addEventListener("click", () => openAddModal("file"));
  document.getElementById("btnToolbarAddMagnet").addEventListener("click", () => openAddModal("magnet"));
  document.getElementById("btnEmptyAddFile").addEventListener("click", () => openAddModal("file"));
  document.getElementById("btnEmptyAddMagnet").addEventListener("click", () => openAddModal("magnet"));

  document.getElementById("btnToolbarStart").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("resume", { hashes: Array.from(selectedHashes) });
  });
  document.getElementById("btnToolbarPause").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("pause", { hashes: Array.from(selectedHashes) });
  });
  document.getElementById("btnToolbarForceStart").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("set_force_start", { hashes: Array.from(selectedHashes), value: true });
  });
  document.getElementById("btnToolbarRecheck").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("recheck", { hashes: Array.from(selectedHashes) });
  });
  document.getElementById("btnToolbarDelete").addEventListener("click", () => {
    requestDeleteTorrents(Array.from(selectedHashes));
  });

  document.getElementById("searchInput").addEventListener("input", (e) => {
    searchQuery = e.target.value || "";
    document.getElementById("btnClearSearch").classList.toggle("hidden", !searchQuery);
    renderTorrentsList();
  });
  document.getElementById("btnClearSearch").addEventListener("click", () => {
    searchQuery = "";
    document.getElementById("searchInput").value = "";
    document.getElementById("btnClearSearch").classList.add("hidden");
    renderTorrentsList();
  });

  document.getElementById("sortSelect").addEventListener("change", (e) => {
    updateSettingsPatch({ sort_by: e.target.value });
  });
  document.getElementById("btnSortDir").addEventListener("click", () => {
    const cur = appState && appState.settings ? appState.settings.sort_desc !== false : true;
    updateSettingsPatch({ sort_desc: !cur });
  });
  document.getElementById("btnViewCards").addEventListener("click", () => updateSettingsPatch({ view_mode: "cards" }));
  document.getElementById("btnViewTable").addEventListener("click", () => updateSettingsPatch({ view_mode: "table" }));
  document.getElementById("btnToggleGraph").addEventListener("click", () => {
    const cur = appState && appState.settings ? appState.settings.show_speed_graph !== false : true;
    updateSettingsPatch({ show_speed_graph: !cur });
  });
  document.getElementById("btnCollapseChart").addEventListener("click", () => {
    document.getElementById("speedChartCard").classList.toggle("collapsed");
  });

  // Table header sorting
  document.querySelector(".torrent-table thead").addEventListener("click", (e) => {
    const th = e.target.closest("[data-col-sort]");
    if (!th) return;
    const col = th.getAttribute("data-col-sort");
    const s = (appState && appState.settings) || {};
    const nextDesc = s.sort_by === col ? !(s.sort_desc !== false) : true;
    updateSettingsPatch({ sort_by: col, sort_desc: nextDesc });
  });

  // Torrent selection, actions, and right-click context menu
  function handleTorrentRowClick(e) {
    const actBtn = e.target.closest("[data-card-act]");
    if (actBtn) {
      e.stopPropagation();
      const act = actBtn.getAttribute("data-card-act");
      const hash = actBtn.getAttribute("data-hash");
      if (act === "pause") sendIpc("pause", { hashes: [hash] });
      else if (act === "resume") sendIpc("resume", { hashes: [hash] });
      else if (act === "open_folder") sendIpc("open_folder", { hash });
      else if (act === "delete") requestDeleteTorrents([hash]);
      return;
    }

    const row = e.target.closest("[data-hash]");
    if (!row) return;
    const hash = row.getAttribute("data-hash");
    if (e.ctrlKey || e.metaKey) {
      if (selectedHashes.has(hash)) selectedHashes.delete(hash);
      else selectedHashes.add(hash);
    } else {
      selectedHashes.clear();
      selectedHashes.add(hash);
    }
    selectedHash = selectedHashes.has(hash)
      ? hash
      : (selectedHashes.size > 0 ? Array.from(selectedHashes)[0] : null);
    const drawer = document.getElementById("detailsDrawer");
    if (drawer) {
      drawer.classList.toggle("collapsed", !selectedHash);
    }
    renderToolbarState();
    renderTorrentsList();
    if (selectedHash) sendIpc("get_torrent_detail", { hash: selectedHash });
    renderDetailsDrawer();
  }

  function handleTorrentContextMenu(e) {
    const row = e.target.closest("[data-hash]");
    if (!row) return;
    e.preventDefault();
    const hash = row.getAttribute("data-hash");
    if (!selectedHashes.has(hash)) {
      selectedHashes.clear();
      selectedHashes.add(hash);
    }
    selectedHash = hash;
    contextTargetHash = hash;
    renderToolbarState();
    renderTorrentsList();
    sendIpc("get_torrent_detail", { hash });

    const menu = document.getElementById("contextMenu");
    menu.classList.remove("hidden");
    const mw = menu.offsetWidth || 230;
    const mh = menu.offsetHeight || 360;
    const x = Math.min(e.clientX, window.innerWidth - mw - 10);
    const y = Math.min(e.clientY, window.innerHeight - mh - 10);
    menu.style.left = `${Math.max(6, x)}px`;
    menu.style.top = `${Math.max(6, y)}px`;
  }

  document.getElementById("torrentCardsList").addEventListener("click", handleTorrentRowClick);
  document.getElementById("torrentTableBody").addEventListener("click", handleTorrentRowClick);
  document.getElementById("torrentCardsList").addEventListener("contextmenu", handleTorrentContextMenu);
  document.getElementById("torrentTableBody").addEventListener("contextmenu", handleTorrentContextMenu);

  document.getElementById("contextMenu").addEventListener("click", (e) => {
    const item = e.target.closest("[data-ctx]");
    if (!item || !contextTargetHash) return;
    const cmd = item.getAttribute("data-ctx");
    const hash = contextTargetHash;
    const hashes = selectedHashes.size > 0 ? Array.from(selectedHashes) : [hash];
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    closeContextMenu();

    if (cmd === "start") sendIpc("resume", { hashes });
    else if (cmd === "pause") sendIpc("pause", { hashes });
    else if (cmd === "force_start") sendIpc("set_force_start", { hashes, value: true });
    else if (cmd === "open_folder") sendIpc("open_folder", { hash });
    else if (cmd === "copy_magnet" && t) copyToClipboard(t.magnet_uri || `magnet:?xt=urn:btih:${t.hash}`);
    else if (cmd === "copy_hash") copyToClipboard(hash);
    else if (cmd === "rename") openActionModal("rename", hash);
    else if (cmd === "move_location") sendIpc("browse_folder", { target: "move_location" });
    else if (cmd === "set_category") openActionModal("set_category", hash);
    else if (cmd === "add_tag") openActionModal("add_tag", hash);
    else if (cmd === "boost_trackers") sendIpc("boost_trackers", { hashes });
    else if (cmd === "recheck") sendIpc("recheck", { hashes });
    else if (cmd === "delete") requestDeleteTorrents(hashes);
  });

  // Details Drawer tabs, resizer, and controls
  document.getElementById("detailsTabs").addEventListener("click", (e) => {
    const tabBtn = e.target.closest("[data-detail-tab]");
    if (!tabBtn) return;
    activeDetailTab = tabBtn.getAttribute("data-detail-tab") || "general";
    document.querySelectorAll("#detailsTabs .details-tab").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-detail-tab") === activeDetailTab);
    });
    const paneMap = {
      general: "paneGeneral",
      files: "paneFiles",
      trackers: "paneTrackers",
      peers: "panePeers",
      graph: "paneGraph",
      log: "paneLog"
    };
    document.querySelectorAll(".details-pane").forEach((p) => {
      p.classList.toggle("active", p.id === paneMap[activeDetailTab]);
    });
    const drawer = document.getElementById("detailsDrawer");
    if (drawer.classList.contains("collapsed")) drawer.classList.remove("collapsed");
    renderDetailsDrawer();
  });

  document.getElementById("btnToggleDrawer").addEventListener("click", () => {
    document.getElementById("detailsDrawer").classList.toggle("collapsed");
  });

  // Drawer drag-resize
  (() => {
    const resizer = document.getElementById("detailsResizer");
    const drawer = document.getElementById("detailsDrawer");
    let resizing = false;
    resizer.addEventListener("mousedown", (e) => {
      e.preventDefault();
      resizing = true;
      drawer.classList.remove("collapsed");
    });
    window.addEventListener("mousemove", (e) => {
      if (!resizing) return;
      const newH = Math.max(160, Math.min(window.innerHeight * 0.65, window.innerHeight - e.clientY));
      drawer.style.height = `${Math.round(newH)}px`;
    });
    window.addEventListener("mouseup", () => {
      resizing = false;
    });
  })();

  // Detail General controls
  document.getElementById("btnDetailOpenFolder").addEventListener("click", () => {
    if (selectedHash) sendIpc("open_folder", { hash: selectedHash });
  });
  document.getElementById("btnDetailCopyMagnet").addEventListener("click", () => {
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === selectedHash);
    if (t) copyToClipboard(t.magnet_uri || `magnet:?xt=urn:btih:${t.hash}`);
  });
  document.getElementById("chkDetailSequential").addEventListener("change", (e) => {
    if (selectedHash) sendIpc("set_sequential", { hashes: [selectedHash], value: e.target.checked });
  });
  document.getElementById("chkDetailFirstLast").addEventListener("change", (e) => {
    if (selectedHash) sendIpc("set_first_last_piece", { hashes: [selectedHash], value: e.target.checked });
  });
  document.getElementById("btnApplyDetailLimits").addEventListener("click", () => {
    if (!selectedHash) return;
    const dlKib = Math.max(0, parseInt(document.getElementById("inpDetailDlLimit").value, 10) || 0);
    const ulKib = Math.max(0, parseInt(document.getElementById("inpDetailUlLimit").value, 10) || 0);
    sendIpc("set_torrent_limits", {
      hashes: [selectedHash],
      dl_bps: dlKib > 0 ? dlKib * 1024 : 0,
      up_bps: ulKib > 0 ? ulKib * 1024 : 0
    });
  });

  // Detail Files live priority & stream
  document.getElementById("detailFilesList").addEventListener("change", (e) => {
    if (!selectedHash) return;
    const chk = e.target.closest("[data-file-check]");
    if (chk) {
      const idx = parseInt(chk.getAttribute("data-file-check"), 10);
      sendIpc("set_file_priorities", { hash: selectedHash, ids: [idx], priority: chk.checked ? 2 : 0 });
      return;
    }
    const sel = e.target.closest("[data-file-prio]");
    if (sel) {
      const idx = parseInt(sel.getAttribute("data-file-prio"), 10);
      const prio = parseInt(sel.value, 10) || 0;
      sendIpc("set_file_priorities", { hash: selectedHash, ids: [idx], priority: prio });
    }
  });
  document.getElementById("detailFilesList").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-file-stream]");
    if (!btn || !selectedHash) return;
    const idx = parseInt(btn.getAttribute("data-file-stream"), 10);
    const webPort = (appState && appState.settings && appState.settings.web_port) || 18090;
    const url = `http://127.0.0.1:${webPort}/api/stream/${encodeURIComponent(selectedHash)}/${idx}`;
    sendIpc("open_file_stream", { hash: selectedHash, file_index: idx, url });
  });

  // Detail Trackers & Logs
  document.getElementById("btnAddTracker").addEventListener("click", () => {
    if (!selectedHash) return;
    const raw = document.getElementById("inpAddTracker").value.trim();
    if (!raw) return;
    const urls = raw.split(/\s+/).filter(Boolean);
    sendIpc("add_trackers", { hash: selectedHash, urls });
    document.getElementById("inpAddTracker").value = "";
  });
  document.getElementById("btnBoostTrackers").addEventListener("click", () => {
    if (selectedHash) sendIpc("boost_trackers", { hashes: [selectedHash] });
  });
  document.getElementById("btnReannounce").addEventListener("click", () => {
    if (selectedHash) sendIpc("reannounce", { hashes: [selectedHash] });
  });
  document.getElementById("btnClearLogs").addEventListener("click", () => sendIpc("clear_logs", {}));

  // Add Torrent Modal
  document.querySelectorAll("[data-add-tab]").forEach((btn) => {
    btn.addEventListener("click", () => switchAddModalTab(btn.getAttribute("data-add-tab")));
  });
  document.getElementById("btnPickTorrentFile").addEventListener("click", () => {
    document.getElementById("addFileInput").click();
  });
  document.getElementById("addFileInput").addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    if (file) handleTorrentFileObject(file);
    e.target.value = "";
  });
  document.getElementById("btnBrowseAddPath").addEventListener("click", () => {
    sendIpc("browse_folder", { target: "add_save_path" });
  });
  document.getElementById("addCategory").addEventListener("change", (e) => {
    const name = e.target.value;
    const cat = ((appState && appState.categories) || []).find((c) => c.name === name);
    if (cat && cat.save_path) {
      document.getElementById("addSavePath").value = cat.save_path;
    }
  });
  document.getElementById("addPreviewList").addEventListener("change", updateAddPreviewSummary);
  document.getElementById("btnAddSelectAll").addEventListener("click", () => {
    document.querySelectorAll("[data-add-file-idx]").forEach((c) => { c.checked = true; });
    updateAddPreviewSummary();
  });
  document.getElementById("btnAddSelectNone").addEventListener("click", () => {
    document.querySelectorAll("[data-add-file-idx]").forEach((c) => { c.checked = false; });
    updateAddPreviewSummary();
  });

  document.getElementById("addTorrentForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const savePath = document.getElementById("addSavePath").value.trim() || null;
    const category = document.getElementById("addCategory").value || null;
    const tags = document.getElementById("addTags").value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const paused = !document.getElementById("addStartImmediate").checked;
    const sequential = document.getElementById("addSequential").checked;
    const firstLast = document.getElementById("addFirstLast").checked;

    if (activeAddTab === "file" && pendingTorrentBase64) {
      let onlyFiles = null;
      const fileChecks = document.querySelectorAll("[data-add-file-idx]");
      if (fileChecks.length > 0) {
        const selected = [];
        fileChecks.forEach((chk) => {
          if (chk.checked) selected.push(parseInt(chk.getAttribute("data-add-file-idx"), 10));
        });
        if (selected.length < fileChecks.length) {
          onlyFiles = selected;
        }
      }
      sendIpc("add_torrent_bytes", {
        base64: pendingTorrentBase64,
        save_path: savePath,
        paused,
        category,
        tags,
        only_files: onlyFiles,
        sequential,
        first_last_piece: firstLast,
        skip_checking: false
      });
    } else {
      const urls = document.getElementById("addMagnetInput").value
        .split(/\r?\n/)
        .map((s) => s.trim())
        .filter(Boolean);
      if (urls.length === 0) return;
      sendIpc("add_torrent_url", {
        urls,
        save_path: savePath,
        paused,
        category,
        tags,
        sequential,
        first_last_piece: firstLast,
        skip_checking: false
      });
    }
    document.getElementById("addModal").classList.add("hidden");
  });

  // Settings Modal wiring
  document.getElementById("settingsTabs").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-stab]");
    if (btn) openSettingsModal(btn.getAttribute("data-stab"));
  });

  document.getElementById("themeChips").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-set-theme]");
    if (btn) updateSettingsPatch({ theme: btn.getAttribute("data-set-theme") });
  });
  document.getElementById("accentDots").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-set-accent]");
    if (btn) updateSettingsPatch({ accent: btn.getAttribute("data-set-accent") });
  });
  document.getElementById("fontPills").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-set-font]");
    if (btn) updateSettingsPatch({ font: btn.getAttribute("data-set-font") });
  });

  document.getElementById("setLang").addEventListener("change", (e) => updateSettingsPatch({ language: e.target.value }));
  document.getElementById("setScale").addEventListener("change", (e) => updateSettingsPatch({ ui_scale: e.target.value }));
  document.getElementById("setViewMode").addEventListener("change", (e) => updateSettingsPatch({ view_mode: e.target.value }));
  document.getElementById("setAlwaysOnTop").addEventListener("change", (e) => updateSettingsPatch({ always_on_top: e.target.checked }));

  document.getElementById("btnBrowseDownloadDir").addEventListener("click", () => sendIpc("browse_folder", { target: "set_download_dir" }));
  document.getElementById("btnBrowseWatchDir").addEventListener("click", () => sendIpc("browse_folder", { target: "set_watch_dir" }));
  document.getElementById("setDownloadDir").addEventListener("change", (e) => updateSettingsPatch({ download_dir: e.target.value.trim() }));
  document.getElementById("setWatchDir").addEventListener("change", (e) => updateSettingsPatch({ watch_dir: e.target.value.trim() }));
  document.getElementById("setWatchEnabled").addEventListener("change", (e) => updateSettingsPatch({ watch_enabled: e.target.checked }));
  document.getElementById("setWatchDelete").addEventListener("change", (e) => updateSettingsPatch({ watch_delete_torrent: e.target.checked }));
  document.getElementById("setAutoStart").addEventListener("change", (e) => updateSettingsPatch({ auto_start_torrents: e.target.checked }));
  document.getElementById("setFastresume").addEventListener("change", (e) => updateSettingsPatch({ fastresume: e.target.checked }));
  document.getElementById("setSeqDefault").addEventListener("change", (e) => updateSettingsPatch({ sequential_default: e.target.checked }));
  document.getElementById("setFirstLastDefault").addEventListener("change", (e) => updateSettingsPatch({ first_last_piece_default: e.target.checked }));
  document.getElementById("setAutoBoost").addEventListener("change", (e) => updateSettingsPatch({ auto_boost_trackers: e.target.checked }));
  document.getElementById("setExtraTrackers").addEventListener("change", (e) => {
    const list = e.target.value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
    updateSettingsPatch({ extra_trackers: list });
  });

  // Speed & Queue
  const numChange = (id, key, isFloat) => {
    document.getElementById(id).addEventListener("change", (e) => {
      const val = isFloat ? parseFloat(e.target.value) || 0 : parseInt(e.target.value, 10) || 0;
      updateSettingsPatch({ [key]: Math.max(0, val) });
    });
  };
  numChange("setDlLimit", "dl_limit_kib");
  numChange("setUlLimit", "up_limit_kib");
  numChange("setAltDlLimit", "alt_dl_limit_kib");
  numChange("setAltUlLimit", "alt_up_limit_kib");
  numChange("setSchedFromHour", "schedule_from_hour");
  numChange("setSchedFromMin", "schedule_from_min");
  numChange("setSchedToHour", "schedule_to_hour");
  numChange("setSchedToMin", "schedule_to_min");
  numChange("setMaxActiveDl", "max_active_downloads");
  numChange("setMaxActiveUl", "max_active_uploads");
  numChange("setMaxActiveTotal", "max_active_torrents");
  numChange("setSeedRatioVal", "seed_ratio_limit", true);
  numChange("setSeedTimeVal", "seed_time_limit_mins");

  document.getElementById("setScheduleEnabled").addEventListener("change", (e) => updateSettingsPatch({ schedule_enabled: e.target.checked }));
  document.getElementById("scheduleDaysPills").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-sched-day]");
    if (!btn || !appState || !appState.settings) return;
    const day = parseInt(btn.getAttribute("data-sched-day"), 10);
    const cur = new Set(appState.settings.schedule_days || [0, 1, 2, 3, 4, 5, 6]);
    if (cur.has(day)) cur.delete(day);
    else cur.add(day);
    updateSettingsPatch({ schedule_days: Array.from(cur).sort((a, b) => a - b) });
  });
  document.getElementById("setQueueEnabled").addEventListener("change", (e) => updateSettingsPatch({ queueing_enabled: e.target.checked }));
  document.getElementById("setSeedRatioEnabled").addEventListener("change", (e) => updateSettingsPatch({ seed_ratio_limit_enabled: e.target.checked }));
  document.getElementById("setSeedTimeEnabled").addEventListener("change", (e) => updateSettingsPatch({ seed_time_limit_enabled: e.target.checked }));

  // Network
  numChange("setListenPort", "listen_port");
  numChange("setMaxPeers", "max_peers_per_torrent");
  document.getElementById("setDht").addEventListener("change", (e) => updateSettingsPatch({ enable_dht: e.target.checked }));
  document.getElementById("setPex").addEventListener("change", (e) => updateSettingsPatch({ enable_pex: e.target.checked }));
  document.getElementById("setLsd").addEventListener("change", (e) => updateSettingsPatch({ enable_lsd: e.target.checked }));
  document.getElementById("setUpnp").addEventListener("change", (e) => updateSettingsPatch({ enable_upnp: e.target.checked }));
  document.getElementById("setUtp").addEventListener("change", (e) => updateSettingsPatch({ enable_utp: e.target.checked }));
  document.getElementById("setIpv4Only").addEventListener("change", (e) => updateSettingsPatch({ ipv4_only: e.target.checked }));
  document.getElementById("setDisableUpload").addEventListener("change", (e) => updateSettingsPatch({ disable_upload: e.target.checked }));

  // Mobile & Web
  document.getElementById("setWebEnabled").addEventListener("change", (e) => updateSettingsPatch({ web_enabled: e.target.checked }));
  document.getElementById("setWebAllowLan").addEventListener("change", (e) => updateSettingsPatch({ web_allow_lan: e.target.checked }));
  document.getElementById("setWebBypassLocal").addEventListener("change", (e) => updateSettingsPatch({ web_bypass_localhost: e.target.checked }));
  numChange("setWebPort", "web_port");
  document.getElementById("setWebUser").addEventListener("change", (e) => updateSettingsPatch({ web_username: e.target.value.trim() }));
  document.getElementById("setWebPass").addEventListener("change", (e) => {
    const val = e.target.value;
    if (val) updateSettingsPatch({ web_password: val, web_password_set: true });
  });
  document.getElementById("setWebPin").addEventListener("change", (e) => {
    const val = e.target.value;
    if (val) updateSettingsPatch({ web_pin: val, web_pin_set: true });
  });
  document.getElementById("btnCopyLocalUrl").addEventListener("click", () => copyToClipboard(document.getElementById("txtLocalWebUrl").value));
  document.getElementById("btnOpenLocalUrl").addEventListener("click", () => sendIpc("open_url", { url: document.getElementById("txtLocalWebUrl").value }));
  document.getElementById("btnCopyLanUrl").addEventListener("click", () => copyToClipboard(document.getElementById("txtLanWebUrl").value));
  document.getElementById("btnOpenLanUrl").addEventListener("click", () => sendIpc("open_url", { url: document.getElementById("txtLanWebUrl").value }));

  // MINERVA
  document.getElementById("setMinervaUrl").addEventListener("change", (e) => updateSettingsPatch({ minerva_url: e.target.value.trim() }));
  document.getElementById("setMinervaAutoSync").addEventListener("change", (e) => updateSettingsPatch({ minerva_auto_sync: e.target.checked }));
  document.getElementById("btnMinervaSync").addEventListener("click", () => sendIpc("minerva_sync", {}));
  document.getElementById("btnMinervaTest").addEventListener("click", () => {
    sendIpc("minerva_test", { url: document.getElementById("setMinervaUrl").value.trim() });
  });
  document.getElementById("btnMinervaOpen").addEventListener("click", () => {
    const url = document.getElementById("setMinervaUrl").value.trim() || "http://127.0.0.1:3800";
    sendIpc("open_url", { url });
  });

  // System
  document.getElementById("btnEnableLongPaths").addEventListener("click", () => sendIpc("enable_long_paths", {}));
  document.getElementById("btnAddFirewall").addEventListener("click", () => sendIpc("add_firewall_rules", {}));
  document.getElementById("btnRegisterAssoc").addEventListener("click", () => sendIpc("register_associations", {}));
  document.getElementById("setStartWithWin").addEventListener("change", (e) => updateSettingsPatch({ start_with_windows: e.target.checked }));
  document.getElementById("setStartMinimized").addEventListener("change", (e) => updateSettingsPatch({ start_minimized: e.target.checked }));
  document.getElementById("setCloseToTray").addEventListener("change", (e) => updateSettingsPatch({ close_to_tray: e.target.checked }));
  document.getElementById("setConfirmDelete").addEventListener("change", (e) => updateSettingsPatch({ confirm_delete: e.target.checked }));
  document.getElementById("setNotifyComplete").addEventListener("change", (e) => updateSettingsPatch({ notify_on_complete: e.target.checked }));
  document.getElementById("setCheckUpdates").addEventListener("change", (e) => updateSettingsPatch({ check_updates: e.target.checked }));
  document.getElementById("btnCheckUpdates").addEventListener("click", () => sendIpc("check_updates", {}));

  // Category, Rename/Tag, Delete modals
  document.getElementById("btnBrowseCatPath").addEventListener("click", () => sendIpc("browse_folder", { target: "cat_save_path" }));
  document.getElementById("categoryForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const name = document.getElementById("catNameInput").value.trim();
    const savePath = document.getElementById("catPathInput").value.trim();
    if (!name) return;
    sendIpc("create_category", { name, save_path: savePath });
    document.getElementById("categoryModal").classList.add("hidden");
  });

  document.getElementById("renameForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const mode = document.getElementById("renameMode").value;
    const hash = document.getElementById("renameHash").value;
    const hashes = selectedHashes.size > 0 ? Array.from(selectedHashes) : [hash];
    if (mode === "set_category") {
      sendIpc("set_category", { hashes, category: document.getElementById("renameCategorySelect").value });
    } else if (mode === "add_tag") {
      const tags = document.getElementById("renameInput").value.split(",").map((s) => s.trim()).filter(Boolean);
      sendIpc("add_tags", { hashes, tags });
    } else {
      const name = document.getElementById("renameInput").value.trim();
      if (name) sendIpc("rename_torrent", { hash, name });
    }
    document.getElementById("renameModal").classList.add("hidden");
  });

  document.getElementById("btnConfirmDelete").addEventListener("click", () => {
    const deleteFiles = document.getElementById("chkDeleteFiles").checked;
    sendIpc("delete", { hashes: pendingDeleteHashes, delete_files: deleteFiles });
    pendingDeleteHashes = [];
    document.getElementById("confirmDeleteModal").classList.add("hidden");
  });

  document.querySelectorAll("[data-close-modal]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-close-modal");
      if (id) document.getElementById(id).classList.add("hidden");
    });
  });

  document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop) backdrop.classList.add("hidden");
    });
  });

  // Drag & Drop .torrent files or magnet links
  window.addEventListener("dragenter", (e) => {
    e.preventDefault();
    dragEnterDepth += 1;
    document.getElementById("dropOverlay").classList.remove("hidden");
  });
  window.addEventListener("dragover", (e) => {
    e.preventDefault();
  });
  window.addEventListener("dragleave", (e) => {
    e.preventDefault();
    dragEnterDepth = Math.max(0, dragEnterDepth - 1);
    if (dragEnterDepth === 0) {
      document.getElementById("dropOverlay").classList.add("hidden");
    }
  });
  window.addEventListener("drop", (e) => {
    e.preventDefault();
    dragEnterDepth = 0;
    document.getElementById("dropOverlay").classList.add("hidden");
    const files = e.dataTransfer && e.dataTransfer.files;
    if (files && files.length > 0) {
      handleTorrentFileObject(files[0]);
      return;
    }
    const text = e.dataTransfer && e.dataTransfer.getData("text/plain");
    if (text && (text.includes("magnet:?") || /^https?:\/\//i.test(text.trim()))) {
      openAddModal("magnet", text.trim());
    }
  });

  // Paste magnet link auto-detection
  window.addEventListener("paste", (e) => {
    const active = document.activeElement;
    if (active && (active.tagName === "INPUT" || active.tagName === "TEXTAREA")) return;
    const text = (e.clipboardData && e.clipboardData.getData("text/plain")) || "";
    if (text.trim().startsWith("magnet:?")) {
      e.preventDefault();
      openAddModal("magnet", text.trim());
    }
  });

  // Keyboard Shortcuts: Ctrl+O, Space, Delete, ESC
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closeAllModals();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
      e.preventDefault();
      openAddModal("file");
      return;
    }
    const active = document.activeElement;
    const inInput = active && (active.tagName === "INPUT" || active.tagName === "TEXTAREA" || active.tagName === "SELECT");
    if (inInput) return;

    if (e.code === "Space" && selectedHashes.size > 0) {
      e.preventDefault();
      const t = ((appState && appState.torrents) || []).find((x) => x.hash === selectedHash);
      if (t && isTorrentPaused(t)) {
        sendIpc("resume", { hashes: Array.from(selectedHashes) });
      } else {
        sendIpc("pause", { hashes: Array.from(selectedHashes) });
      }
    } else if (e.key === "Delete" && selectedHashes.size > 0) {
      e.preventDefault();
      requestDeleteTorrents(Array.from(selectedHashes));
    }
  });

  // Periodic detail refresh (paused when hidden to tray) & window resize redraw
  let detailTimerId = null;
  window.__stormUiHidden = false;

  function stopDetailTimer() {
    if (detailTimerId !== null) {
      clearInterval(detailTimerId);
      detailTimerId = null;
    }
  }

  function startDetailTimer() {
    if (detailTimerId !== null || document.hidden || window.__stormUiHidden) return;
    detailTimerId = setInterval(() => {
      if (document.hidden || window.__stormUiHidden) {
        stopDetailTimer();
        return;
      }
      if (selectedHash && !document.getElementById("detailsDrawer").classList.contains("collapsed")) {
        sendIpc("get_torrent_detail", { hash: selectedHash });
      }
    }, 1200);
  }

  window.__stormSetHidden = function (hidden) {
    window.__stormUiHidden = !!hidden;
    if (window.__stormUiHidden) {
      stopDetailTimer();
    } else {
      startDetailTimer();
    }
  };

  document.addEventListener("visibilitychange", () => {
    if (document.hidden || window.__stormUiHidden) {
      stopDetailTimer();
    } else {
      startDetailTimer();
    }
  });

  startDetailTimer();

  window.addEventListener("resize", () => {
    if (appState) {
      renderHeaderAndKpis();
      renderDetailsDrawer();
    }
  });

  // Initial mount handshake
  requestAnimationFrame(() => requestAnimationFrame(() => sendIpc("ui_ready", {})));
})();
