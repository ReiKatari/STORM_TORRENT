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
      no: "Нет",
      tags_label: "Теги",
      edit_tags: "Изменить теги",
      clear_selection: "Снять выделение",
      load_metadata: "Загрузить метаданные",
      no_files_loaded: "Файлы ещё не загружены (вставьте Magnet или выберите .torrent)",
      no_files_matching: "Файлы по фильтру не найдены"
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
      no: "No",
      tags_label: "Tags",
      edit_tags: "Edit Tags",
      clear_selection: "Clear Selection",
      load_metadata: "Load Metadata",
      no_files_loaded: "No files loaded yet (paste Magnet or select .torrent)",
      no_files_matching: "No matching files"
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
  let addModalSourcePath = "";
  let addFileFilterQuery = "";
  let addFilesState = [];
  let addFilteredFiles = [];
  let renamedFilesMap = new Map();
  let editingFileIndex = null;
  let vfileScrollRaf = null;
  let magnetInspectTimer = null;
  let lastInspectedMagnet = "";
  let lastRomFilterStats = null;
  let isShiftHeld = false;
  let selected1garRegions = ["japan", "usa", "europe", "world"];
  const VFILE_ROW_HEIGHT = 34;
  let detailFileFilterQuery = "";
  let pendingDeleteHashes = [];
  let contextTargetHash = null;
  let lastClickedHash = null;
  let lastCompletedSeq = null;
  let lastDiskSpace = { free_bytes: 0, total_bytes: 0 };
  let diskSpaceTimer = null;
  let sidebarDragging = false;
  let clipboardBannerTimer = null;
  let lastPromptedMagnet = "";
  let editTagInitialTags = [];
  let dragEnterDepth = 0;

  const dropdownRegistry = new Map();
  let addTagPicker = null;
  let editTagPicker = null;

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
  // Soft Web Audio Completion Chime, Speed Profiles & Home Category Presets
  // =========================================================================

  function playCompletionChime() {
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      const ctx = new AudioCtx();
      const now = ctx.currentTime;
      const notes = [523.25, 659.25, 783.99];
      notes.forEach((freq, idx) => {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(freq, now + idx * 0.09);
        gain.gain.setValueAtTime(0.0001, now + idx * 0.09);
        gain.gain.exponentialRampToValueAtTime(0.075, now + idx * 0.09 + 0.03);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + idx * 0.09 + 0.42);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now + idx * 0.09);
        osc.stop(now + idx * 0.09 + 0.45);
      });
      setTimeout(() => {
        if (ctx && typeof ctx.close === "function") ctx.close().catch(() => {});
      }, 900);
    } catch (_) {}
  }

  const SPEED_PROFILES = {
    home: { dl_limit_kib: 0, up_limit_kib: 1024, alt_speed_enabled: false },
    gaming: { dl_limit_kib: 2048, up_limit_kib: 256, alt_speed_enabled: false },
    turbo: { dl_limit_kib: 0, up_limit_kib: 0, alt_speed_enabled: false }
  };

  function applySpeedProfile(profileId) {
    const preset = SPEED_PROFILES[profileId];
    if (!preset) return;
    updateSettingsPatch(preset);
  }

  function syncSpeedProfileButtons(settings) {
    const s = settings || {};
    const dl = Number(s.dl_limit_kib || 0);
    const ul = Number(s.up_limit_kib || 0);
    const alt = !!s.alt_speed_enabled;
    document.querySelectorAll("[data-speed-profile]").forEach((btn) => {
      const id = btn.getAttribute("data-speed-profile");
      const p = SPEED_PROFILES[id];
      const match = !!p && !alt && dl === p.dl_limit_kib && ul === p.up_limit_kib;
      btn.classList.toggle("active", match);
    });
  }

  function joinSavePath(baseDir, folderName) {
    const clean = String(baseDir || "").trim().replace(/[\\/]+$/, "");
    if (!clean) return "";
    const sep = clean.includes("/") && !clean.includes("\\") ? "/" : "\\";
    return `${clean}${sep}${folderName}`;
  }

  function createHomeCategoriesPreset() {
    const baseDir = (appState && appState.settings && appState.settings.download_dir) || "";
    const keys = [
      "preset_cat_games",
      "preset_cat_movies",
      "preset_cat_music",
      "preset_cat_software",
      "preset_cat_books",
      "preset_cat_archives"
    ];
    const presets = keys.map((k) => {
      const name = tr(k);
      return { name, save_path: joinSavePath(baseDir, name) };
    });
    sendIpc("create_preset_categories", { presets });
    window.__stormToast("success", tr("preset_categories_btn"));
  }

  // =========================================================================
  // Custom Styled Dropdown Controller (.storm-dd)
  // =========================================================================

  function closeAllCustomPopups(exceptRoot) {
    dropdownRegistry.forEach((ctrl) => {
      if (ctrl.root !== exceptRoot) ctrl.close();
    });
    [addTagPicker, editTagPicker].forEach((picker) => {
      if (picker && picker.root !== exceptRoot) picker.close();
    });
    const datMenu = document.getElementById("addDatMenu");
    if (datMenu && (!exceptRoot || !datMenu.closest(".storm-dd") || datMenu.closest(".storm-dd") !== exceptRoot)) {
      datMenu.classList.add("hidden");
    }
  }

  function pruneDetachedDropdowns() {
    dropdownRegistry.forEach((ctrl, sel) => {
      if (!document.body.contains(sel)) {
        if (ctrl.root && ctrl.root.parentNode) ctrl.root.remove();
        dropdownRegistry.delete(sel);
      }
    });
  }

  function upgradeDropdown(selectEl, opts = {}) {
    if (!selectEl) return null;
    if (dropdownRegistry.has(selectEl)) {
      const existing = dropdownRegistry.get(selectEl);
      existing.sync();
      return existing;
    }

    selectEl.classList.add("hidden");

    const root = document.createElement("div");
    root.className = "storm-dd";
    if (opts.inline) root.classList.add("inline");
    if (opts.compact) root.classList.add("compact");

    const trigger = document.createElement("button");
    trigger.type = "button";
    trigger.className = "storm-dd-trigger";
    trigger.setAttribute("aria-haspopup", "listbox");
    trigger.setAttribute("aria-expanded", "false");

    const valSpan = document.createElement("span");
    valSpan.className = "storm-dd-value";

    const chevron = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    chevron.setAttribute("viewBox", "0 0 16 16");
    chevron.setAttribute("fill", "none");
    chevron.setAttribute("stroke", "currentColor");
    chevron.setAttribute("stroke-width", "1.9");
    chevron.setAttribute("stroke-linecap", "round");
    chevron.setAttribute("stroke-linejoin", "round");
    chevron.classList.add("storm-dd-chevron");
    chevron.innerHTML = '<path d="M4 6l4 4 4-4"/>';

    trigger.appendChild(valSpan);
    trigger.appendChild(chevron);

    const menu = document.createElement("div");
    menu.className = "storm-dd-menu hidden";
    menu.setAttribute("role", "listbox");

    root.appendChild(trigger);
    root.appendChild(menu);
    selectEl.insertAdjacentElement("afterend", root);

    let isOpen = false;

    function checkFlipUp() {
      root.classList.remove("drop-up");
      const rect = root.getBoundingClientRect();
      const scrollParent = root.closest(".modal-card, .details-body, .main-scroll");
      const bottomBound = scrollParent
        ? Math.min(window.innerHeight, scrollParent.getBoundingClientRect().bottom)
        : window.innerHeight;
      const topBound = scrollParent
        ? Math.max(0, scrollParent.getBoundingClientRect().top)
        : 0;
      const spaceBelow = bottomBound - rect.bottom;
      const spaceAbove = rect.top - topBound;
      const menuH = Math.min(260, menu.scrollHeight || 180);
      if (spaceBelow < menuH + 10 && spaceAbove > spaceBelow) {
        root.classList.add("drop-up");
      }
    }

    function open() {
      if (selectEl.disabled) return;
      closeAllCustomPopups(root);
      sync();
      menu.classList.remove("hidden");
      root.classList.add("open");
      trigger.setAttribute("aria-expanded", "true");
      isOpen = true;
      checkFlipUp();
      const activeItem = menu.querySelector(".storm-dd-item.active") || menu.querySelector(".storm-dd-item");
      if (activeItem) {
        requestAnimationFrame(() => activeItem.scrollIntoView({ block: "nearest" }));
      }
    }

    function close() {
      if (!isOpen) return;
      menu.classList.add("hidden");
      root.classList.remove("open", "drop-up");
      trigger.setAttribute("aria-expanded", "false");
      isOpen = false;
    }

    function sync() {
      const options = Array.from(selectEl.options || []);
      const curVal = selectEl.value;
      const activeOpt = options.find((o) => o.value === curVal) || options[0];
      valSpan.textContent = activeOpt ? activeOpt.textContent : "";

      menu.innerHTML = "";
      options.forEach((opt) => {
        const item = document.createElement("button");
        item.type = "button";
        item.className = "storm-dd-item";
        const isSel = opt.value === curVal;
        if (isSel) item.classList.add("active", "selected");
        item.setAttribute("role", "option");
        item.setAttribute("aria-selected", isSel ? "true" : "false");
        item.setAttribute("data-dd-val", opt.value);

        const lbl = document.createElement("span");
        lbl.textContent = opt.textContent;
        lbl.style.overflow = "hidden";
        lbl.style.textOverflow = "ellipsis";
        lbl.style.whiteSpace = "nowrap";

        const chk = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        chk.setAttribute("viewBox", "0 0 16 16");
        chk.setAttribute("fill", "none");
        chk.setAttribute("stroke", "currentColor");
        chk.setAttribute("stroke-width", "2.2");
        chk.setAttribute("stroke-linecap", "round");
        chk.setAttribute("stroke-linejoin", "round");
        chk.classList.add("storm-dd-check");
        chk.innerHTML = '<path d="M3.5 8.5l3 3 6-6.5"/>';

        item.appendChild(lbl);
        item.appendChild(chk);
        item.addEventListener("click", (e) => {
          e.stopPropagation();
          selectEl.value = opt.value;
          selectEl.dispatchEvent(new Event("change", { bubbles: true }));
          sync();
          close();
          trigger.focus();
        });
        menu.appendChild(item);
      });

      if (opts.actionLabel && typeof opts.onAction === "function") {
        const div = document.createElement("div");
        div.className = "storm-dd-divider";
        menu.appendChild(div);

        const actBtn = document.createElement("button");
        actBtn.type = "button";
        actBtn.className = "storm-dd-action";
        actBtn.textContent = typeof opts.actionLabel === "function" ? opts.actionLabel() : opts.actionLabel;
        actBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          close();
          opts.onAction();
        });
        menu.appendChild(actBtn);
      }
    }

    trigger.addEventListener("click", (e) => {
      e.stopPropagation();
      if (isOpen) close();
      else open();
    });

    trigger.addEventListener("keydown", (e) => {
      if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        if (!isOpen) {
          open();
          const first = menu.querySelector(".storm-dd-item.active") || menu.querySelector(".storm-dd-item");
          if (first) first.focus();
        } else {
          close();
        }
      } else if (e.key === "Escape" && isOpen) {
        e.preventDefault();
        e.stopPropagation();
        close();
      }
    });

    menu.addEventListener("keydown", (e) => {
      const items = Array.from(menu.querySelectorAll(".storm-dd-item, .storm-dd-action"));
      const idx = items.indexOf(document.activeElement);
      if (e.key === "ArrowDown") {
        e.preventDefault();
        const next = items[(idx + 1) % Math.max(1, items.length)];
        if (next) next.focus();
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        const prev = items[(idx - 1 + items.length) % Math.max(1, items.length)];
        if (prev) prev.focus();
      } else if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        close();
        trigger.focus();
      }
    });

    const instance = { root, trigger, menu, selectEl, sync, open, close };
    dropdownRegistry.set(selectEl, instance);
    sync();
    return instance;
  }

  function syncAllDropdowns() {
    pruneDetachedDropdowns();
    dropdownRegistry.forEach((ctrl) => ctrl.sync());
  }

  // =========================================================================
  // Chip-Based Multi-Select Tag Picker (.tag-picker)
  // =========================================================================

  function createTagPicker(containerId, onChange) {
    const root = document.getElementById(containerId);
    if (!root) return null;

    let selectedTags = [];
    let isOpen = false;

    root.innerHTML = `
      <div class="tag-picker-trigger" tabindex="0" role="button" aria-expanded="false">
        <div class="tag-chips-wrap"></div>
        <svg class="storm-dd-chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
          <path d="M4 6l4 4 4-4"/>
        </svg>
      </div>
      <div class="tag-picker-menu hidden">
        <div class="tag-options-list"></div>
        <div class="tag-picker-create">
          <input class="storm-input" type="text"/>
          <button class="btn-3d btn-primary" type="button"></button>
        </div>
      </div>`;

    const trigger = root.querySelector(".tag-picker-trigger");
    const chipsWrap = root.querySelector(".tag-chips-wrap");
    const menu = root.querySelector(".tag-picker-menu");
    const optionsList = root.querySelector(".tag-options-list");
    const newInput = root.querySelector(".tag-picker-create input");
    const addBtn = root.querySelector(".tag-picker-create button");

    function getAllKnownTags() {
      const set = new Set((appState && appState.tags) || []);
      const torrents = (appState && appState.torrents) || [];
      for (let i = 0; i < torrents.length; i += 1) {
        const tt = torrents[i].tags || [];
        for (let j = 0; j < tt.length; j += 1) set.add(tt[j]);
      }
      for (let i = 0; i < selectedTags.length; i += 1) set.add(selectedTags[i]);
      return Array.from(set).sort((a, b) => a.localeCompare(b));
    }

    function renderChips() {
      if (selectedTags.length === 0) {
        chipsWrap.innerHTML = `<span class="tag-picker-placeholder">${escapeHtml(tr("tags_placeholder_picker"))}</span>`;
      } else {
        chipsWrap.innerHTML = selectedTags
          .map((t) => `
            <span class="tag-chip">
              <span class="tag-chip-label">${escapeHtml(t)}</span>
              <button class="tag-chip-remove" data-remove-tag="${escapeHtml(t)}" type="button" aria-label="Remove">×</button>
            </span>`)
          .join("");
      }
    }

    function renderMenu() {
      newInput.placeholder = tr("new_tag_placeholder");
      addBtn.textContent = tr("add_tag_btn");
      const all = getAllKnownTags();
      if (all.length === 0) {
        optionsList.innerHTML = `<div class="tag-picker-empty">${escapeHtml(tr("no_tags_yet"))}</div>`;
      } else {
        optionsList.innerHTML = all
          .map((tag) => {
            const sel = selectedTags.includes(tag);
            return `
              <button class="tag-option ${sel ? "selected" : ""}" data-opt-tag="${escapeHtml(tag)}" type="button">
                <span class="tag-option-check">${sel ? "✓" : ""}</span>
                <span>${escapeHtml(tag)}</span>
              </button>`;
          })
          .join("");
      }
    }

    function checkFlipUp() {
      root.classList.remove("drop-up");
      const rect = root.getBoundingClientRect();
      const scrollParent = root.closest(".modal-card");
      const bottomBound = scrollParent
        ? Math.min(window.innerHeight, scrollParent.getBoundingClientRect().bottom)
        : window.innerHeight;
      const spaceBelow = bottomBound - rect.bottom;
      if (spaceBelow < 220 && rect.top > spaceBelow) {
        root.classList.add("drop-up");
      }
    }

    function open() {
      closeAllCustomPopups(root);
      renderMenu();
      menu.classList.remove("hidden");
      root.classList.add("open");
      trigger.setAttribute("aria-expanded", "true");
      isOpen = true;
      checkFlipUp();
    }

    function close() {
      if (!isOpen) return;
      menu.classList.add("hidden");
      root.classList.remove("open", "drop-up");
      trigger.setAttribute("aria-expanded", "false");
      isOpen = false;
    }

    function setTags(list) {
      const seen = new Set();
      selectedTags = [];
      (Array.isArray(list) ? list : []).forEach((item) => {
        const clean = String(item || "").trim();
        if (clean && !seen.has(clean)) {
          seen.add(clean);
          selectedTags.push(clean);
        }
      });
      renderChips();
      if (isOpen) renderMenu();
    }

    function toggleTag(tag) {
      if (selectedTags.includes(tag)) {
        selectedTags = selectedTags.filter((x) => x !== tag);
      } else {
        selectedTags.push(tag);
      }
      renderChips();
      renderMenu();
      if (typeof onChange === "function") onChange(selectedTags.slice());
    }

    function createAndSelectFromInput() {
      const parts = newInput.value.split(",").map((s) => s.trim()).filter(Boolean);
      if (parts.length === 0) return;
      sendIpc("tag_action", { action: "create", tags: parts });
      if (appState) {
        const cur = new Set(appState.tags || []);
        parts.forEach((p) => cur.add(p));
        appState.tags = Array.from(cur);
      }
      parts.forEach((p) => {
        if (!selectedTags.includes(p)) selectedTags.push(p);
      });
      newInput.value = "";
      renderChips();
      renderMenu();
      if (typeof onChange === "function") onChange(selectedTags.slice());
    }

    trigger.addEventListener("click", (e) => {
      const rem = e.target.closest("[data-remove-tag]");
      if (rem) {
        e.stopPropagation();
        const tag = rem.getAttribute("data-remove-tag");
        selectedTags = selectedTags.filter((x) => x !== tag);
        renderChips();
        if (isOpen) renderMenu();
        if (typeof onChange === "function") onChange(selectedTags.slice());
        return;
      }
      e.stopPropagation();
      if (isOpen) close();
      else open();
    });

    trigger.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        if (isOpen) close();
        else open();
      } else if (e.key === "Escape" && isOpen) {
        e.preventDefault();
        e.stopPropagation();
        close();
      }
    });

    menu.addEventListener("click", (e) => {
      e.stopPropagation();
      const opt = e.target.closest("[data-opt-tag]");
      if (opt) {
        toggleTag(opt.getAttribute("data-opt-tag"));
      }
    });

    addBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      createAndSelectFromInput();
    });

    newInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        e.stopPropagation();
        createAndSelectFromInput();
      } else if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        close();
        trigger.focus();
      }
    });

    renderChips();

    return {
      root,
      open,
      close,
      setTags,
      getTags: () => selectedTags.slice(),
      refresh: () => {
        renderChips();
        if (isOpen) renderMenu();
      }
    };
  }

  // =========================================================================
  // Modals: Resizable / Draggable Support + Safe Viewport Clamping
  // =========================================================================

  function restoreModalSize(backdropId) {
    const backdrop = document.getElementById(backdropId);
    if (!backdrop) return;
    const card = backdrop.querySelector(".modal-card");
    if (!card) return;

    // Reset drag-fixed positioning so modal opens neatly centered
    card.style.position = "";
    card.style.left = "";
    card.style.top = "";
    card.style.margin = "";

    const raw = localStorage.getItem(`storm_modal_size_${backdropId}`);
    if (raw) {
      try {
        const saved = JSON.parse(raw);
        const minW = card.classList.contains("modal-sm") ? 340 : 420;
        const minH = 220;
        const maxW = Math.max(minW, window.innerWidth - 24);
        const maxH = Math.max(minH, window.innerHeight - 24);
        if (saved && typeof saved.width === "number" && saved.width > 0) {
          card.style.width = `${Math.round(Math.max(minW, Math.min(maxW, saved.width)))}px`;
        }
        if (saved && typeof saved.height === "number" && saved.height > 0) {
          card.style.height = `${Math.round(Math.max(minH, Math.min(maxH, saved.height)))}px`;
        }
      } catch (_) {}
    }
  }

  function initResizableDraggableModals() {
    document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
      const card = backdrop.querySelector(".modal-card");
      if (!card) return;
      const modalId = backdrop.id || "modal";

      ["n", "s", "e", "w", "nw", "ne", "sw", "se"].forEach((dir) => {
        if (!card.querySelector(`.modal-resize-${dir}`)) {
          const handle = document.createElement("div");
          handle.className = `modal-resize-${dir}`;
          handle.setAttribute("data-modal-resize", dir);
          card.appendChild(handle);
        }
      });

      const header = card.querySelector(".modal-head, .modal-header");
      if (header && !header.dataset.dragBound) {
        header.dataset.dragBound = "1";
        header.addEventListener("mousedown", (e) => {
          if (e.button !== 0) return;
          if (e.target.closest("button, input, select, a")) return;
          e.preventDefault();
          const rect = card.getBoundingClientRect();
          card.style.position = "fixed";
          card.style.margin = "0";
          card.style.left = `${rect.left}px`;
          card.style.top = `${rect.top}px`;
          card.style.width = `${rect.width}px`;
          card.style.height = `${rect.height}px`;

          const startX = e.clientX;
          const startY = e.clientY;
          const origLeft = rect.left;
          const origTop = rect.top;

          function onMove(ev) {
            const dx = ev.clientX - startX;
            const dy = ev.clientY - startY;
            const minLeft = 120 - rect.width;
            const maxLeft = window.innerWidth - 120;
            const maxTop = window.innerHeight - 56;
            const nextLeft = Math.max(minLeft, Math.min(maxLeft, origLeft + dx));
            const nextTop = Math.max(8, Math.min(maxTop, origTop + dy));
            card.style.left = `${Math.round(nextLeft)}px`;
            card.style.top = `${Math.round(nextTop)}px`;
          }

          function onUp() {
            window.removeEventListener("mousemove", onMove);
            window.removeEventListener("mouseup", onUp);
          }

          window.addEventListener("mousemove", onMove);
          window.addEventListener("mouseup", onUp);
        });
      }

      if (!card.dataset.resizeBound) {
        card.dataset.resizeBound = "1";
        card.addEventListener("mousedown", (e) => {
          const handle = e.target.closest("[data-modal-resize]");
          if (!handle || e.button !== 0) return;
          e.preventDefault();
          e.stopPropagation();

          const dir = handle.getAttribute("data-modal-resize");
          const rect = card.getBoundingClientRect();
          card.classList.add("is-resizing");
          card.style.position = "fixed";
          card.style.margin = "0";
          card.style.left = `${rect.left}px`;
          card.style.top = `${rect.top}px`;
          card.style.width = `${rect.width}px`;
          card.style.height = `${rect.height}px`;

          const startX = e.clientX;
          const startY = e.clientY;
          const minW = card.classList.contains("modal-sm") ? 340 : 420;
          const minH = 220;

          function onMove(ev) {
            const dx = ev.clientX - startX;
            const dy = ev.clientY - startY;
            let newW = rect.width;
            let newH = rect.height;
            let newLeft = rect.left;
            let newTop = rect.top;

            if (dir.includes("e")) {
              const maxW = window.innerWidth - rect.left - 8;
              newW = Math.max(minW, Math.min(maxW, rect.width + dx));
            }
            if (dir.includes("w")) {
              const maxLeft = rect.right - minW;
              newLeft = Math.max(8, Math.min(maxLeft, rect.left + dx));
              newW = rect.right - newLeft;
            }
            if (dir.includes("s")) {
              const maxH = window.innerHeight - rect.top - 8;
              newH = Math.max(minH, Math.min(maxH, rect.height + dy));
            }
            if (dir.includes("n")) {
              const maxTop = rect.bottom - minH;
              newTop = Math.max(8, Math.min(maxTop, rect.top + dy));
              newH = rect.bottom - newTop;
            }

            card.style.left = `${Math.round(newLeft)}px`;
            card.style.top = `${Math.round(newTop)}px`;
            card.style.width = `${Math.round(newW)}px`;
            card.style.height = `${Math.round(newH)}px`;
            if (modalId === "addModal" && typeof renderVirtualFiles === "function") {
              renderVirtualFiles();
            }
          }

          function onUp() {
            window.removeEventListener("mousemove", onMove);
            window.removeEventListener("mouseup", onUp);
            card.classList.remove("is-resizing");
            const finalRect = card.getBoundingClientRect();
            try {
              localStorage.setItem(
                `storm_modal_size_${modalId}`,
                JSON.stringify({ width: Math.round(finalRect.width), height: Math.round(finalRect.height) })
              );
            } catch (_) {}
            if (modalId === "addModal" && typeof renderVirtualFiles === "function") {
              renderVirtualFiles();
            }
          }

          window.addEventListener("mousemove", onMove);
          window.addEventListener("mouseup", onUp);
        });
      }
    });

    // Restore & bind draggable splitter between left/right columns of #addModal
    const addBody = document.querySelector("#addModal .add-v2-body");
    const splitter = document.getElementById("addModalSplitter");
    const applyAddSidebarWidth = (px) => {
      if (!addBody) return;
      const clamped = Math.max(240, Math.min(460, Math.round(px)));
      addBody.style.setProperty("--add-modal-sidebar-w", `${clamped}px`);
    };
    try {
      const savedSplit = parseInt(localStorage.getItem("storm_add_modal_sidebar_w") || "", 10);
      if (savedSplit >= 240 && savedSplit <= 460) {
        applyAddSidebarWidth(savedSplit);
      }
    } catch (_) {}

    if (splitter && addBody && !splitter.dataset.bound) {
      splitter.dataset.bound = "1";
      splitter.addEventListener("mousedown", (e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        const bodyRect = addBody.getBoundingClientRect();
        const padLeft = parseFloat(getComputedStyle(addBody).paddingLeft) || 18;
        splitter.classList.add("dragging");
        const onMove = (ev) => {
          const w = ev.clientX - bodyRect.left - padLeft;
          applyAddSidebarWidth(w);
        };
        const onUp = () => {
          window.removeEventListener("mousemove", onMove);
          window.removeEventListener("mouseup", onUp);
          splitter.classList.remove("dragging");
          const cur = parseInt(addBody.style.getPropertyValue("--add-modal-sidebar-w") || "296", 10);
          try {
            if (cur >= 240 && cur <= 460) {
              localStorage.setItem("storm_add_modal_sidebar_w", String(cur));
            }
          } catch (_) {}
        };
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      });
      splitter.addEventListener("dblclick", () => {
        applyAddSidebarWidth(296);
        try { localStorage.removeItem("storm_add_modal_sidebar_w"); } catch (_) {}
      });
    }

    const resetBtn = document.getElementById("btnResetAddModalSize");
    if (resetBtn && !resetBtn.dataset.bound) {
      resetBtn.dataset.bound = "1";
      resetBtn.addEventListener("click", () => {
        const card = document.querySelector("#addModal .modal-card");
        if (card) {
          card.style.position = "";
          card.style.margin = "";
          card.style.left = "";
          card.style.top = "";
          card.style.width = "";
          card.style.height = "";
        }
        applyAddSidebarWidth(296);
        try {
          localStorage.removeItem("storm_modal_size_addModal");
          localStorage.removeItem("storm_add_modal_sidebar_w");
        } catch (_) {}
        if (typeof renderVirtualFiles === "function") {
          requestAnimationFrame(() => renderVirtualFiles());
        }
      });
    }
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
    const dense = settings.ui_density === "compact";
    const isMax = document.body.classList.contains("is-maximized");
    document.body.className = `theme-${theme}${compact ? " compact-mode" : ""}${dense ? " density-compact" : ""}${isMax ? " is-maximized" : ""}`;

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

    if (!sidebarDragging && settings.sidebar_width) {
      const sw = Math.max(190, Math.min(440, Number(settings.sidebar_width) || 266));
      document.documentElement.style.setProperty("--sidebar-width", `${sw}px`);
    }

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
    document.getElementById("addMagnetInput").placeholder = tr("add_magnet_placeholder");
    const customNameInp = document.getElementById("addCustomName");
    if (customNameInp) customNameInp.placeholder = tr("custom_name_placeholder");
    const incPathInp = document.getElementById("addIncompletePath");
    if (incPathInp) incPathInp.placeholder = tr("incomplete_path_placeholder");
    const btnInspectMag = document.getElementById("btnInspectMagnet");
    if (btnInspectMag) btnInspectMag.textContent = trEx("load_metadata");
    const infoHashEl = document.getElementById("addInfoHash");
    if (infoHashEl) infoHashEl.title = trEx("copy_hash");
    const addFilterInp = document.getElementById("addFileFilterInput");
    if (addFilterInp) addFilterInp.placeholder = tr("filter_files_placeholder");
    const detFilterInp = document.getElementById("detailFileFilterInput");
    if (detFilterInp) detFilterInp.placeholder = tr("filter_files_placeholder");
    const sideNewTagInp = document.getElementById("inpSidebarNewTag");
    if (sideNewTagInp) sideNewTagInp.placeholder = tr("new_tag_placeholder");

    document.getElementById("btnTitleAltSpeed").title = tr("speed_limit_toggle");
    document.getElementById("btnTitleAdd").title = tr("add_torrent");
    document.getElementById("btnCompact").title = tr("tip_compact");
    document.getElementById("btnSettings").title = tr("tip_settings");
    document.getElementById("btnWinMin").title = tr("tip_min");
    document.getElementById("btnWinMax").title = tr("tip_max");
    document.getElementById("btnWinClose").title = tr("tip_close");
    const btnPresetCat = document.getElementById("btnPresetCategories");
    if (btnPresetCat) btnPresetCat.title = tr("preset_categories_btn");
    const btnCreateCat = document.getElementById("btnCreateCategory");
    if (btnCreateCat) btnCreateCat.title = trEx("create_category");
    const btnCreateTag = document.getElementById("btnCreateTag");
    if (btnCreateTag) btnCreateTag.title = trEx("add_tag");
    const btnAddInlineCat = document.getElementById("btnAddInlineCat");
    if (btnAddInlineCat) btnAddInlineCat.title = trEx("create_category");

    // Extra bilingual labels
    const map = [
      ["lblSidebarTags", "sidebar_tags"],
      ["lblAddTags", "tags_label"],
      ["lblRenameTags", "tags_label"],
      ["lblHealthRam", "health_ram"],
      ["lblKpiTraffic", "kpi_traffic"],
      ["lblDetailFirstLast", "detail_first_last"],
      ["lblDetailLimits", "detail_limits"],
      ["lblBoostTrackers", "boost_trackers"],
      ["lblReannounce", "reannounce"],
      ["ctxCopyHash", "copy_hash"],
      ["ctxRename", "rename"],
      ["ctxSetCategory", "set_category"],
      ["ctxAddTag", "edit_tags"],
      ["ctxBoostTrackers", "boost_trackers"],
      ["lblCategoryModalTitle", "create_category"],
      ["tabAddFileSource", "add_file_source"],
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
    syncAllDropdowns();
    if (addTagPicker) addTagPicker.refresh();
    if (editTagPicker) editTagPicker.refresh();
    updateAddModalTitle();
    updateAddSelectedStats();
    updateAddRomSavingsBadge();
    renderVirtualFiles();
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
    const ver = appState.version || "1.2.2";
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
    syncSpeedProfileButtons(s);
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
              <div class="cat-item-actions">
                <button class="btn-icon-sm" data-edit-cat="${escapeHtml(c.name)}" type="button" title="${escapeHtml(tr("edit_category"))}">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>
                </button>
                <button class="btn-icon-sm danger" data-delete-cat="${escapeHtml(c.name)}" type="button" title="${escapeHtml(tr("btn_delete"))}">
                  <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M4 4l8 8M12 4l-8 8"/></svg>
                </button>
              </div>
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
          return `
            <div class="sidebar-tag-chip ${isAct ? "active" : ""}" data-select-tag="${escapeHtml(tag)}" role="button" tabindex="0">
              <span>${escapeHtml(tag)} (${cnt})</span>
              <button class="sidebar-tag-del" data-delete-tag="${escapeHtml(tag)}" type="button" title="${escapeHtml(tr("btn_delete"))}">×</button>
            </div>`;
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

  function renderBulkSelectionBar() {
    const bar = document.getElementById("bulkSelectionBar");
    if (!bar) return;
    if (selectedHashes.size > 1) {
      bar.classList.remove("hidden");
      document.getElementById("bulkSelectedText").textContent = `${tr("multi_selected_count")}: ${selectedHashes.size}`;
    } else {
      bar.classList.add("hidden");
    }
  }

  function renderToolbarState() {
    const s = (appState && appState.settings) || {};
    const sortSel = document.getElementById("sortSelect");
    if (sortSel && sortSel.value !== (s.sort_by || "added")) {
      sortSel.value = s.sort_by || "added";
    }
    const sortCtrl = dropdownRegistry.get(sortSel);
    if (sortCtrl) sortCtrl.sync();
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
    renderBulkSelectionBar();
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
      const isHome = totalCount === 0;
      emptyEl.classList.toggle("home-empty-card", isHome);
      document.getElementById("emptyTitle").textContent = isHome ? tr("home_welcome_title") : tr("empty_filter_title");
      document.getElementById("emptyDesc").textContent = isHome ? tr("home_welcome_sub") : tr("empty_filter_desc");
      const quickEl = document.getElementById("homeQuickLinks");
      if (quickEl) quickEl.classList.toggle("hidden", !isHome);
      const shortEl = document.getElementById("homeShortcuts");
      if (shortEl) shortEl.classList.toggle("hidden", !isHome);
      lastRenderedOrderKey = "";
      return;
    }

    emptyEl.classList.add("hidden");
    const orderKey = list.map((t) => t.hash).join("|");
    const isMulti = selectedHashes.size > 1;
    const rowClass = (h) => `${selectedHashes.has(h) ? "selected" : ""}${isMulti && selectedHashes.has(h) ? " multi-selected" : ""}`.trim();

    if (viewMode === "table") {
      cardsEl.classList.add("hidden");
      tableWrapEl.classList.remove("hidden");
      if (lastRenderedOrderKey !== orderKey || lastRenderedViewMode !== "table") {
        tableBodyEl.innerHTML = list
          .map((t) => `<tr data-hash="${escapeHtml(t.hash)}" class="${rowClass(t.hash)}">${tableRowInnerHtml(t)}</tr>`)
          .join("");
      } else {
        const rows = tableBodyEl.querySelectorAll("tr[data-hash]");
        for (let i = 0; i < list.length; i += 1) {
          const row = rows[i];
          const t = list[i];
          if (row) {
            row.classList.toggle("selected", selectedHashes.has(t.hash));
            row.classList.toggle("multi-selected", isMulti && selectedHashes.has(t.hash));
            row.innerHTML = tableRowInnerHtml(t);
          }
        }
      }
    } else {
      tableWrapEl.classList.add("hidden");
      cardsEl.classList.remove("hidden");
      if (lastRenderedOrderKey !== orderKey || lastRenderedViewMode !== "cards") {
        cardsEl.innerHTML = list
          .map((t) => `<article class="torrent-card ${rowClass(t.hash)}" data-hash="${escapeHtml(t.hash)}">${cardInnerHtml(t)}</article>`)
          .join("");
      } else {
        const cards = cardsEl.querySelectorAll(".torrent-card[data-hash]");
        for (let i = 0; i < list.length; i += 1) {
          const card = cards[i];
          const t = list[i];
          if (card) {
            card.classList.toggle("selected", selectedHashes.has(t.hash));
            card.classList.toggle("multi-selected", isMulti && selectedHashes.has(t.hash));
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
            const label = f.relative_path || f.name || "";
            return `
              <div class="file-row-ext" data-detail-file-name="${escapeHtml(label.toLowerCase())}">
                <input class="storm-checkbox" type="checkbox" data-file-check="${f.index}" ${f.included ? "checked" : ""}/>
                <span class="file-name" title="${escapeHtml(f.relative_path)}">${escapeHtml(label)}</span>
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
        pruneDetachedDropdowns();
        filesEl.querySelectorAll(".file-priority-select").forEach((sel) => {
          upgradeDropdown(sel, { compact: true });
        });
        applyDetailFileFilter();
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

  function applyDetailFileFilter() {
    const q = detailFileFilterQuery.trim().toLowerCase();
    document.querySelectorAll("#detailFilesList .file-row-ext").forEach((row) => {
      const name = row.getAttribute("data-detail-file-name") || "";
      row.classList.toggle("hidden", !!q && !name.includes(q));
    });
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
    document.getElementById("setUiDensity").value = s.ui_density || "comfortable";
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

    document.getElementById("setDeleteSourceOnAdd").checked = !!s.delete_source_torrent_on_add;
    document.getElementById("setDeleteSourceOnCancel").checked = !!s.delete_source_torrent_on_cancel;
    document.getElementById("setSaveTorrentBackup").checked = !!s.save_torrent_backup_copy;
    document.getElementById("setPreventSleep").checked = s.prevent_sleep_while_active !== false;
    document.getElementById("setClipboardMagnetWatch").checked = s.clipboard_magnet_watch !== false;
    document.getElementById("setSoundOnComplete").checked = s.sound_on_complete !== false;
    const setSkipAddDlg = document.getElementById("setSkipAddDialog");
    if (setSkipAddDlg) setSkipAddDlg.checked = !!s.skip_add_dialog;
    document.getElementById("setOnAllComplete").value = s.on_all_complete_action || "notify";

    // Speed & Queue tab
    syncSpeedProfileButtons(s);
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

    const ver = appState.version || "1.2.2";
    document.getElementById("badgeSystemVersion").textContent = `STORM TORRENT ${ver}`;
    const upd = appState.update_info || {};
    document.getElementById("lblUpdateStatusText").textContent = upd.update_available && upd.latest_version
      ? `${trEx("update_available")}: ${upd.latest_version}`
      : (upd.checked_at ? trEx("up_to_date") : "");
    syncAllDropdowns();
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
    restoreModalSize("settingsModal");
    document.getElementById("settingsModal").classList.remove("hidden");
  }

  function populateAddCategorySelect(selectedVal) {
    const sel = document.getElementById("addCategory");
    const prev = selectedVal !== undefined ? selectedVal : sel.value;
    const cats = (appState && appState.categories) || [];
    sel.innerHTML = `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
      cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
    if (prev && cats.some((c) => c.name === prev)) {
      sel.value = prev;
    } else {
      sel.value = "";
    }
    const dd = dropdownRegistry.get(sel);
    if (dd) dd.sync();
  }

  function openInlineCategoryCreator() {
    const box = document.getElementById("addInlineCatBox");
    if (!box) return;
    document.getElementById("addInlineCatName").value = "";
    document.getElementById("addInlineCatPath").value = document.getElementById("addSavePath").value.trim()
      || (appState && appState.settings && appState.settings.download_dir) || "";
    box.classList.remove("hidden");
    document.getElementById("addInlineCatName").focus();
  }

  function saveInlineCategory() {
    const name = document.getElementById("addInlineCatName").value.trim();
    const savePath = document.getElementById("addInlineCatPath").value.trim();
    if (!name) return;
    sendIpc("create_category", { name, save_path: savePath });
    if (appState) {
      const cats = Array.isArray(appState.categories) ? appState.categories.slice() : [];
      const existing = cats.find((c) => c.name === name);
      if (existing) {
        existing.save_path = savePath;
      } else {
        cats.push({ name, save_path: savePath });
      }
      appState.categories = cats;
    }
    populateAddCategorySelect(name);
    if (savePath) {
      document.getElementById("addSavePath").value = savePath;
      renderRecentPaths();
      updateAddFinalPathPreview();
      requestDiskSpace(savePath);
    }
    document.getElementById("addInlineCatBox").classList.add("hidden");
    renderSidebar();
  }

  function joinDisplayPath(base, leaf) {
    const b = String(base || "").trim();
    const l = String(leaf || "").trim();
    if (!b) return l || "-";
    if (!l) return b;
    const sep = b.includes("/") && !b.includes("\\") ? "/" : "\\";
    const cleanBase = b.replace(/[\\/]+$/, "");
    return `${cleanBase}${sep}${l}`;
  }

  function extractMagnetBtih(uri) {
    const m = String(uri || "").match(/xt=urn:btih:([a-zA-Z0-9]+)/i);
    return m && m[1] ? m[1].toLowerCase() : "";
  }

  function updateAddModalTitle() {
    const el = document.getElementById("addModalTitle");
    if (!el) return;
    const customEl = document.getElementById("addCustomName");
    const custom = customEl ? customEl.value.trim() : "";
    const name = custom || (pendingInspectPreview && pendingInspectPreview.name) || "";
    el.textContent = name ? `${tr("add_modal_title")} - ${name}` : tr("add_modal_title");
  }

  function updateAddFinalPathPreview() {
    const el = document.getElementById("addFinalPathPreview");
    if (!el) return;
    const saveEl = document.getElementById("addSavePath");
    const layoutEl = document.getElementById("addContentLayout");
    const customEl = document.getElementById("addCustomName");
    const base = saveEl ? saveEl.value.trim() : "";
    const layout = layoutEl ? layoutEl.value : "subfolder";
    const folderName = (customEl && customEl.value.trim()) || (pendingInspectPreview && pendingInspectPreview.name) || "";
    if (!base) {
      el.textContent = "-";
      return;
    }
    if (layout === "no_subfolder" || !folderName) {
      el.textContent = base;
    } else {
      el.textContent = joinDisplayPath(base, folderName);
    }
  }

  function updateAddInfoGrid(preview) {
    const sizeEl = document.getElementById("addInfoSize");
    const dateEl = document.getElementById("addInfoDate");
    const hashEl = document.getElementById("addInfoHash");
    const commentEl = document.getElementById("addInfoComment");
    const magInput = document.getElementById("addMagnetInput");
    const magHash = magInput ? extractMagnetBtih(magInput.value) : "";
    const hash = (preview && preview.hash) || magHash || "-";
    if (sizeEl) sizeEl.textContent = preview && preview.total_size_bytes ? formatBytes(preview.total_size_bytes) : "-";
    if (dateEl) dateEl.textContent = preview && preview.creation_date ? formatDateTime(preview.creation_date) : "-";
    if (hashEl) hashEl.textContent = hash;
    if (commentEl) commentEl.textContent = (preview && preview.comment) ? preview.comment : "-";
  }

  function updateAddMetaStatus(status) {
    const pill = document.getElementById("addMetaStatusPill");
    const txt = document.getElementById("addMetaStatusText");
    if (!pill || !txt) return;
    pill.classList.remove("loaded", "loading");
    if (status === "loaded") {
      pill.classList.add("loaded");
      txt.textContent = `✓ ${tr("metadata_loaded")}`;
    } else if (status === "loading") {
      pill.classList.add("loading");
      txt.textContent = tr("metadata_loading");
    } else {
      txt.textContent = "-";
    }
  }

  function render1GARRegionChips() {
    const wrap = document.getElementById("addRomRegionChips");
    if (!wrap) return;
    const regions = (window.Storm1G1R && window.Storm1G1R.ALL_SELECTABLE_REGIONS) || [];
    const activeSet = new Set(selected1garRegions);
    wrap.innerHTML = regions
      .map((r) => `<button class="region-chip ${activeSet.has(r.key) ? "active" : ""}" data-rom-region="${escapeHtml(r.key)}" type="button">${escapeHtml(r.label)}</button>`)
      .join("");
  }

  function updateAddRomSavingsBadge() {
    const badge = document.getElementById("addRomSavingsBadge");
    if (!badge) return;
    if (!lastRomFilterStats || (!document.getElementById("chkRom1G1R").checked && !document.getElementById("chkRom1GAR").checked)) {
      badge.classList.add("hidden");
      badge.textContent = "";
      return;
    }
    const { mode, kept, total, pct, saved } = lastRomFilterStats;
    const body = tr("rom_savings_fmt")
      .replace("{kept}", formatNumber(kept))
      .replace("{total}", formatNumber(total))
      .replace("{pct}", String(pct))
      .replace("{saved}", saved);
    badge.textContent = `${mode}: ${body}`;
    badge.classList.remove("hidden");
  }

  function applyRomFilterMode() {
    const chk1g1r = document.getElementById("chkRom1G1R");
    const chk1gar = document.getElementById("chkRom1GAR");
    const regRow = document.getElementById("addRomRegionsRow");
    const is1g1r = !!(chk1g1r && chk1g1r.checked);
    const is1gar = !!(chk1gar && chk1gar.checked);
    if (regRow) regRow.classList.toggle("hidden", !is1gar);

    if ((!is1g1r && !is1gar) || !window.Storm1G1R) {
      lastRomFilterStats = null;
      updateAddRomSavingsBadge();
      return;
    }
    if (addFilesState.length === 0) {
      lastRomFilterStats = null;
      updateAddRomSavingsBadge();
      return;
    }

    const presetId = (document.getElementById("addRomPreset") && document.getElementById("addRomPreset").value) || "jp-us-eu-w";
    const excludeBeta = !!(document.getElementById("chkRomHideBeta") && document.getElementById("chkRomHideBeta").checked);
    const excludeUnl = !!(document.getElementById("chkRomHideUnl") && document.getElementById("chkRomHideUnl").checked);
    const items = addFilesState.map((f) => ({ id: f.index, name: f.origPath, size: f.size_bytes }));

    const res = is1gar
      ? window.Storm1G1R.compute1GAR(items, { presetId, allowedRegions: selected1garRegions, excludeBeta, excludeUnl })
      : window.Storm1G1R.compute1G1R(items, { presetId, excludeBeta, excludeUnl });

    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      const keep = res.keptIds.has(f.index);
      f.checked = keep;
      f.priority = keep ? (f.priority > 0 ? f.priority : 1) : 0;
    }

    const totalBytes = res.keptBytes + res.savedBytes;
    const pct = totalBytes > 0
      ? Math.round((res.savedBytes / totalBytes) * 100)
      : (res.totalCount > 0 ? Math.round(((res.totalCount - res.keptCount) / res.totalCount) * 100) : 0);

    lastRomFilterStats = {
      mode: is1gar ? "1GAR" : "1G1R",
      kept: res.keptCount,
      total: res.totalCount,
      pct,
      saved: formatBytes(res.savedBytes)
    };
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
  }

  function getPriorityMeta(prio) {
    if (prio === 0) return { cls: "prio-skip", label: tr("prio_skip") };
    if (prio === 2) return { cls: "prio-high", label: tr("prio_high") };
    if (prio === 3) return { cls: "prio-max", label: tr("prio_max") };
    return { cls: "", label: tr("prio_normal") };
  }

  function updateAddSelectedStats() {
    let selectedCount = 0;
    let selectedBytes = 0;
    const totalCount = addFilesState.length;
    for (let i = 0; i < totalCount; i += 1) {
      const f = addFilesState[i];
      if (f.checked && f.priority > 0) {
        selectedCount += 1;
        selectedBytes += f.size_bytes;
      }
    }

    const colCnt = document.getElementById("vfileColCount");
    if (colCnt) colCnt.textContent = formatNumber(totalCount);

    const rootNameEl = document.getElementById("vfileRootName");
    if (rootNameEl) {
      const custom = (document.getElementById("addCustomName") && document.getElementById("addCustomName").value.trim()) || "";
      rootNameEl.textContent = custom || (pendingInspectPreview && pendingInspectPreview.name) || tr("add_files_preview");
    }

    const rootSizeEl = document.getElementById("vfileRootSize");
    if (rootSizeEl) rootSizeEl.textContent = formatBytes(selectedBytes);

    const rootStatusEl = document.getElementById("vfileRootStatus");
    if (rootStatusEl) {
      rootStatusEl.textContent = tr("files_enabled_short")
        .replace("{selected}", formatNumber(selectedCount))
        .replace("{total}", formatNumber(totalCount));
    }

    const masterChk = document.getElementById("chkVFileMaster");
    if (masterChk) {
      masterChk.checked = totalCount > 0 && selectedCount === totalCount;
      masterChk.indeterminate = selectedCount > 0 && selectedCount < totalCount;
    }

    const badge = document.getElementById("addSelectedBadge");
    if (badge) {
      badge.textContent = tr("selected_of_total")
        .replace("{selected}", formatNumber(selectedCount))
        .replace("{total}", formatNumber(totalCount))
        .replace("{size}", formatBytes(selectedBytes));
    }

    renderDiskSpaceMeter();
  }

  function renderVirtualFiles() {
    const viewport = document.getElementById("vfileViewport");
    const canvas = document.getElementById("vfileCanvas");
    if (!viewport || !canvas) return;

    const total = addFilteredFiles.length;
    if (total === 0) {
      canvas.style.height = "140px";
      const emptyMsg = addFilesState.length === 0 ? trEx("no_files_loaded") : trEx("no_files_matching");
      canvas.innerHTML = `<div class="empty-inline" style="padding:28px 16px;text-align:center;">${escapeHtml(emptyMsg)}</div>`;
      return;
    }

    canvas.style.height = `${total * VFILE_ROW_HEIGHT}px`;
    const scrollTop = viewport.scrollTop || 0;
    const viewH = viewport.clientHeight || 340;
    const startIdx = Math.max(0, Math.floor(scrollTop / VFILE_ROW_HEIGHT) - 4);
    const endIdx = Math.min(total, Math.ceil((scrollTop + viewH) / VFILE_ROW_HEIGHT) + 6);

    const chunks = [];
    for (let i = startIdx; i < endIdx; i += 1) {
      const f = addFilteredFiles[i];
      const displayName = f.customName || f.origPath;
      const pm = getPriorityMeta(f.priority);
      const isEditing = editingFileIndex === f.index;
      const rowCls = f.checked && f.priority > 0 ? "vfile-row" : "vfile-row unchecked";
      const nameHtml = isEditing
        ? `<input class="vfile-rename-input" type="text" data-vfile-rename-input="${f.index}" value="${escapeHtml(displayName)}"/>`
        : `<span class="vfile-name" title="${escapeHtml(displayName)}">${escapeHtml(displayName)}</span>`;

      chunks.push(`
        <div class="${rowCls}" style="top:${i * VFILE_ROW_HEIGHT}px;" data-vfile-idx="${f.index}">
          <div class="vfile-main">
            <input class="storm-checkbox" type="checkbox" data-vfile-chk="${f.index}" ${f.checked && f.priority > 0 ? "checked" : ""}/>
            <button class="vfile-rename-btn" type="button" data-vfile-rename="${f.index}" title="${escapeHtml(trEx("rename"))}">
              <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M11.5 2.5l2 2L5 13H3v-2l8.5-8.5z"/></svg>
            </button>
            <svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0;color:var(--muted);">
              <path d="M4 2h5.5L13 5.5V14H4V2z"/><path d="M9.5 2v3.5H13"/>
            </svg>
            ${nameHtml}
          </div>
          <span class="vfile-size">${escapeHtml(formatBytes(f.size_bytes))}</span>
          <span class="vfile-prio-cell">
            <button class="vfile-prio-btn ${pm.cls}" type="button" data-vfile-prio="${f.index}">${escapeHtml(pm.label)}</button>
          </span>
        </div>`);
    }
    canvas.innerHTML = chunks.join("");

    if (editingFileIndex !== null) {
      const inp = canvas.querySelector(`[data-vfile-rename-input="${editingFileIndex}"]`);
      if (inp && document.activeElement !== inp) {
        inp.focus();
        inp.select();
      }
    }
  }

  function applyAddFileFilter() {
    const q = addFileFilterQuery.trim().toLowerCase();
    if (!q) {
      addFilteredFiles = addFilesState.slice();
    } else {
      addFilteredFiles = addFilesState.filter((f) => {
        const display = (f.customName || f.origPath || "").toLowerCase();
        return display.includes(q);
      });
    }
    const viewport = document.getElementById("vfileViewport");
    if (viewport && viewport.scrollTop > Math.max(0, addFilteredFiles.length * VFILE_ROW_HEIGHT - (viewport.clientHeight || 340))) {
      viewport.scrollTop = 0;
    }
    renderVirtualFiles();
  }

  function refreshAddFilesUi() {
    applyAddFileFilter();
    updateAddSelectedStats();
  }

  function commitInlineFileRename(fileIdx, newVal) {
    const f = addFilesState.find((x) => x.index === fileIdx);
    editingFileIndex = null;
    if (f) {
      const trimmed = String(newVal || "").trim();
      if (trimmed && trimmed !== f.origPath) {
        f.customName = trimmed;
        renamedFilesMap.set(fileIdx, trimmed);
      } else {
        f.customName = null;
        renamedFilesMap.delete(fileIdx);
      }
    }
    refreshAddFilesUi();
  }

  function inspectMagnetUrl(rawUrl, force) {
    const url = String(rawUrl || "").trim();
    if (!/^magnet:\?/i.test(url)) return;
    if (!force && url === lastInspectedMagnet) return;
    lastInspectedMagnet = url;
    updateAddInfoGrid(pendingInspectPreview);
    updateAddMetaStatus("loading");
    sendIpc("inspect_magnet_url", { url });
  }

  function quickAddTorrentBytes(b64, sourcePath) {
    const s = (appState && appState.settings) || {};
    const savePath = (s.remember_last_save_path !== false && s.last_save_path)
      ? s.last_save_path
      : (s.download_dir || null);
    sendIpc("add_torrent_bytes", {
      base64: b64,
      save_path: savePath,
      rename: null,
      paused: s.auto_start_torrents === false,
      category: s.default_category || null,
      tags: [],
      only_files: null,
      sequential: !!s.sequential_default,
      first_last_piece: s.first_last_piece_default !== false,
      skip_checking: false,
      temp_path: s.use_temp_dir && s.temp_dir ? s.temp_dir : null,
      source_path: sourcePath || null,
      delete_source: !!s.delete_source_torrent_on_add
    });
  }

  function renderRecentPaths() {
    const row = document.getElementById("addRecentPathsRow");
    if (!row) return;
    const recent = (appState && appState.settings && appState.settings.recent_save_paths) || [];
    const cur = document.getElementById("addSavePath").value.trim().toLowerCase();
    if (recent.length === 0) {
      row.classList.add("hidden");
      row.innerHTML = "";
      return;
    }
    row.classList.remove("hidden");
    row.innerHTML = `<span class="form-label" style="margin-right:2px;">${escapeHtml(tr("recent_folders_label"))}:</span>` +
      recent.slice(0, 6).map((p) => {
        const active = cur && cur === String(p).trim().toLowerCase();
        const parts = String(p).split(/[\\/]+/).filter(Boolean);
        const label = parts.length > 1 ? `...\\${parts.slice(-2).join("\\")}` : p;
        return `<button class="recent-path-chip ${active ? "active" : ""}" data-recent-path="${escapeHtml(p)}" type="button" title="${escapeHtml(p)}">${escapeHtml(label)}</button>`;
      }).join("");
  }

  function getSelectedAddBytes() {
    if (addFilesState.length > 0) {
      let sum = 0;
      for (let i = 0; i < addFilesState.length; i += 1) {
        const f = addFilesState[i];
        if (f.checked && f.priority > 0) sum += f.size_bytes;
      }
      return sum;
    }
    return (pendingInspectPreview && pendingInspectPreview.total_size_bytes) || 0;
  }

  function renderDiskSpaceMeter() {
    const bar = document.getElementById("addDiskSpaceBar");
    const txtEl = document.getElementById("addDiskSpaceText");
    const selEl = document.getElementById("addDiskSelectedText");
    const fillEl = document.getElementById("addDiskSpaceFill");
    if (!bar || !txtEl || !selEl || !fillEl) return;

    const free = Number(lastDiskSpace.free_bytes || 0);
    const total = Number(lastDiskSpace.total_bytes || 0);
    const selected = getSelectedAddBytes();

    selEl.textContent = `${tr("disk_selected_label")}: ${formatBytes(selected)}`;
    if (free <= 0 && total <= 0) {
      txtEl.textContent = `${tr("disk_free_label")}: -`;
      bar.className = "disk-space-bar ok";
      fillEl.style.width = "0%";
      return;
    }

    let cls = "ok";
    let statusText = `${tr("disk_free_label")}: ${formatBytes(free)}`;
    if (free > 0 && selected > free) {
      cls = "danger";
      statusText += ` - ${tr("disk_not_enough")}`;
    } else if (free > 0 && selected > 0 && (free - selected < 2 * 1024 * 1024 * 1024 || selected / free > 0.85)) {
      cls = "warn";
    }
    bar.className = `disk-space-bar ${cls}`;
    txtEl.textContent = statusText;

    let pct = 0;
    if (selected > 0 && free > 0) {
      pct = Math.min(100, Math.max(3, (selected / free) * 100));
    } else if (total > 0) {
      pct = Math.min(100, Math.max(2, ((total - free) / total) * 100));
    }
    fillEl.style.width = `${pct.toFixed(1)}%`;
  }

  function requestDiskSpace(path) {
    const target = String(path || "").trim();
    sendIpc("get_disk_space", { path: target });
  }

  function scheduleDiskSpaceCheck(path) {
    clearTimeout(diskSpaceTimer);
    diskSpaceTimer = setTimeout(() => requestDiskSpace(path), 200);
  }

  function updateAddDeleteSourceUi() {
    const card = document.getElementById("addDeleteSourceCard");
    const chk = document.getElementById("chkAddDeleteSource");
    const cancelDelBtn = document.getElementById("btnAddCancelDeleteTorrent");
    const s = (appState && appState.settings) || {};
    const hasSrc = !!addModalSourcePath;
    if (card) card.classList.toggle("hidden", !hasSrc);
    if (chk && hasSrc) chk.checked = !!s.delete_source_torrent_on_add;
    if (cancelDelBtn) {
      cancelDelBtn.classList.toggle("hidden", !hasSrc || !!s.delete_source_torrent_on_cancel);
    }
  }

  function closeAddModal(forceDeleteSource) {
    const modal = document.getElementById("addModal");
    if (!modal || modal.classList.contains("hidden")) return;
    const s = (appState && appState.settings) || {};
    if (addModalSourcePath && (forceDeleteSource || s.delete_source_torrent_on_cancel)) {
      sendIpc("delete_source_torrent", { path: addModalSourcePath });
    }
    addModalSourcePath = "";
    pendingTorrentBase64 = null;
    pendingInspectPreview = null;
    addFilesState = [];
    addFilteredFiles = [];
    renamedFilesMap.clear();
    editingFileIndex = null;
    lastRomFilterStats = null;
    lastInspectedMagnet = "";
    clearTimeout(magnetInspectTimer);
    modal.classList.add("hidden");
  }

  function openAddModal(tab, prefillUrl, sourcePath) {
    activeAddTab = tab || "magnet";
    pendingInspectPreview = null;
    pendingTorrentBase64 = null;
    addModalSourcePath = sourcePath || "";
    addFileFilterQuery = "";
    addFilesState = [];
    addFilteredFiles = [];
    renamedFilesMap.clear();
    editingFileIndex = null;
    lastRomFilterStats = null;
    lastInspectedMagnet = "";
    clearTimeout(magnetInspectTimer);

    document.getElementById("addFileNameDisplay").value = "";
    document.getElementById("addCustomName").value = "";
    document.getElementById("addFileFilterInput").value = "";
    document.getElementById("addMagnetInput").value = prefillUrl || "";
    document.getElementById("addInlineCatBox").classList.add("hidden");
    document.getElementById("addBatchRenamePanel").classList.add("hidden");
    document.getElementById("inpBatchFind").value = "";
    document.getElementById("inpBatchReplace").value = "";
    document.getElementById("inpBatchPrefix").value = "";
    document.getElementById("inpBatchSuffix").value = "";
    document.getElementById("chkBatchStripTags").checked = false;

    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    document.getElementById("addRomSavingsBadge").classList.add("hidden");
    document.getElementById("chkRomHideBeta").checked = true;
    document.getElementById("chkRomHideUnl").checked = true;

    if (addTagPicker) addTagPicker.setTags([]);

    const s = (appState && appState.settings) || {};
    const defCat = s.default_category || "";
    populateAddCategorySelect(defCat);
    const catObj = defCat ? ((appState && appState.categories) || []).find((c) => c.name === defCat) : null;
    let defPath = (s.remember_last_save_path !== false && s.last_save_path) ? s.last_save_path : (s.download_dir || "");
    if (catObj && catObj.save_path && (s.torrent_management_mode === "auto" || !s.last_save_path)) {
      defPath = catObj.save_path;
    }

    document.getElementById("addMgmtMode").value = s.torrent_management_mode || "manual";
    document.getElementById("addSavePath").value = defPath;
    document.getElementById("chkRememberLastPath").checked = s.remember_last_save_path !== false;
    document.getElementById("chkUseIncompletePath").checked = !!s.use_temp_dir;
    document.getElementById("addIncompletePath").value = s.temp_dir || "";
    document.getElementById("addIncompletePathWrap").classList.toggle("hidden", !s.use_temp_dir);
    document.getElementById("chkSetDefaultCategory").checked = !!defCat;

    document.getElementById("addStartImmediate").checked = s.auto_start_torrents !== false;
    document.getElementById("addTopOfQueue").checked = false;
    document.getElementById("addSequential").checked = !!s.sequential_default;
    document.getElementById("addFirstLast").checked = s.first_last_piece_default !== false;
    document.getElementById("addSkipChecking").checked = false;
    document.getElementById("addStopCondition").value = "none";
    document.getElementById("addContentLayout").value = "subfolder";
    document.getElementById("chkDontShowAddDialog").checked = !!s.skip_add_dialog;

    const sys = (appState && appState.system) || {};
    lastDiskSpace = {
      free_bytes: sys.disk_free_bytes || 0,
      total_bytes: sys.disk_total_bytes || 0
    };

    render1GARRegionChips();
    renderRecentPaths();
    updateAddDeleteSourceUi();
    updateAddModalTitle();
    updateAddFinalPathPreview();
    updateAddInfoGrid(null);
    updateAddMetaStatus("idle");
    refreshAddFilesUi();
    requestDiskSpace(defPath);
    switchAddModalTab(activeAddTab);
    syncAllDropdowns();
    restoreModalSize("addModal");
    document.getElementById("addModal").classList.remove("hidden");

    if (activeAddTab === "magnet") {
      const magEl = document.getElementById("addMagnetInput");
      magEl.focus();
      if (prefillUrl && /^magnet:\?/i.test(prefillUrl.trim())) {
        inspectMagnetUrl(prefillUrl.trim(), true);
      }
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
    if (preview && preview.source_path && !addModalSourcePath) {
      addModalSourcePath = preview.source_path;
      updateAddDeleteSourceUi();
    }
    renamedFilesMap.clear();
    editingFileIndex = null;
    const files = (preview && Array.isArray(preview.files)) ? preview.files : [];
    addFilesState = files.map((f, idx) => {
      const origPath = f.relative_path || f.name || `file_${idx}`;
      return {
        index: typeof f.index === "number" ? f.index : idx,
        origPath,
        name: f.name || origPath,
        size_bytes: Number(f.size_bytes || 0),
        checked: true,
        priority: 1,
        customName: null
      };
    });

    updateAddModalTitle();
    updateAddFinalPathPreview();
    updateAddInfoGrid(preview);
    updateAddMetaStatus(preview ? "loaded" : "idle");

    if (addFilesState.length > 0 && (document.getElementById("chkRom1G1R").checked || document.getElementById("chkRom1GAR").checked)) {
      applyRomFilterMode();
    } else {
      refreshAddFilesUi();
    }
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
      const s = (appState && appState.settings) || {};
      if (s.skip_add_dialog && !isShiftHeld) {
        quickAddTorrentBytes(b64, null);
        return;
      }
      openAddModal("file");
      pendingTorrentBase64 = b64;
      document.getElementById("addFileNameDisplay").value = file.name;
      updateAddMetaStatus("loading");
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
    restoreModalSize("confirmDeleteModal");
  }

  function openActionModal(mode, hash) {
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (!t) return;
    document.getElementById("renameMode").value = mode;
    document.getElementById("renameHash").value = hash;
    const textGrp = document.getElementById("renameTextGroup");
    const selGrp = document.getElementById("renameSelectGroup");
    const tagGrp = document.getElementById("renameTagGroup");
    const input = document.getElementById("renameInput");

    if (mode === "set_category") {
      document.getElementById("renameModalTitle").textContent = trEx("set_category");
      textGrp.classList.add("hidden");
      tagGrp.classList.add("hidden");
      selGrp.classList.remove("hidden");
      const cats = (appState && appState.categories) || [];
      const sel = document.getElementById("renameCategorySelect");
      sel.innerHTML = `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
        cats.map((c) => `<option value="${escapeHtml(c.name)}" ${t.category === c.name ? "selected" : ""}>${escapeHtml(c.name)}</option>`).join("");
      const dd = dropdownRegistry.get(sel);
      if (dd) dd.sync();
    } else if (mode === "add_tag") {
      document.getElementById("renameModalTitle").textContent = trEx("edit_tags");
      selGrp.classList.add("hidden");
      textGrp.classList.add("hidden");
      tagGrp.classList.remove("hidden");
      editTagInitialTags = (t.tags || []).slice();
      if (editTagPicker) editTagPicker.setTags(editTagInitialTags);
    } else {
      document.getElementById("renameModalTitle").textContent = trEx("rename");
      document.getElementById("renameFieldLabel").textContent = tr("col_name");
      selGrp.classList.add("hidden");
      tagGrp.classList.add("hidden");
      textGrp.classList.remove("hidden");
      input.value = t.name || "";
    }
    restoreModalSize("renameModal");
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
    closeAllCustomPopups();
    document.getElementById("dropOverlay").classList.add("hidden");
    closeAddModal(false);
    document.querySelectorAll(".modal-backdrop").forEach((m) => {
      if (m.id !== "addModal") m.classList.add("hidden");
    });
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

    // Detect newly completed torrent & play gentle Web Audio chime
    const seq = Number(state && state.completed_event_seq) || 0;
    if (lastCompletedSeq === null) {
      lastCompletedSeq = seq;
    } else if (seq > lastCompletedSeq) {
      lastCompletedSeq = seq;
      const doneName = state && state.last_completed_name ? `: ${state.last_completed_name}` : "";
      window.__stormToast("success", `${tr("toast_download_complete")}${doneName}`);
      if (state && state.settings && state.settings.sound_on_complete !== false) {
        playCompletionChime();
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
      renderRecentPaths();
      updateAddFinalPathPreview();
      requestDiskSpace(path);
    } else if (target === "add_incomplete_path" || target === "add_temp_path" || target === "incomplete_dir" || target === "pick_incomplete_dir") {
      const incEl = document.getElementById("addIncompletePath");
      if (incEl) incEl.value = path;
      const chkInc = document.getElementById("chkUseIncompletePath");
      if (chkInc && !chkInc.checked) {
        chkInc.checked = true;
        document.getElementById("addIncompletePathWrap").classList.remove("hidden");
      }
    } else if (target === "add_inline_cat_path") {
      document.getElementById("addInlineCatPath").value = path;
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

  window.__stormDiskSpace = function (data) {
    if (!data) return;
    lastDiskSpace = {
      free_bytes: Number(data.free_bytes ?? data.free ?? 0),
      total_bytes: Number(data.total_bytes ?? data.total ?? 0)
    };
    renderDiskSpaceMeter();
  };

  window.__stormSetMaximized = function (flag) {
    document.body.classList.toggle("is-maximized", !!flag);
  };

  window.__stormDragOverlay = function (show) {
    const overlay = document.getElementById("dropOverlay");
    if (overlay) overlay.classList.toggle("hidden", !show);
  };

  window.__stormClipboardMagnet = function (magnetUri) {
    const uri = String(magnetUri || "").trim();
    if (!uri || !uri.toLowerCase().startsWith("magnet:?")) return;
    if (appState && appState.settings && appState.settings.clipboard_magnet_watch === false) return;
    if (uri === lastPromptedMagnet) return;
    lastPromptedMagnet = uri;

    const banner = document.getElementById("clipboardMagnetBanner");
    const uriEl = document.getElementById("clipboardMagnetUri");
    if (!banner || !uriEl) return;
    const dnMatch = uri.match(/[?&]dn=([^&]+)/i);
    let preview = uri.slice(0, 48);
    if (dnMatch && dnMatch[1]) {
      try {
        preview = decodeURIComponent(dnMatch[1].replace(/\+/g, " "));
      } catch (_) {}
    }
    uriEl.textContent = preview;
    uriEl.title = uri;
    banner.dataset.magnetUri = uri;
    banner.classList.remove("hidden");
    clearTimeout(clipboardBannerTimer);
    clipboardBannerTimer = setTimeout(() => {
      banner.classList.add("hidden");
    }, 15000);
  };

  window.__stormClipboardText = function (text) {
    const val = String(text || "").trim();
    if (!val) return;
    if (/^magnet:\?/i.test(val)) {
      window.__stormClipboardMagnet(val);
      return;
    }
    const modal = document.getElementById("addModal");
    const input = document.getElementById("addMagnetInput");
    if (modal && !modal.classList.contains("hidden") && input) {
      input.value = val;
    }
  };

  window.__stormInspectResult = function (preview) {
    if (!preview) return;
    renderAddPreview(preview);
    if (preview.source_uri && activeAddTab === "magnet" && !document.getElementById("addMagnetInput").value.trim()) {
      document.getElementById("addMagnetInput").value = preview.source_uri;
    }
  };

  window.__stormMagnetMetadata = function (res) {
    if (!res) return;
    if (res.error || res.ok === false) {
      updateAddMetaStatus("idle");
      window.__stormToast("error", String(res.error || "Failed to inspect magnet metadata"));
      return;
    }
    const preview = (res.preview && typeof res.preview === "object") ? res.preview : res;
    renderAddPreview(preview);
    const srcUri = preview.source_uri || res.url;
    if (srcUri && activeAddTab === "magnet" && !document.getElementById("addMagnetInput").value.trim()) {
      document.getElementById("addMagnetInput").value = srcUri;
    }
  };

  window.__stormMissingRomsResult = function (res) {
    if (!res) return;
    if (res.error) {
      window.__stormToast("error", String(res.error));
      return;
    }
    const missingSet = new Set();
    const existingSet = new Set();
    if (Array.isArray(res.missing_indices || res.missing_ids)) {
      (res.missing_indices || res.missing_ids).forEach((id) => missingSet.add(Number(id)));
    }
    if (Array.isArray(res.existing_indices || res.existing_ids)) {
      (res.existing_indices || res.existing_ids).forEach((id) => existingSet.add(Number(id)));
    }
    if (Array.isArray(res.files)) {
      res.files.forEach((entry) => {
        const idx = Number(entry.index);
        if (entry.missing === true || entry.exists === false) missingSet.add(idx);
        else if (entry.missing === false || entry.exists === true) existingSet.add(idx);
      });
    }

    let missingCount = 0;
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      let isMissing = f.checked;
      if (missingSet.size > 0) {
        isMissing = missingSet.has(f.index);
      } else if (existingSet.size > 0) {
        isMissing = !existingSet.has(f.index);
      }
      f.checked = isMissing;
      f.priority = isMissing ? (f.priority > 0 ? f.priority : 1) : 0;
      if (isMissing) missingCount += 1;
    }
    if (typeof res.missing_count === "number") missingCount = res.missing_count;

    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    lastRomFilterStats = null;
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
    window.__stormToast("info", tr("toast_missing_scan").replace("{count}", formatNumber(missingCount)));
  };

  window.__stormDatFilterResult = function (res) {
    if (!res) return;
    if (res.error) {
      window.__stormToast("error", String(res.error));
      return;
    }
    const matchedArr = res.matched_indices || res.matched_ids || res.indices || [];
    const matchedSet = new Set(Array.isArray(matchedArr) ? matchedArr.map((id) => Number(id)) : []);
    let matchedCount = 0;
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      const ok = matchedSet.has(f.index);
      f.checked = ok;
      f.priority = ok ? (f.priority > 0 ? f.priority : 1) : 0;
      if (ok) matchedCount += 1;
    }
    if (typeof res.matched_count === "number") matchedCount = res.matched_count;

    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    lastRomFilterStats = null;
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
    window.__stormToast("success", tr("toast_dat_matched").replace("{count}", formatNumber(matchedCount)));
  };

  window.__stormOpenAddUrl = function (url) {
    openAddModal("magnet", url || "");
  };

  window.__stormOpenAddFile = function (data) {
    const srcPath = data && typeof data === "object"
      ? (data.source_path || (data.preview && data.preview.source_path) || "")
      : "";
    const s = (appState && appState.settings) || {};
    if (s.skip_add_dialog && !isShiftHeld && data && typeof data === "object" && data.base64) {
      quickAddTorrentBytes(data.base64, srcPath);
      return;
    }
    openAddModal("file", "", srcPath);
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
    updateAddDeleteSourceUi();
  };

  // =========================================================================
  // Event Wiring
  // =========================================================================

  // Window drag, 8-way resize edges, sidebar resizer & popup dismissal
  document.addEventListener("mousedown", (e) => {
    if (e.button === 0 && e.target.closest("[data-drag-region]") && !e.target.closest("button")) {
      sendIpc("window_drag", {});
    }
    if (!e.target.closest("#contextMenu")) {
      closeContextMenu();
    }
    if (!e.target.closest(".storm-dd") && !e.target.closest(".tag-picker")) {
      closeAllCustomPopups();
    }
  });

  document.querySelectorAll(".win-resize-edge[data-resize]").forEach((edge) => {
    edge.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      const direction = edge.getAttribute("data-resize");
      if (direction) sendIpc("window_drag_resize", { direction });
    });
  });

  (() => {
    const resizer = document.getElementById("sidebarResizer");
    if (!resizer) return;
    let currentWidth = 266;
    resizer.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      sidebarDragging = true;
      resizer.classList.add("dragging");
      const sb = document.getElementById("sidebar");
      currentWidth = sb ? Math.round(sb.getBoundingClientRect().width) : 266;
    });
    window.addEventListener("mousemove", (e) => {
      if (!sidebarDragging) return;
      currentWidth = Math.max(190, Math.min(440, Math.round(e.clientX)));
      document.documentElement.style.setProperty("--sidebar-width", `${currentWidth}px`);
    });
    window.addEventListener("mouseup", () => {
      if (!sidebarDragging) return;
      sidebarDragging = false;
      resizer.classList.remove("dragging");
      updateSettingsPatch({ sidebar_width: currentWidth });
    });
  })();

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
    document.getElementById("catOldName").value = "";
    document.getElementById("lblCategoryModalTitle").textContent = trEx("create_category");
    document.getElementById("catNameInput").value = "";
    document.getElementById("catPathInput").value = (appState && appState.settings && appState.settings.download_dir) || "";
    restoreModalSize("categoryModal");
    document.getElementById("categoryModal").classList.remove("hidden");
    document.getElementById("catNameInput").focus();
  });

  document.getElementById("btnPresetCategories").addEventListener("click", createHomeCategoriesPreset);

  document.getElementById("sidebarCategories").addEventListener("click", (e) => {
    const editBtn = e.target.closest("[data-edit-cat]");
    if (editBtn) {
      e.stopPropagation();
      const name = editBtn.getAttribute("data-edit-cat");
      const cat = ((appState && appState.categories) || []).find((c) => c.name === name);
      document.getElementById("catOldName").value = name;
      document.getElementById("lblCategoryModalTitle").textContent = tr("edit_category");
      document.getElementById("catNameInput").value = name;
      document.getElementById("catPathInput").value = (cat && cat.save_path) || "";
      restoreModalSize("categoryModal");
      document.getElementById("categoryModal").classList.remove("hidden");
      document.getElementById("catNameInput").focus();
      return;
    }
    const del = e.target.closest("[data-delete-cat]");
    if (del) {
      e.stopPropagation();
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

  document.getElementById("btnCreateTag").addEventListener("click", () => {
    const row = document.getElementById("sidebarNewTagRow");
    row.classList.toggle("hidden");
    if (!row.classList.contains("hidden")) {
      const inp = document.getElementById("inpSidebarNewTag");
      inp.value = "";
      inp.focus();
    }
  });

  function submitSidebarNewTag() {
    const inp = document.getElementById("inpSidebarNewTag");
    const tags = (inp.value || "").split(",").map((s) => s.trim()).filter(Boolean);
    if (tags.length === 0) return;
    sendIpc("tag_action", { action: "create", tags });
    inp.value = "";
    document.getElementById("sidebarNewTagRow").classList.add("hidden");
  }

  document.getElementById("btnSaveSidebarNewTag").addEventListener("click", submitSidebarNewTag);
  document.getElementById("inpSidebarNewTag").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      submitSidebarNewTag();
    } else if (e.key === "Escape") {
      document.getElementById("sidebarNewTagRow").classList.add("hidden");
    }
  });

  document.getElementById("sidebarTags").addEventListener("click", (e) => {
    const del = e.target.closest("[data-delete-tag]");
    if (del) {
      e.stopPropagation();
      const tag = del.getAttribute("data-delete-tag");
      if (activeTag === tag) activeTag = "";
      sendIpc("tag_action", { action: "delete", tags: [tag] });
      return;
    }
    const chip = e.target.closest("[data-select-tag]");
    if (!chip) return;
    const tag = chip.getAttribute("data-select-tag");
    activeTag = activeTag === tag ? "" : tag;
    renderSidebar();
    renderTorrentsList();
  });

  document.getElementById("sidebarMinervaPill").addEventListener("click", () => openSettingsModal("minerva"));

  // Home empty quick links & speed profiles & bulk selection bar & clipboard magnet banner
  document.getElementById("btnQuickOpenDownloads").addEventListener("click", () => {
    const dir = (appState && appState.settings && appState.settings.download_dir) || "";
    if (dir) sendIpc("open_folder", { path: dir });
  });
  document.getElementById("btnQuickPhoneQr").addEventListener("click", () => openSettingsModal("mobile"));
  document.getElementById("btnQuickPresetCats").addEventListener("click", createHomeCategoriesPreset);
  document.getElementById("btnQuickMinerva").addEventListener("click", () => openSettingsModal("minerva"));

  document.querySelectorAll("[data-speed-profile]").forEach((btn) => {
    btn.addEventListener("click", () => applySpeedProfile(btn.getAttribute("data-speed-profile")));
  });

  document.getElementById("btnBulkStart").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("resume", { hashes: Array.from(selectedHashes) });
  });
  document.getElementById("btnBulkPause").addEventListener("click", () => {
    if (selectedHashes.size > 0) sendIpc("pause", { hashes: Array.from(selectedHashes) });
  });
  document.getElementById("btnBulkDelete").addEventListener("click", () => {
    requestDeleteTorrents(Array.from(selectedHashes));
  });
  document.getElementById("btnBulkClear").addEventListener("click", () => {
    selectedHashes.clear();
    selectedHash = null;
    lastClickedHash = null;
    const drawer = document.getElementById("detailsDrawer");
    if (drawer) drawer.classList.add("collapsed");
    renderToolbarState();
    renderTorrentsList();
    renderDetailsDrawer();
  });

  document.getElementById("btnClipboardAddMagnet").addEventListener("click", () => {
    const banner = document.getElementById("clipboardMagnetBanner");
    const uri = (banner && banner.dataset.magnetUri) || "";
    if (banner) banner.classList.add("hidden");
    if (uri) openAddModal("magnet", uri);
  });
  document.getElementById("btnClipboardDismiss").addEventListener("click", () => {
    document.getElementById("clipboardMagnetBanner").classList.add("hidden");
  });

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
    if (e.shiftKey && lastClickedHash) {
      const list = getFilteredTorrents();
      const idxA = list.findIndex((x) => x.hash === lastClickedHash);
      const idxB = list.findIndex((x) => x.hash === hash);
      if (idxA !== -1 && idxB !== -1) {
        if (!e.ctrlKey && !e.metaKey) selectedHashes.clear();
        const lo = Math.min(idxA, idxB);
        const hi = Math.max(idxA, idxB);
        for (let i = lo; i <= hi; i += 1) {
          selectedHashes.add(list[i].hash);
        }
      } else {
        selectedHashes.add(hash);
      }
    } else if (e.ctrlKey || e.metaKey) {
      if (selectedHashes.has(hash)) selectedHashes.delete(hash);
      else selectedHashes.add(hash);
      lastClickedHash = hash;
    } else {
      selectedHashes.clear();
      selectedHashes.add(hash);
      lastClickedHash = hash;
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

  // Detail Files search, live priority & stream
  document.getElementById("detailFileFilterInput").addEventListener("input", (e) => {
    detailFileFilterQuery = e.target.value || "";
    applyDetailFileFilter();
  });

  function setDetailFilteredSelection(included) {
    if (!selectedHash) return;
    const ids = [];
    document.querySelectorAll("#detailFilesList .file-row-ext").forEach((row) => {
      if (row.classList.contains("hidden")) return;
      const chk = row.querySelector("[data-file-check]");
      if (chk) {
        chk.checked = included;
        ids.push(parseInt(chk.getAttribute("data-file-check"), 10));
      }
    });
    if (ids.length > 0) {
      sendIpc("set_file_priorities", { hash: selectedHash, ids, priority: included ? 2 : 0 });
    }
  }

  document.getElementById("btnDetailSelectFiltered").addEventListener("click", () => setDetailFilteredSelection(true));
  document.getElementById("btnDetailDeselectFiltered").addEventListener("click", () => setDetailFilteredSelection(false));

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
  document.getElementById("addSavePath").addEventListener("input", (e) => {
    renderRecentPaths();
    updateAddFinalPathPreview();
    scheduleDiskSpaceCheck(e.target.value);
  });
  document.getElementById("addSavePath").addEventListener("change", (e) => {
    renderRecentPaths();
    updateAddFinalPathPreview();
    requestDiskSpace(e.target.value);
  });
  document.getElementById("addRecentPathsRow").addEventListener("click", (e) => {
    const chip = e.target.closest("[data-recent-path]");
    if (!chip) return;
    const p = chip.getAttribute("data-recent-path") || "";
    document.getElementById("addSavePath").value = p;
    renderRecentPaths();
    updateAddFinalPathPreview();
    requestDiskSpace(p);
  });
  document.getElementById("addCategory").addEventListener("change", (e) => {
    const name = e.target.value;
    const cat = ((appState && appState.categories) || []).find((c) => c.name === name);
    if (cat && cat.save_path) {
      document.getElementById("addSavePath").value = cat.save_path;
      renderRecentPaths();
      updateAddFinalPathPreview();
      requestDiskSpace(cat.save_path);
    }
    const chkDef = document.getElementById("chkSetDefaultCategory");
    if (chkDef && chkDef.checked) {
      updateSettingsPatch({ default_category: name || "" });
    }
  });
  document.getElementById("addMgmtMode").addEventListener("change", (e) => {
    updateSettingsPatch({ torrent_management_mode: e.target.value || "manual" });
  });
  document.getElementById("chkRememberLastPath").addEventListener("change", (e) => {
    updateSettingsPatch({ remember_last_save_path: e.target.checked });
  });
  document.getElementById("chkUseIncompletePath").addEventListener("change", (e) => {
    document.getElementById("addIncompletePathWrap").classList.toggle("hidden", !e.target.checked);
  });
  document.getElementById("btnBrowseIncompletePath").addEventListener("click", () => {
    sendIpc("pick_incomplete_dir", {});
  });
  document.getElementById("chkSetDefaultCategory").addEventListener("change", (e) => {
    const catName = document.getElementById("addCategory").value || "";
    updateSettingsPatch({ default_category: e.target.checked ? catName : "" });
  });
  document.getElementById("chkDontShowAddDialog").addEventListener("change", (e) => {
    updateSettingsPatch({ skip_add_dialog: e.target.checked });
  });
  document.getElementById("addContentLayout").addEventListener("change", updateAddFinalPathPreview);
  document.getElementById("addCustomName").addEventListener("input", () => {
    updateAddModalTitle();
    updateAddFinalPathPreview();
    updateAddSelectedStats();
  });
  document.getElementById("addInfoHash").addEventListener("click", () => {
    const h = document.getElementById("addInfoHash").textContent.trim();
    if (h && h !== "-") copyToClipboard(h);
  });

  // Magnet auto-inspect
  document.getElementById("addMagnetInput").addEventListener("input", (e) => {
    const val = (e.target.value || "").trim();
    updateAddInfoGrid(pendingInspectPreview);
    clearTimeout(magnetInspectTimer);
    if (/^magnet:\?xt=urn:btih:[a-zA-Z0-9]{16,}/i.test(val)) {
      magnetInspectTimer = setTimeout(() => inspectMagnetUrl(val, false), 450);
    }
  });
  document.getElementById("addMagnetInput").addEventListener("paste", () => {
    setTimeout(() => {
      const val = document.getElementById("addMagnetInput").value.trim();
      if (/^magnet:\?/i.test(val)) inspectMagnetUrl(val, true);
    }, 20);
  });
  document.getElementById("addMagnetInput").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      const val = document.getElementById("addMagnetInput").value.trim();
      if (val) inspectMagnetUrl(val, true);
    }
  });
  document.getElementById("btnInspectMagnet").addEventListener("click", () => {
    const val = document.getElementById("addMagnetInput").value.trim();
    if (val) inspectMagnetUrl(val, true);
  });
  document.getElementById("btnAddInlineCat").addEventListener("click", openInlineCategoryCreator);
  document.getElementById("btnBrowseInlineCatPath").addEventListener("click", () => {
    sendIpc("browse_folder", { target: "add_inline_cat_path" });
  });
  document.getElementById("btnSaveInlineCat").addEventListener("click", saveInlineCategory);
  document.getElementById("btnCancelInlineCat").addEventListener("click", () => {
    document.getElementById("addInlineCatBox").classList.add("hidden");
  });
  document.getElementById("addInlineCatName").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      saveInlineCategory();
    }
  });
  document.getElementById("addInlineCatPath").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      saveInlineCategory();
    }
  });

  document.getElementById("addFileFilterInput").addEventListener("input", (e) => {
    addFileFilterQuery = e.target.value || "";
    applyAddFileFilter();
  });

  document.getElementById("btnAddSelectAll").addEventListener("click", () => {
    const hasFilter = addFileFilterQuery.trim().length > 0;
    const targetSet = hasFilter ? new Set(addFilteredFiles.map((f) => f.index)) : null;
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      if (!targetSet || targetSet.has(f.index)) {
        f.checked = true;
        if (f.priority === 0) f.priority = 1;
      }
    }
    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    lastRomFilterStats = null;
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
  });

  document.getElementById("btnAddSelectNone").addEventListener("click", () => {
    const hasFilter = addFileFilterQuery.trim().length > 0;
    const targetSet = hasFilter ? new Set(addFilteredFiles.map((f) => f.index)) : null;
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      if (!targetSet || targetSet.has(f.index)) {
        f.checked = false;
        f.priority = 0;
      }
    }
    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    lastRomFilterStats = null;
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
  });

  document.getElementById("chkVFileMaster").addEventListener("change", (e) => {
    const checked = e.target.checked;
    for (let i = 0; i < addFilesState.length; i += 1) {
      addFilesState[i].checked = checked;
      addFilesState[i].priority = checked ? (addFilesState[i].priority > 0 ? addFilesState[i].priority : 1) : 0;
    }
    document.getElementById("chkRom1G1R").checked = false;
    document.getElementById("chkRom1GAR").checked = false;
    document.getElementById("addRomRegionsRow").classList.add("hidden");
    lastRomFilterStats = null;
    updateAddRomSavingsBadge();
    refreshAddFilesUi();
  });

  // Virtualized File Table events (60fps rAF scroll + checkbox + inline rename + priority cycle)
  document.getElementById("vfileViewport").addEventListener("scroll", () => {
    if (vfileScrollRaf !== null) return;
    vfileScrollRaf = requestAnimationFrame(() => {
      vfileScrollRaf = null;
      renderVirtualFiles();
    });
  }, { passive: true });

  document.getElementById("vfileCanvas").addEventListener("change", (e) => {
    const chk = e.target.closest("[data-vfile-chk]");
    if (!chk) return;
    const idx = parseInt(chk.getAttribute("data-vfile-chk"), 10);
    const f = addFilesState.find((x) => x.index === idx);
    if (!f) return;
    f.checked = chk.checked;
    f.priority = f.checked ? (f.priority > 0 ? f.priority : 1) : 0;
    renderVirtualFiles();
    updateAddSelectedStats();
  });

  document.getElementById("vfileCanvas").addEventListener("click", (e) => {
    const renBtn = e.target.closest("[data-vfile-rename]");
    if (renBtn) {
      const idx = parseInt(renBtn.getAttribute("data-vfile-rename"), 10);
      editingFileIndex = editingFileIndex === idx ? null : idx;
      renderVirtualFiles();
      return;
    }
    const prioBtn = e.target.closest("[data-vfile-prio]");
    if (prioBtn) {
      const idx = parseInt(prioBtn.getAttribute("data-vfile-prio"), 10);
      const f = addFilesState.find((x) => x.index === idx);
      if (!f) return;
      const cycle = [0, 1, 2, 3];
      const nextPrio = cycle[(cycle.indexOf(f.priority) + 1) % cycle.length];
      f.priority = nextPrio;
      f.checked = nextPrio > 0;
      renderVirtualFiles();
      updateAddSelectedStats();
    }
  });

  document.getElementById("vfileCanvas").addEventListener("keydown", (e) => {
    const inp = e.target.closest("[data-vfile-rename-input]");
    if (!inp) return;
    const idx = parseInt(inp.getAttribute("data-vfile-rename-input"), 10);
    if (e.key === "Enter") {
      e.preventDefault();
      commitInlineFileRename(idx, inp.value);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      editingFileIndex = null;
      renderVirtualFiles();
    }
  });

  document.getElementById("vfileCanvas").addEventListener("focusout", (e) => {
    const inp = e.target.closest("[data-vfile-rename-input]");
    if (!inp) return;
    const idx = parseInt(inp.getAttribute("data-vfile-rename-input"), 10);
    if (editingFileIndex === idx) {
      commitInlineFileRename(idx, inp.value);
    }
  });

  // 1G1R / 1GAR ROM Filter Panel
  document.getElementById("chkRom1G1R").addEventListener("change", (e) => {
    if (e.target.checked) document.getElementById("chkRom1GAR").checked = false;
    applyRomFilterMode();
  });
  document.getElementById("chkRom1GAR").addEventListener("change", (e) => {
    if (e.target.checked) document.getElementById("chkRom1G1R").checked = false;
    applyRomFilterMode();
  });
  document.getElementById("addRomPreset").addEventListener("change", applyRomFilterMode);
  document.getElementById("chkRomHideBeta").addEventListener("change", applyRomFilterMode);
  document.getElementById("chkRomHideUnl").addEventListener("change", applyRomFilterMode);
  document.getElementById("addRomRegionChips").addEventListener("click", (e) => {
    const chip = e.target.closest("[data-rom-region]");
    if (!chip) return;
    const key = chip.getAttribute("data-rom-region");
    if (!key) return;
    const set = new Set(selected1garRegions);
    if (set.has(key)) {
      if (set.size > 1) set.delete(key);
    } else {
      set.add(key);
    }
    selected1garRegions = Array.from(set);
    chip.classList.toggle("active", set.has(key));
    applyRomFilterMode();
  });

  // Missing ROMs & DAT Popover
  document.getElementById("btnMissingRomsOnly").addEventListener("click", () => {
    if (addFilesState.length === 0) return;
    const savePath = document.getElementById("addSavePath").value.trim()
      || (appState && appState.settings && appState.settings.download_dir) || "";
    const folderName = document.getElementById("addCustomName").value.trim()
      || (pendingInspectPreview && pendingInspectPreview.name) || "";
    const layout = document.getElementById("addContentLayout").value || "subfolder";
    sendIpc("scan_missing_roms", {
      save_path: savePath,
      content_layout: layout,
      torrent_name: folderName,
      files: addFilesState.map((f) => ({
        index: f.index,
        name: f.name,
        relative_path: f.origPath,
        size_bytes: f.size_bytes
      }))
    });
  });

  document.getElementById("btnRomDatMenu").addEventListener("click", (e) => {
    e.stopPropagation();
    const menu = document.getElementById("addDatMenu");
    const isHidden = menu.classList.contains("hidden");
    closeAllCustomPopups();
    if (isHidden) menu.classList.remove("hidden");
  });

  document.getElementById("btnRomDatImport").addEventListener("click", () => {
    document.getElementById("addDatMenu").classList.add("hidden");
    sendIpc("import_dat_filter", {
      files: addFilesState.map((f) => ({
        index: f.index,
        name: f.name,
        relative_path: f.origPath,
        size_bytes: f.size_bytes
      }))
    });
  });

  document.getElementById("btnRomDatExport").addEventListener("click", () => {
    document.getElementById("addDatMenu").classList.add("hidden");
    const selected = addFilesState.filter((f) => f.checked && f.priority > 0);
    const list = selected.length > 0 ? selected : addFilesState;
    if (list.length === 0) return;
    const name = document.getElementById("addCustomName").value.trim()
      || (pendingInspectPreview && pendingInspectPreview.name) || "STORM TORRENT";
    sendIpc("export_dat_file", {
      name,
      files: list.map((f) => ({
        index: f.index,
        name: f.customName || f.name,
        relative_path: f.customName || f.origPath,
        size_bytes: f.size_bytes
      }))
    });
  });

  // Batch Rename Panel
  document.getElementById("btnToggleBatchRename").addEventListener("click", () => {
    document.getElementById("addBatchRenamePanel").classList.toggle("hidden");
  });

  document.getElementById("btnBatchApply").addEventListener("click", () => {
    if (!window.Storm1G1R || addFilesState.length === 0) return;
    const stripTags = document.getElementById("chkBatchStripTags").checked;
    const find = document.getElementById("inpBatchFind").value;
    const replace = document.getElementById("inpBatchReplace").value;
    const prefix = document.getElementById("inpBatchPrefix").value;
    const suffix = document.getElementById("inpBatchSuffix").value;

    const previewItems = addFilesState.map((f) => ({
      id: f.index,
      name: f.origPath,
      customName: f.customName || f.origPath,
      selected: f.checked && f.priority > 0
    }));
    const results = window.Storm1G1R.applyBatchRenamePreview(previewItems, {
      stripTags,
      find,
      replace,
      prefix,
      suffix,
      onlySelected: true
    });
    for (let i = 0; i < results.length; i += 1) {
      const r = results[i];
      if (!r.changed) continue;
      const f = addFilesState.find((x) => x.index === r.id);
      if (f) {
        f.customName = r.newName;
        renamedFilesMap.set(f.index, r.newName);
      }
    }
    refreshAddFilesUi();
  });

  document.getElementById("btnBatchReset").addEventListener("click", () => {
    document.getElementById("inpBatchFind").value = "";
    document.getElementById("inpBatchReplace").value = "";
    document.getElementById("inpBatchPrefix").value = "";
    document.getElementById("inpBatchSuffix").value = "";
    document.getElementById("chkBatchStripTags").checked = false;
    renamedFilesMap.clear();
    for (let i = 0; i < addFilesState.length; i += 1) {
      addFilesState[i].customName = null;
    }
    refreshAddFilesUi();
  });

  // Save as .torrent file
  document.getElementById("btnSaveTorrentFile").addEventListener("click", () => {
    const name = document.getElementById("addCustomName").value.trim()
      || (pendingInspectPreview && pendingInspectPreview.name) || "torrent";
    const url = activeAddTab === "magnet" ? document.getElementById("addMagnetInput").value.trim() : null;
    sendIpc("save_torrent_copy", {
      base64: pendingTorrentBase64 || null,
      url: url || null,
      info_hash: (pendingInspectPreview && pendingInspectPreview.hash) || extractMagnetBtih(url) || null,
      default_name: name,
      name
    });
  });

  document.getElementById("btnAddCancelDeleteTorrent").addEventListener("click", () => closeAddModal(true));

  document.getElementById("addTorrentForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const savePath = document.getElementById("addSavePath").value.trim() || null;
    const category = document.getElementById("addCategory").value || null;
    const customName = document.getElementById("addCustomName").value.trim() || null;
    const tags = addTagPicker ? addTagPicker.getTags() : [];
    const paused = !document.getElementById("addStartImmediate").checked;
    const addToTopOfQueue = document.getElementById("addTopOfQueue").checked;
    const sequential = document.getElementById("addSequential").checked;
    const firstLast = document.getElementById("addFirstLast").checked;
    const skipChecking = document.getElementById("addSkipChecking").checked;
    const contentLayout = document.getElementById("addContentLayout").value || "subfolder";
    const stopCondition = document.getElementById("addStopCondition").value || "none";
    const useTemp = document.getElementById("chkUseIncompletePath").checked;
    const tempPath = useTemp ? (document.getElementById("addIncompletePath").value.trim() || null) : null;
    const deleteSource = addModalSourcePath ? !!document.getElementById("chkAddDeleteSource").checked : false;

    let onlyFiles = null;
    const filePriorities = {};
    const renamedFiles = {};

    if (addFilesState.length > 0) {
      const selected = [];
      for (let i = 0; i < addFilesState.length; i += 1) {
        const f = addFilesState[i];
        filePriorities[f.index] = f.priority;
        if (f.checked && f.priority > 0) selected.push(f.index);
        if (f.customName && f.customName !== f.origPath) {
          renamedFiles[f.index] = f.customName;
        }
      }
      if (selected.length < addFilesState.length) {
        onlyFiles = selected;
      }
    }
    renamedFilesMap.forEach((val, key) => {
      if (val) renamedFiles[key] = val;
    });

    if (document.getElementById("chkRememberLastPath").checked && savePath) {
      updateSettingsPatch({ last_save_path: savePath });
    }

    if (activeAddTab === "file" && pendingTorrentBase64) {
      sendIpc("add_torrent_bytes", {
        base64: pendingTorrentBase64,
        save_path: savePath,
        rename: customName,
        paused,
        category,
        tags,
        only_files: onlyFiles,
        file_priorities: filePriorities,
        renamed_files: renamedFiles,
        sequential,
        first_last_piece: firstLast,
        skip_checking: skipChecking,
        content_layout: contentLayout,
        stop_condition: stopCondition,
        temp_path: tempPath,
        add_to_top_of_queue: addToTopOfQueue,
        source_path: addModalSourcePath || null,
        delete_source: deleteSource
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
        rename: customName,
        paused,
        category,
        tags,
        only_files: onlyFiles,
        file_priorities: filePriorities,
        renamed_files: renamedFiles,
        sequential,
        first_last_piece: firstLast,
        skip_checking: skipChecking,
        content_layout: contentLayout,
        stop_condition: stopCondition,
        temp_path: tempPath,
        add_to_top_of_queue: addToTopOfQueue
      });
    }
    addModalSourcePath = "";
    pendingTorrentBase64 = null;
    pendingInspectPreview = null;
    addFilesState = [];
    addFilteredFiles = [];
    renamedFilesMap.clear();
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
  document.getElementById("setUiDensity").addEventListener("change", (e) => updateSettingsPatch({ ui_density: e.target.value }));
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
  document.getElementById("setDeleteSourceOnAdd").addEventListener("change", (e) => updateSettingsPatch({ delete_source_torrent_on_add: e.target.checked }));
  document.getElementById("setDeleteSourceOnCancel").addEventListener("change", (e) => updateSettingsPatch({ delete_source_torrent_on_cancel: e.target.checked }));
  document.getElementById("setSaveTorrentBackup").addEventListener("change", (e) => updateSettingsPatch({ save_torrent_backup_copy: e.target.checked }));
  document.getElementById("setPreventSleep").addEventListener("change", (e) => updateSettingsPatch({ prevent_sleep_while_active: e.target.checked }));
  document.getElementById("setClipboardMagnetWatch").addEventListener("change", (e) => updateSettingsPatch({ clipboard_magnet_watch: e.target.checked }));
  document.getElementById("setSoundOnComplete").addEventListener("change", (e) => updateSettingsPatch({ sound_on_complete: e.target.checked }));
  const setSkipAddDlgEl = document.getElementById("setSkipAddDialog");
  if (setSkipAddDlgEl) {
    setSkipAddDlgEl.addEventListener("change", (e) => updateSettingsPatch({ skip_add_dialog: e.target.checked }));
  }
  document.getElementById("setOnAllComplete").addEventListener("change", (e) => updateSettingsPatch({ on_all_complete_action: e.target.value }));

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
  document.getElementById("btnSystemPresetCategories").addEventListener("click", createHomeCategoriesPreset);

  document.getElementById("btnExportSettings").addEventListener("click", () => {
    if (!appState || !appState.settings) return;
    const payload = JSON.stringify(appState.settings, null, 2);
    const blob = new Blob([payload], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "storm-torrent-settings-1.2.2.json";
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    window.__stormToast("success", tr("toast_settings_exported"));
  });

  document.getElementById("btnImportSettings").addEventListener("click", () => {
    document.getElementById("inpImportSettings").click();
  });

  document.getElementById("inpImportSettings").addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    e.target.value = "";
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result || "{}"));
        if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
          window.__stormToast("error", tr("toast_error"));
          return;
        }
        delete parsed.web_password_set;
        delete parsed.web_pin_set;
        updateSettingsPatch(parsed);
        window.__stormToast("success", tr("toast_settings_imported"));
      } catch (_) {
        window.__stormToast("error", tr("toast_error"));
      }
    };
    reader.readAsText(file);
  });

  // Category, Rename/Tag, Delete modals
  document.getElementById("btnBrowseCatPath").addEventListener("click", () => sendIpc("browse_folder", { target: "cat_save_path" }));
  document.getElementById("categoryForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const oldName = document.getElementById("catOldName").value.trim();
    const name = document.getElementById("catNameInput").value.trim();
    const savePath = document.getElementById("catPathInput").value.trim();
    if (!name) return;
    if (oldName) {
      sendIpc("update_category", { old_name: oldName, name, save_path: savePath });
    } else {
      sendIpc("create_category", { name, save_path: savePath });
    }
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
      const nextTags = editTagPicker ? editTagPicker.getTags() : [];
      const toAdd = nextTags.filter((x) => !editTagInitialTags.includes(x));
      const toRemove = editTagInitialTags.filter((x) => !nextTags.includes(x));
      if (toAdd.length > 0) sendIpc("add_tags", { hashes, tags: toAdd });
      if (toRemove.length > 0) sendIpc("remove_tags", { hashes, tags: toRemove });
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
      if (id === "addModal") {
        closeAddModal(false);
      } else if (id) {
        document.getElementById(id).classList.add("hidden");
      }
    });
  });

  document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop) {
        if (backdrop.id === "addModal") closeAddModal(false);
        else backdrop.classList.add("hidden");
      }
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

  // Track Shift key so Shift+Open bypasses skip_add_dialog
  window.addEventListener("keydown", (e) => { isShiftHeld = e.shiftKey; });
  window.addEventListener("keyup", (e) => { isShiftHeld = e.shiftKey; });
  window.addEventListener("blur", () => { isShiftHeld = false; });

  // Keyboard Shortcuts: Ctrl+O, Ctrl+A, Space, Delete, ESC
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

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a") {
      const list = getFilteredTorrents();
      if (list.length > 0) {
        e.preventDefault();
        selectedHashes.clear();
        list.forEach((t) => selectedHashes.add(t.hash));
        selectedHash = list[0].hash;
        lastClickedHash = list[0].hash;
        renderToolbarState();
        renderTorrentsList();
        renderDetailsDrawer();
      }
      return;
    }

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

  // Initialize Custom Dropdowns, Tag Pickers, Resizable/Draggable Modals
  upgradeDropdown(document.getElementById("sortSelect"), { inline: true, compact: true });
  upgradeDropdown(document.getElementById("addMgmtMode"));
  upgradeDropdown(document.getElementById("addStopCondition"));
  upgradeDropdown(document.getElementById("addContentLayout"));
  upgradeDropdown(document.getElementById("addRomPreset"));
  upgradeDropdown(document.getElementById("addCategory"), {
    actionLabel: () => tr("create_category_inline"),
    onAction: openInlineCategoryCreator
  });
  upgradeDropdown(document.getElementById("setLang"));
  upgradeDropdown(document.getElementById("setScale"));
  upgradeDropdown(document.getElementById("setViewMode"));
  upgradeDropdown(document.getElementById("setUiDensity"));
  upgradeDropdown(document.getElementById("setOnAllComplete"));
  upgradeDropdown(document.getElementById("renameCategorySelect"));

  addTagPicker = createTagPicker("addTagPicker");
  editTagPicker = createTagPicker("editTagPicker");
  initResizableDraggableModals();

  // Initial mount handshake
  requestAnimationFrame(() => requestAnimationFrame(() => sendIpc("ui_ready", {})));
})();
