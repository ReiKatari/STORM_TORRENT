(() => {
  "use strict";

  function setSafeHtml(el, html) {
    if (!el) return;
    if (window.STORM_PRISM && window.STORM_PRISM.SafeHtml && typeof window.STORM_PRISM.SafeHtml.setSafeHtml === "function") {
      window.STORM_PRISM.SafeHtml.setSafeHtml(el, html);
      return;
    }
    el.textContent = "";
  }
  const APPROVED_ICON_PACKS = [
    { id: "sculpted_toy_hd", key: "pack_sculpted_toy_hd" },
    { id: "ultra_gloss_3d", key: "pack_ultra_gloss_3d" },
    { id: "jewel_enamel_chrome", key: "pack_jewel_enamel_chrome" },
    { id: "hyper_vector_25d", key: "pack_hyper_vector_25d" },
    { id: "studio_cel_vivid", key: "pack_studio_cel_vivid" },
    { id: "anodized_neon_precision", key: "pack_anodized_neon_precision" },
    { id: "crisp_optical_glass", key: "pack_crisp_optical_glass" },
    { id: "vivid_porcelain_3d", key: "pack_vivid_porcelain_3d" },
    { id: "premium_ink_vivid", key: "pack_premium_ink_vivid" },
    { id: "luxe_electro_3d", key: "pack_luxe_electro_3d" }
  ];
  function renderPrismIcon(key, size, packId, onAccent) {
    const pk = normalizeIconPack(packId || document.body.getAttribute("data-icon-pack"));
    if (window.STORM_PRISM && window.STORM_PRISM.PrismIcons && typeof window.STORM_PRISM.PrismIcons.render === "function") {
      return window.STORM_PRISM.PrismIcons.render(key, size || 18, pk, !!onAccent);
    }
    return "";
  }
  function renderMonolithIcon(key, size, extraClass, onAccent) {
    const svg = renderPrismIcon(key, size || 16, null, onAccent);
    if (!svg || !extraClass) return svg;
    return svg.replace('class="storm-ico ', `class="storm-ico ${escapeHtml(extraClass)} `);
  }
  function applyDesktopPrismIcons(packId) {
    const pk = normalizeIconPack(packId || document.body.getAttribute("data-icon-pack"));
    if (window.STORM_PRISM && window.STORM_PRISM.PrismIcons && typeof window.STORM_PRISM.PrismIcons.upgradeDom === "function") {
      window.STORM_PRISM.PrismIcons.upgradeDom(document, pk);
    }
    // Keep icon-pack preview tiles synced to their own respective packs
    document.querySelectorAll("#iconPackGrid [data-set-icon-pack]").forEach((tile) => {
      const tilePack = normalizeIconPack(tile.getAttribute("data-set-icon-pack"));
      const tileSvg = tile.querySelector("svg[data-monolith-icon], svg[data-storm-icon]");
      if (tileSvg && tileSvg.getAttribute("data-storm-pack") !== tilePack) {
        const w = document.createElement("span");
        setSafeHtml(w, renderPrismIcon("torrent", 24, tilePack, false));
        if (w.firstElementChild) tileSvg.replaceWith(w.firstElementChild);
      }
    });
  }
  function syncDesktopLangFlag() {
    const sel = document.getElementById("setLang");
    if (!sel || !window.STORM_PRISM || !window.STORM_PRISM.LanguageFlags) return;
    const row = sel.closest(".form-row") || sel.parentElement;
    if (!row) return;
    let flagWrap = row.querySelector(".storm-lang-flag-wrap");
    if (!flagWrap) {
      flagWrap = document.createElement("span");
      flagWrap.className = "storm-lang-flag-wrap";
      const lbl = row.querySelector(".form-label, label");
      if (lbl) lbl.insertAdjacentElement("beforeend", flagWrap);
      else row.insertBefore(flagWrap, sel);
    }
    setSafeHtml(flagWrap, window.STORM_PRISM.LanguageFlags.renderLanguageFlag(sel.value || "auto", 22, 15));
  }
  let _lastSpeedChartFp = "";
  let _lastPieceMapFp = "";
  let _resizeRafId = 0;
  let _dlpWatermarkActive = false;
  function renderAboutPrismExtras(ver) {
    const api = window.STORM_PRISM;
    if (!api) return;
    const aboutPanel = document.getElementById("spAbout");
    if (!aboutPanel) return;
    let strip = document.getElementById("prismAboutExtras");
    if (!strip) {
      strip = document.createElement("div");
      strip.id = "prismAboutExtras";
      strip.className = "storm-legal-card";
      aboutPanel.appendChild(strip);
    }
    const platHtml = api.PlatformIcons
      ? ["windows", "android", "linux", "macos", "web"].map((pid) =>
          `<span class="storm-platform-chip">${api.PlatformIcons.renderPlatformIcon(pid, 16)}<span>${escapeHtml(pid.toUpperCase())}</span></span>`
        ).join("")
      : "";
    const reqs = api.ItRequisitesCard ? api.ItRequisitesCard.get() : { organization: "STORM TEAM", site: "stormgamesworld.ru" };
    setSafeHtml(strip, `
      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
        <span class="storm-design-badge" data-design-system="STORM PRISM">STORM PRISM</span>
        <span class="storm-version-badge" data-app-version="${escapeHtml(ver)}">${escapeHtml(ver)}</span>
        <span id="aboutChecksumHost"></span>
        <span id="aboutDualStatusHost" class="storm-dual-status-host"></span>
      </div>
      <div class="storm-platform-strip">${platHtml}</div>
      <div class="storm-security-tools">
        <button class="btn-3d btn-ghost btn-sm" id="btnPrismEula" type="button">EULA</button>
        <button class="btn-3d btn-ghost btn-sm" id="btnPrismLicenses" type="button">Licenses</button>
        <button class="btn-3d btn-ghost btn-sm" id="btnPrismConsent" type="button">Consent Log</button>
        <button class="btn-3d btn-ghost btn-sm" id="btnPrismSessionLock" type="button">Lock Session</button>
        <button class="btn-3d btn-ghost btn-sm" id="btnPrismDlpToggle" type="button">DLP Watermark</button>
      </div>
      <div style="margin-top:8px;font-size:11px;opacity:0.85;">${escapeHtml(reqs.organization)} | ${escapeHtml(reqs.site || "")} | ${escapeHtml(reqs.standard || "")}</div>
    `);
    const chkHost = document.getElementById("aboutChecksumHost");
    if (chkHost && api.ChecksumBadge && typeof api.ChecksumBadge.fromText === "function") {
      api.ChecksumBadge.fromText(`STORM_TORRENT:${ver}:STORM_PRISM:5.0.0`).then((res) => {
        if (chkHost.isConnected && res && res.element) {
          chkHost.replaceChildren(res.element);
        }
      }).catch((err) => { console.debug("[PRISM:checksum]", err); });
    }
    const dsHost = document.getElementById("aboutDualStatusHost");
    if (dsHost && api.DualStatus) {
      dsHost.replaceChildren(api.DualStatus.render("ok", "STORM PRISM 5.0.0"));
    }
    const bEula = document.getElementById("btnPrismEula");
    if (bEula) bEula.onclick = () => api.EulaGate && api.EulaGate.open();
    const bLic = document.getElementById("btnPrismLicenses");
    if (bLic) bLic.onclick = () => api.Dialog && api.Dialog.open({ title: "Licenses", message: (api.LicenseViewer ? api.LicenseViewer.renderList().join(" | ") : "STORM TEAM"), confirmLabel: "OK", cancelLabel: tr("close", "Close") });
    const bCon = document.getElementById("btnPrismConsent");
    if (bCon) bCon.onclick = () => api.Dialog && api.Dialog.open({ title: "Consent Log (152-FZ/GDPR)", message: (api.ConsentLog ? JSON.stringify(api.ConsentLog.readAll()) : "[]"), confirmLabel: "OK", cancelLabel: tr("close", "Close") });
    const bLock = document.getElementById("btnPrismSessionLock");
    if (bLock) bLock.onclick = () => api.SessionLock && api.SessionLock.lock();
    const bDlp = document.getElementById("btnPrismDlpToggle");
    if (bDlp) bDlp.onclick = () => {
      if (!api.DlpWatermark) return;
      _dlpWatermarkActive = !_dlpWatermarkActive;
      if (_dlpWatermarkActive) api.DlpWatermark.enable(`STORM TORRENT ${ver}`);
      else api.DlpWatermark.disable();
      if (api.Toast) api.Toast.show(_dlpWatermarkActive ? "DLP Watermark ON" : "DLP Watermark OFF");
    };
  }
  function syncLiveDualStatus(online) {
    const livePill = document.getElementById("livePill");
    if (!livePill || !window.STORM_PRISM || !window.STORM_PRISM.DualStatus) return;
    let host = livePill.querySelector(".storm-dual-status-host");
    if (!host) {
      host = document.createElement("span");
      host.className = "storm-dual-status-host";
      livePill.appendChild(host);
    }
    const kind = online ? "ok" : "warn";
    const label = online ? tr("live_status", "LIVE") : tr("offline_status", "OFFLINE");
    if (host.dataset.dsKey !== `${kind}:${label}`) {
      host.dataset.dsKey = `${kind}:${label}`;
      host.replaceChildren(window.STORM_PRISM.DualStatus.render(kind, label));
    }
  }
  function buildPrismPaletteCommands() {
    const cmds = [
      { label: tr("add_torrent", "Add Torrent"), cat: "Action", shortcut: "Ctrl+O", run: () => openAddModal("magnet") },
      { label: tr("tip_settings", "Settings"), cat: "Nav", shortcut: "Ctrl+,", run: () => openSettingsModal("appearance") },
      { label: tr("tip_guide", "User Guide"), cat: "Help", shortcut: "F1", run: () => openGuideModal() },
      { label: tr("compact_mode", "Compact Mode"), cat: "View", run: () => { const b = document.getElementById("btnCompact"); if (b) b.click(); } },
      { label: "Toggle Fullscreen", cat: "View", shortcut: "F11", run: () => toggleWindowFullscreen() },
      { label: "About STORM TORRENT 3.2.8", cat: "Nav", run: () => openSettingsModal("about") },
      { label: "Lock Session", cat: "Security", run: () => window.STORM_PRISM && window.STORM_PRISM.SessionLock && window.STORM_PRISM.SessionLock.lock() }
    ];
    THEMES.forEach((th) => {
      cmds.push({ label: `Theme: ${th.name}`, cat: "Theme", run: () => updateSettingsPatch({ theme: th.id }) });
    });
    const list = (appState && Array.isArray(appState.torrents)) ? appState.torrents.slice(0, 40) : [];
    list.forEach((t) => {
      cmds.push({
        label: t.name || t.hash,
        cat: "Torrent",
        run: () => {
          selectedHash = t.hash;
          renderTorrentsList();
          renderDetailsDrawer();
        }
      });
    });
    return cmds;
  }

  const THEMES = window.STORM_THEMES || [];
  const NAV_STRUCTURES = window.STORM_NAV_STRUCTURES || [
    { id: "s1", key: "struct_s1" },
    { id: "s2", key: "struct_s2" },
    { id: "s3", key: "struct_s3" },
    { id: "s4", key: "struct_s4" },
    { id: "s5", key: "struct_s5" }
  ];
  const ICON_PACKS = APPROVED_ICON_PACKS;
  const LAYOUT_VIEWS = window.STORM_LAYOUT_VIEWS || [
    { id: "flagship", key: "view_flagship" },
    { id: "compact", key: "view_compact" },
    { id: "minimal", key: "view_minimal" },
    { id: "cybergrid", key: "view_cybergrid" }
  ];
  function normalizeThemeId(raw) {
    if (window.STORM_NORMALIZE_THEME) return window.STORM_NORMALIZE_THEME(raw);
    return String(raw || "midnight").trim().toLowerCase() || "midnight";
  }
  function themeCssClass(raw) {
    if (window.STORM_THEME_CSS_CLASS) return window.STORM_THEME_CSS_CLASS(raw);
    return `theme-${normalizeThemeId(raw).replace(/_/g, "-")}`;
  }
  function isLightTheme(raw) {
    if (window.STORM_IS_LIGHT_THEME) return window.STORM_IS_LIGHT_THEME(raw);
    return ["day", "dream", "elements", "city"].includes(normalizeThemeId(raw));
  }
  function normalizeNavStructure(raw) {
    const v = String(raw || "s1").trim().toLowerCase();
    return ["s1", "s2", "s3", "s4", "s5"].includes(v) ? v : "s1";
  }
  function normalizeIconPack(raw) {
    const v = String(raw || "sculpted_toy_hd").trim().toLowerCase();
    return APPROVED_ICON_PACKS.some((p) => p.id === v) ? v : "sculpted_toy_hd";
  }
  function normalizeLayoutView(raw) {
    const v = String(raw || "flagship").trim().toLowerCase();
    return ["flagship", "compact", "minimal", "cybergrid"].includes(v) ? v : "flagship";
  }
  let lastMaxBtnRectFp = "";
  let cmdPaletteSelectedIdx = 0;
  let cmdPaletteItems = [];
  const ACCENTS = window.STORM_ACCENTS || [];
  const FONTS = window.STORM_FONTS || [];
  const LANGS = window.STORM_LANGS || [];
  const MULTI_SCRIPT_FALLBACK = '"Noto Sans CJK SC", "Noto Sans CJK JP", "Noto Sans Devanagari", "Noto Sans Arabic", "Noto Nastaliq Urdu", "Noto Sans Bengali", "Segoe UI", system-ui, sans-serif';
  const FONT_STACKS = {
    "Century Gothic": `"Century Gothic", "Trebuchet MS", ${MULTI_SCRIPT_FALLBACK}`,
    "Inter": `"Inter", "Segoe UI", ${MULTI_SCRIPT_FALLBACK}`,
    "Plus Jakarta Sans": `"Plus Jakarta Sans", "Bahnschrift", ${MULTI_SCRIPT_FALLBACK}`,
    "Geist": `"Geist", "Calibri", ${MULTI_SCRIPT_FALLBACK}`,
    "Manrope": `"Manrope", "Corbel", ${MULTI_SCRIPT_FALLBACK}`,
    "Outfit": `"Outfit", "Candara", ${MULTI_SCRIPT_FALLBACK}`,
    "Montserrat": `"Montserrat", "Trebuchet MS", ${MULTI_SCRIPT_FALLBACK}`,
    "Rubik": `"Rubik", "Verdana", ${MULTI_SCRIPT_FALLBACK}`,
    "Rajdhani": `"Rajdhani", "Franklin Gothic Medium", ${MULTI_SCRIPT_FALLBACK}`,
    "JetBrains Mono": `"JetBrains Mono", "Consolas", "Noto Sans Mono CJK SC", monospace`,
    "Cascadia Code": `"Cascadia Code", "Cascadia Mono", "Courier New", "Noto Sans Mono CJK SC", monospace`
  };
  const previewHover = { theme: null, accent: null, font: null };
  const ACCENT_BUTTON_GRADIENTS = {
    "#8B5CF6": { top: "#7c3aed", bot: "#6d28d9" },
    "#06B6D4": { top: "#0e7490", bot: "#155e75" },
    "#3B82F6": { top: "#2563eb", bot: "#1d4ed8" },
    "#6366F1": { top: "#4f46e5", bot: "#4338ca" },
    "#14B8A6": { top: "#0f766e", bot: "#115e59" },
    "#10B981": { top: "#047857", bot: "#065f46" },
    "#84CC16": { top: "#4d7c0f", bot: "#3f6212" },
    "#F59E0B": { top: "#b45309", bot: "#92400e" },
    "#F97316": { top: "#c2410c", bot: "#9a3412" },
    "#EF4444": { top: "#dc2626", bot: "#b91c1c" },
    "#F43F5E": { top: "#e11d48", bot: "#be123c" },
    "#EC4899": { top: "#db2777", bot: "#be185d" },
    "#E2E8F0": { top: "#475569", bot: "#334155" }
  };
  function resolveAccentButtonGradient(hex) {
    const key = String(hex || "#8B5CF6").trim().toUpperCase();
    return ACCENT_BUTTON_GRADIENTS[key] || ACCENT_BUTTON_GRADIENTS["#8B5CF6"];
  }
  function accentForegroundColor(_hex) {
    return "#ffffff";
  }
  function normalizeFontId(raw) {
    const t = String(raw || "").trim();
    if (!t) return "Century Gothic";
    if (t.toLowerCase() === "orbitron") return "Rajdhani";
    return FONT_STACKS[t] ? t : "Century Gothic";
  }
  const modalOpenStack = [];
  let manualUpdateCheck = false;
  let settingsResizeTimer = null;

  const EXTRA_TEXT = {
    ru: {
      sidebar_tags: "ТЕГИ",
      health_ram: "Память процесса",
      kpi_traffic: "Трафик сессии",
      detail_first_last: "Сначала первый и последний фрагмент",
      detail_limits: "Лимиты (КБ/с):",
      boost_trackers: "Ускорить трекерами",
      reannounce: "Переанонс",
      reseed_signal: "Позвать сидеров",
      reseed_request: "Запросить сидирование",
      reseed_tip: "Подать сигнал трекерам/DHT и отправить письмо автору",
      reseed_copied: "Текст просьбы скопирован",
      reseed_smtp_ok: "Настроен",
      reseed_smtp_off: "Не настроен",
      reseed_no_emails: "Email автора в метаданных не найден - введите вручную или используйте ссылку трекера",
      reseed_no_urls: "Ссылки на тему/трекер не найдены",
      reseed_last_signal: "Последний сигнал",
      reseed_last_email: "Последнее письмо",
      reseed_never: "не отправлялся",
      reseed_section_title: "Сигнал авторам и SMTP-сидирование",
      reseed_auto_signal: "Автоматически подавать сигнал трекерам и DHT при простое недогруженной раздачи",
      reseed_auto_email: "Автоматически отправлять письмо автору через SMTP при длительном простое",
      reseed_stall_mins: "Ожидание до сигнала (мин)",
      reseed_cooldown_hours: "Антиспам-интервал (ч)",
      reseed_default_email: "Резервный email получателя (если в метаданных торрента нет email)",
      smtp_host: "SMTP-сервер",
      smtp_port: "Порт SMTP",
      smtp_tls_mode: "Шифрование SMTP",
      smtp_from: "Email отправителя (From)",
      smtp_user: "Логин SMTP",
      smtp_pass: "Пароль SMTP (DPAPI)",
      smtp_test_btn: "Проверить SMTP",
      reseed_modal_title: "Запрос сидирования",
      reseed_detected_emails: "Найденные email авторов из метаданных",
      reseed_detected_urls: "Ссылки на тему / трекер",
      reseed_to: "Email получателя",
      reseed_subject: "Тема письма",
      reseed_body: "Текст просьбы о сидировании",
      reseed_open_settings: "Настройки SMTP",
      reseed_copy_body: "Копировать текст",
      reseed_mailto_btn: "Почтовый клиент (mailto:)",
      reseed_tracker_signal_btn: "Подать сигнал трекерам/DHT",
      reseed_send_smtp_btn: "Отправить письмо (SMTP)",
      reseed_smtp_missing_hint: "SMTP не настроен: вы можете подать сигнал трекерам/DHT, открыть почтовый клиент (mailto:) или указать SMTP в Настройках -> Автоматизация.",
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
      seed_time_limit: "Лимит времени раздачи (минуты)",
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
      no_files_matching: "Файлы по фильтру не найдены",
      tracker_message: "Сообщение",
      tracker_working: "Работает",
      add_trackers_title: "Добавить трекеры",
      trackers_multiline_label: "Адреса трекеров (по одному в строке)"
    },
    en: {
      sidebar_tags: "TAGS",
      health_ram: "Process Memory",
      kpi_traffic: "Session Traffic",
      detail_first_last: "First and last piece first",
      detail_limits: "Limits (KiB/s):",
      boost_trackers: "Boost Trackers",
      reannounce: "Reannounce",
      reseed_signal: "Request Reseed",
      reseed_request: "Request Reseed",
      reseed_tip: "Signal trackers/DHT and email torrent author",
      reseed_copied: "Reseed message copied",
      reseed_smtp_ok: "Configured",
      reseed_smtp_off: "Not configured",
      reseed_no_emails: "No author email found in metadata - enter manually or open tracker link",
      reseed_no_urls: "No tracker/topic URLs found",
      reseed_last_signal: "Last signal",
      reseed_last_email: "Last email",
      reseed_never: "never",
      reseed_section_title: "Author Reseed Signal & SMTP",
      reseed_auto_signal: "Automatically signal trackers and DHT when an incomplete torrent stalls",
      reseed_auto_email: "Automatically email the author via SMTP after prolonged stall",
      reseed_stall_mins: "Stall delay before signal (min)",
      reseed_cooldown_hours: "Anti-spam cooldown (h)",
      reseed_default_email: "Fallback recipient email (when torrent metadata has no email)",
      smtp_host: "SMTP server",
      smtp_port: "SMTP port",
      smtp_tls_mode: "SMTP encryption",
      smtp_from: "Sender email (From)",
      smtp_user: "SMTP username",
      smtp_pass: "SMTP password (DPAPI)",
      smtp_test_btn: "Test SMTP",
      reseed_modal_title: "Reseed Request",
      reseed_detected_emails: "Author emails found in metadata",
      reseed_detected_urls: "Topic / tracker links",
      reseed_to: "Recipient email",
      reseed_subject: "Subject",
      reseed_body: "Reseed request message",
      reseed_open_settings: "SMTP Settings",
      reseed_copy_body: "Copy Message",
      reseed_mailto_btn: "Email App (mailto:)",
      reseed_tracker_signal_btn: "Signal Trackers/DHT",
      reseed_send_smtp_btn: "Send Email (SMTP)",
      reseed_smtp_missing_hint: "SMTP is not configured: signal trackers/DHT, open your email app (mailto:), or configure SMTP in Settings -> Automation.",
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
      dl_limit_label: "Download Limit",
      ul_limit_label: "Upload Limit",
      private_torrent: "Private Torrent",
      yes: "Yes",
      no: "No",
      tags_label: "Tags",
      edit_tags: "Edit Tags",
      clear_selection: "Clear Selection",
      load_metadata: "Load Metadata",
      no_files_loaded: "No files loaded yet (paste Magnet or select .torrent)",
      no_files_matching: "No matching files",
      tracker_message: "Message",
      tracker_working: "Working",
      add_trackers_title: "Add Trackers",
      trackers_multiline_label: "Tracker URLs (one per line)"
    }
  };

  const FALLBACK_V13 = {
    ru: {
      minervaErrConnectionRefused: "Не удалось подключиться к STORM MINERVA ({url}) - сервер не запущен или порт закрыт.",
      minervaErrTimeout: "Превышено время ожидания ответа от STORM MINERVA ({url}).",
      minervaErrDns: "Не удалось распознать адрес сервера STORM MINERVA ({url}).",
      minervaErrHttp: "Сервер STORM MINERVA ({url}) вернул ошибку HTTP {status}.",
      minervaErrInvalidUrl: "Некорректный адрес STORM MINERVA ({url}).",
      minervaErrCsrf: "Ошибка проверки безопасности CSRF при обращении к STORM MINERVA ({url}).",
      minervaErrNetwork: "Сетевая ошибка при подключении к STORM MINERVA ({url}).",
      minervaConnectedTo: "Подключено к STORM MINERVA ({url})",
      minervaAutoSyncHint: "При включении настройки и статусы загрузок автоматически передаются в локальный контур STORM MINERVA.",
      kpiLimitUnlimited: "Без ограничений",
      kpiLimitValue: "Лимит: {limit}",
      kpiPeersLabel: "Подключено пиров: {count}",
      kpiRatioLabel: "Коэффициент сессии: {ratio}",
      pieceMapDone: "Загружено",
      pieceMapActive: "В процессе / проверка",
      pieceMapMissing: "Ожидает",
      pieceMapModeExact: "Точная карта",
      pieceMapModeChecking: "Проверка хеша",
      pieceMapModeEstimated: "Оценка по файлам",
      pieceMapTooltip: "Фрагменты {from}-{to} - {status} ({pct}%)",
      graphPeakDl: "Пик загрузки",
      graphPeakUl: "Пик отдачи",
      graphAvgDl: "Средняя загрузка",
      graphAvgUl: "Средняя отдача",
      graphHoverTime: "{sec} сек назад",
      logFilterAll: "Все",
      logFilterInfo: "Информация",
      logFilterWarn: "Предупреждения",
      logFilterError: "Ошибки",
      logCopyBtn: "Копировать журнал",
      logCopied: "Журнал скопирован в буфер обмена",
      queueTop: "В начало очереди",
      queueUp: "Поднять в очереди",
      queueDown: "Опустить в очереди",
      queueBottom: "В конец очереди",
      trackerAddInline: "Добавить трекеры",
      trackerReannounce: "Переанонс",
      trackerBoost: "Ускорить публичными трекерами",
      trackerStatusPaused: "На паузе",
      trackerStatusUpdating: "Обновление",
      mobilePieceMap: "Карта фрагментов"
    },
    en: {
      minervaErrConnectionRefused: "Could not connect to STORM MINERVA ({url}) - service is not running or port is closed.",
      minervaErrTimeout: "Connection to STORM MINERVA ({url}) timed out.",
      minervaErrDns: "Could not resolve STORM MINERVA host ({url}).",
      minervaErrHttp: "STORM MINERVA ({url}) returned HTTP error {status}.",
      minervaErrInvalidUrl: "Invalid STORM MINERVA address ({url}).",
      minervaErrCsrf: "CSRF verification failed when contacting STORM MINERVA ({url}).",
      minervaErrNetwork: "Network error while connecting to STORM MINERVA ({url}).",
      minervaConnectedTo: "Connected to STORM MINERVA ({url})",
      minervaAutoSyncHint: "When enabled, settings and transfer status automatically sync with local STORM MINERVA.",
      kpiLimitUnlimited: "Unlimited",
      kpiLimitValue: "Limit: {limit}",
      kpiPeersLabel: "Connected peers: {count}",
      kpiRatioLabel: "Session ratio: {ratio}",
      pieceMapDone: "Downloaded",
      pieceMapActive: "Active / Checking",
      pieceMapMissing: "Pending",
      pieceMapModeExact: "Exact map",
      pieceMapModeChecking: "Checking hash",
      pieceMapModeEstimated: "Estimated",
      pieceMapTooltip: "Pieces {from}-{to} - {status} ({pct}%)",
      graphPeakDl: "Peak Download",
      graphPeakUl: "Peak Upload",
      graphAvgDl: "Average Download",
      graphAvgUl: "Average Upload",
      graphHoverTime: "{sec} sec ago",
      logFilterAll: "All",
      logFilterInfo: "Info",
      logFilterWarn: "Warnings",
      logFilterError: "Errors",
      logCopyBtn: "Copy Log",
      logCopied: "Log copied to clipboard",
      queueTop: "Move to top",
      queueUp: "Move up",
      queueDown: "Move down",
      queueBottom: "Move to bottom",
      trackerAddInline: "Add Trackers",
      trackerReannounce: "Reannounce",
      trackerBoost: "Boost Public Trackers",
      trackerStatusPaused: "Paused",
      trackerStatusUpdating: "Updating",
      mobilePieceMap: "Piece Map"
    }
  };

  const FALLBACK_V20 = {
    ru: {
      stateCheckingPct: "Проверка: {pct}%",
      stateForcedDl: "Принудительная загрузка",
      stateForcedUp: "Принудительная раздача",
      runtimeGameMode: "Игровой режим",
      runtimeVpnKillSwitch: "VPN Kill Switch",
      runtimeDiskGuard: "Мало места на диске",
      schedModeNormal: "Обычный",
      schedModeAlt: "Тихий лимит",
      schedModePaused: "Пауза",
      schedModeTurbo: "Турбо",
      sideDiskIo: "Диск I/O",
      miniWidgetTip: "Плавающий мини-виджет",
      btnCreator: "Создать торрент",
      btnRss: "RSS",
      btnStats: "Статистика",
      btnColumns: "Колонки",
      colPickerTitle: "Колонки таблицы",
      colReset: "Сбросить",
      col_remaining: "Осталось",
      col_avg_speed: "Средн. скорость",
      col_availability: "Доступность",
      col_category: "Категория",
      col_added_on: "Добавлен",
      col_save_path: "Папка",
      filesViewTree: "Дерево",
      filesViewList: "Список",
      filesExpandAll: "Развернуть все",
      filesCollapseAll: "Свернуть все",
      filesShowMore: "Показать ещё ({count})",
      filesCountShort: "файлов",
      renameFileTitle: "Переименовать файл",
      renameFolderTitle: "Переименовать папку",
      renamePathLabel: "Относительный путь",
      editTrackerTitle: "Изменить URL трекера",
      trackerUrlLabel: "URL трекера",
      refreshTrackerList: "Обновить список трекеров",
      webSeedsTitle: "Веб-сиды (HTTP/HTTPS)",
      webSeedTest: "Проверить",
      webSeedTesting: "Проверка...",
      webSeedEmpty: "Веб-сиды не добавлены",
      stabAutomation: "Автоматизация",
      gameModeTitle: "Игровой режим",
      gameModeEnabled: "Включить игровой режим",
      gameModeFullscreen: "Автоопределение полноэкранных приложений",
      gameModeAction: "Действие при запуске игры",
      gameModeLimit: "Снизить скорость",
      gameModePause: "Пауза",
      gameModeDlLimit: "Лимит загрузки (КБ/с)",
      gameModeUlLimit: "Лимит отдачи (КБ/с)",
      gameModeProcesses: "Игровые процессы (через запятую или с новой строки)",
      gameModeActive: "Активен",
      gameModeIdle: "Ожидание",
      schedGridTitle: "Планировщик скорости 7x24",
      schedClear: "Очистить",
      postActionsTitle: "Действия после загрузки",
      autoMoveCompleted: "Автоматически перемещать завершённые загрузки",
      autoExtractArchives: "Автораспаковка архивов (.zip / .7z)",
      postCmdEnabled: "Запускать пользовательскую команду после завершения",
      postCmdHint: "Переменные: %N (имя), %F (путь к файлу/папке), %D (папка сохранения), %I (инфо-хеш), %C (категория), %T (теги)",
      diskGuardTitle: "Защита диска",
      diskGuardMinGb: "Минимальный запас свободного места (ГБ)",
      diskGuardTriggered: "Сработала защита",
      vpnBindTitle: "Привязка к интерфейсу и VPN Kill Switch",
      anyInterface: "Любой сетевой интерфейс",
      refreshBtn: "Обновить",
      vpnKillSwitchLabel: "VPN Kill Switch (пауза при обрыве интерфейса)",
      vpnAutoResumeLabel: "Автовозобновление при восстановлении VPN",
      vpnSafe: "Интерфейс активен",
      vpnDown: "Интерфейс недоступен",
      proxyTitle: "Прокси-сервер (SOCKS5 / HTTP)",
      proxyType: "Тип прокси",
      proxyHost: "Хост",
      proxyPort: "Порт",
      proxyUser: "Логин",
      proxyPass: "Пароль",
      ipBlocklistTitle: "IP-фильтр (блоклист)",
      blocklistEntries: "Записей: {count}",
      portDiagTitle: "Диагностика входящего порта (NAT / UPnP)",
      portDiagBtn: "Проверить порт",
      portChecking: "Проверка порта...",
      portOpen: "Порт открыт",
      portFirewalled: "Заблокирован / За NAT",
      portUnknown: "NAT / Статус неизвестен",
      trackerSubTitle: "Автоподписка на список трекеров",
      trackerSubRefresh: "Обновить сейчас",
      trackerSubAuto: "Автоматически обновлять список трекеров",
      windowsToastsLabel: "Нативные системные уведомления Windows Toast",
      floatingWidgetTitle: "Плавающий мини-виджет скорости",
      floatingWidgetOpacity: "Прозрачность",
      fullBackupTitle: "Полная резервная копия (.zip)",
      fullBackupDesc: "Экспорт и восстановление всех настроек, RSS, метаданных и статистики",
      exportBackupBtn: "Экспорт бэкапа",
      importBackupBtn: "Импорт бэкапа",
      createTorrentTitle: "Создать торрент (.torrent)",
      createSourceLabel: "Исходный файл или папка",
      createPickFile: "Файл",
      createPickFolder: "Папка",
      createOutputLabel: "Путь сохранения .torrent",
      createPieceLength: "Размер фрагмента",
      createAuto: "Авто",
      createPrivate: "Приватный торрент (отключить DHT/PEX)",
      createStartSeeding: "Начать раздачу после создания",
      createTags: "Теги (через запятую)",
      createComment: "Комментарий",
      createTrackers: "Трекеры (по одному в строке)",
      createWebSeeds: "Веб-сиды (HTTP/HTTPS, по одному в строке)",
      createBtn: "Создать",
      createHashing: "Хеширование фрагментов...",
      createDone: "Торрент-файл создан",
      rssModalTitle: "RSS-ленты и правила автозагрузки",
      rssRefreshAll: "Обновить все",
      rssAllFeeds: "Все ленты",
      rssTabItems: "Лента выпусков",
      rssTabRules: "Правила автозагрузки",
      rssNoFeeds: "Нет добавленных RSS-лент",
      rssNoItems: "Нет выпусков для отображения",
      rssNoRules: "Правила автозагрузки не настроены",
      rssDownloaded: "Загружено",
      rssDownloadBtn: "Скачать",
      rssRuleEditorTitle: "Редактор правила автозагрузки",
      rssNewRule: "Новое правило",
      rssRuleName: "Название правила",
      rssRuleEnabled: "Правило активно",
      rssRuleFeeds: "Ленты (пусто - все ленты)",
      rssRuleMust: "Должно содержать",
      rssRuleMustNot: "Исключить",
      rssRuleTags: "Теги (через запятую)",
      rssRuleRegex: "Использовать регулярные выражения (Regex)",
      rssRulePaused: "Добавлять на паузе",
      rssRule1g1r: "Применять фильтр ROM (1G1R / 1GAR)",
      rssSaveRule: "Сохранить правило",
      rssMatches: "Совпадений",
      statsModalTitle: "Статистика за всё время",
      statTotalDl: "Всего загружено",
      statTotalUl: "Всего отдано",
      statRatio: "Общий рейтинг",
      statPeakDl: "Пик загрузки",
      statPeakUl: "Пик отдачи",
      statCompleted: "Завершено / Время работы",
      statsDailyTitle: "Трафик за последние 30 дней",
      statsCategoriesTitle: "Распределение по категориям",
      statsNoCategories: "Нет данных по категориям",
      statsResetBtn: "Сбросить статистику",
      statsResetConfirm: "Сбросить всю статистику?",
      editBtn: "Изменить"
    },
    en: {
      stateCheckingPct: "Checking: {pct}%",
      stateForcedDl: "Forced Download",
      stateForcedUp: "Forced Seeding",
      runtimeGameMode: "Game Mode",
      runtimeVpnKillSwitch: "VPN Kill Switch",
      runtimeDiskGuard: "Low Disk Space",
      schedModeNormal: "Normal",
      schedModeAlt: "Quiet Limit",
      schedModePaused: "Paused",
      schedModeTurbo: "Turbo",
      sideDiskIo: "Disk I/O",
      miniWidgetTip: "Floating Mini-Widget",
      btnCreator: "Create Torrent",
      btnRss: "RSS",
      btnStats: "Statistics",
      btnColumns: "Columns",
      colPickerTitle: "Table Columns",
      colReset: "Reset",
      col_remaining: "Remaining",
      col_avg_speed: "Avg Speed",
      col_availability: "Availability",
      col_category: "Category",
      col_added_on: "Added On",
      col_save_path: "Save Path",
      filesViewTree: "Tree",
      filesViewList: "List",
      filesExpandAll: "Expand All",
      filesCollapseAll: "Collapse All",
      filesShowMore: "Show more ({count})",
      filesCountShort: "files",
      renameFileTitle: "Rename File",
      renameFolderTitle: "Rename Folder",
      renamePathLabel: "Relative Path",
      editTrackerTitle: "Edit Tracker URL",
      trackerUrlLabel: "Tracker URL",
      refreshTrackerList: "Refresh Tracker List",
      webSeedsTitle: "Web Seeds (HTTP/HTTPS)",
      webSeedTest: "Test",
      webSeedTesting: "Testing...",
      webSeedEmpty: "No web seeds added",
      stabAutomation: "Automation",
      gameModeTitle: "Game Mode",
      gameModeEnabled: "Enable Game Mode",
      gameModeFullscreen: "Auto-detect fullscreen apps",
      gameModeAction: "Action when gaming",
      gameModeLimit: "Throttle Speed",
      gameModePause: "Pause",
      gameModeDlLimit: "DL Limit (KiB/s)",
      gameModeUlLimit: "UL Limit (KiB/s)",
      gameModeProcesses: "Game processes (comma or newline separated)",
      gameModeActive: "Active",
      gameModeIdle: "Standby",
      schedGridTitle: "7x24 Speed Scheduler",
      schedClear: "Clear",
      postActionsTitle: "Post-Download Actions",
      autoMoveCompleted: "Auto-move completed downloads",
      autoExtractArchives: "Auto-extract archives (.zip / .7z)",
      postCmdEnabled: "Run custom command after completion",
      postCmdHint: "Variables: %N (name), %F (content path), %D (save dir), %I (info hash), %C (category), %T (tags)",
      diskGuardTitle: "Disk Space Guard",
      diskGuardMinGb: "Minimum free disk space (GB)",
      diskGuardTriggered: "Guard Triggered",
      vpnBindTitle: "Interface Binding & VPN Kill Switch",
      anyInterface: "Any network interface",
      refreshBtn: "Refresh",
      vpnKillSwitchLabel: "VPN Kill Switch (pause when interface drops)",
      vpnAutoResumeLabel: "Auto-resume when VPN reconnects",
      vpnSafe: "Interface Up",
      vpnDown: "Interface Down",
      proxyTitle: "Proxy Server (SOCKS5 / HTTP)",
      proxyType: "Proxy Type",
      proxyHost: "Host",
      proxyPort: "Port",
      proxyUser: "Username",
      proxyPass: "Password",
      ipBlocklistTitle: "IP Filter (Blocklist)",
      blocklistEntries: "Entries: {count}",
      portDiagTitle: "Incoming Port Diagnostics (NAT / UPnP)",
      portDiagBtn: "Test Port",
      portChecking: "Checking port...",
      portOpen: "Port Open",
      portFirewalled: "Firewalled / Behind NAT",
      portUnknown: "NAT / Status Unknown",
      trackerSubTitle: "Tracker List Auto-Subscription",
      trackerSubRefresh: "Refresh Now",
      trackerSubAuto: "Auto-update tracker list",
      windowsToastsLabel: "Native Windows Toast Notifications",
      floatingWidgetTitle: "Floating Speed Mini-Widget",
      floatingWidgetOpacity: "Opacity",
      fullBackupTitle: "Full Backup (.zip)",
      fullBackupDesc: "Export and restore all settings, RSS feeds, metadata, and statistics",
      exportBackupBtn: "Export Backup",
      importBackupBtn: "Import Backup",
      createTorrentTitle: "Create Torrent (.torrent)",
      createSourceLabel: "Source file or folder",
      createPickFile: "File",
      createPickFolder: "Folder",
      createOutputLabel: "Output .torrent path",
      createPieceLength: "Piece length",
      createAuto: "Auto",
      createPrivate: "Private torrent (disable DHT/PEX)",
      createStartSeeding: "Start seeding after creation",
      createTags: "Tags (comma separated)",
      createComment: "Comment",
      createTrackers: "Trackers (one per line)",
      createWebSeeds: "Web Seeds (HTTP/HTTPS, one per line)",
      createBtn: "Create",
      createHashing: "Hashing pieces...",
      createDone: "Torrent file created",
      rssModalTitle: "RSS Feeds & Auto-Download Rules",
      rssRefreshAll: "Refresh All",
      rssAllFeeds: "All Feeds",
      rssTabItems: "Release Feed",
      rssTabRules: "Auto-Download Rules",
      rssNoFeeds: "No RSS feeds added yet",
      rssNoItems: "No items to display",
      rssNoRules: "No auto-download rules configured",
      rssDownloaded: "Downloaded",
      rssDownloadBtn: "Download",
      rssRuleEditorTitle: "Auto-Download Rule Editor",
      rssNewRule: "New Rule",
      rssRuleName: "Rule Name",
      rssRuleEnabled: "Rule Enabled",
      rssRuleFeeds: "Feeds (empty = all feeds)",
      rssRuleMust: "Must contain",
      rssRuleMustNot: "Must not contain",
      rssRuleTags: "Tags (comma separated)",
      rssRuleRegex: "Use regular expressions (Regex)",
      rssRulePaused: "Add paused",
      rssRule1g1r: "Apply ROM filter (1G1R / 1GAR)",
      rssSaveRule: "Save Rule",
      rssMatches: "Matches",
      statsModalTitle: "Lifetime Statistics",
      statTotalDl: "All-Time Downloaded",
      statTotalUl: "All-Time Uploaded",
      statRatio: "Overall Ratio",
      statPeakDl: "Peak Download",
      statPeakUl: "Peak Upload",
      statCompleted: "Completed / Active Time",
      statsDailyTitle: "Last 30 Days Traffic",
      statsCategoriesTitle: "Storage by Category",
      statsNoCategories: "No category data yet",
      statsResetBtn: "Reset Statistics",
      statsResetConfirm: "Reset all lifetime statistics?",
      editBtn: "Edit"
    }
  };

  const DEFAULT_TABLE_COLUMNS = [
    { id: "name", visible: true, width: 280 },
    { id: "state", visible: true, width: 120 },
    { id: "progress", visible: true, width: 140 },
    { id: "size", visible: true, width: 112 },
    { id: "remaining", visible: true, width: 162 },
    { id: "dl_speed", visible: true, width: 156 },
    { id: "up_speed", visible: true, width: 146 },
    { id: "eta", visible: true, width: 150 },
    { id: "peers", visible: true, width: 116 },
    { id: "ratio", visible: true, width: 126 },
    { id: "category", visible: true, width: 116 },
    { id: "added_on", visible: true, width: 148 },
    { id: "avg_speed", visible: false, width: 148 },
    { id: "availability", visible: false, width: 126 },
    { id: "save_path", visible: false, width: 220 }
  ];

  const TABLE_COLUMNS_META = {
    name: { labelKey: "col_name", sortKey: "name", num: false },
    state: { labelKey: "col_status", sortKey: "state", num: false },
    progress: { labelKey: "col_progress", sortKey: "progress", num: false },
    size: { labelKey: "col_size", sortKey: "size", num: true },
    remaining: { labelKey: "colRemaining", sortKey: "remaining", num: true },
    dl_speed: { labelKey: "col_download_speed", sortKey: "dl_speed", num: true },
    up_speed: { labelKey: "col_upload_speed", sortKey: "up_speed", num: true },
    avg_speed: { labelKey: "colAvgSpeed", sortKey: "avg_speed", num: true },
    eta: { labelKey: "col_eta", sortKey: "eta", num: true },
    peers: { labelKey: "col_peers", sortKey: "peers", num: true },
    availability: { labelKey: "colAvailability", sortKey: "availability", num: true },
    ratio: { labelKey: "col_ratio", sortKey: "ratio", num: true },
    category: { labelKey: "colCategory", sortKey: "category", num: false },
    added_on: { labelKey: "colAddedOn", sortKey: "added", num: true },
    save_path: { labelKey: "colSavePath", sortKey: "save_path", num: false }
  };

  let latestPendingState = null;
  let stateRafId = null;
  const canvasSizeCache = new WeakMap();
  let lastRuntimeBadgesKey = "";
  let lastTableColsKey = "";
  let lastTableVisibleColsKey = "";
  let tableColResizing = false;

  // Detail Files Tree & Web Seeds state
  let detailFilesViewMode = "tree";
  const detailExpandedFolders = new Map();
  const detailFolderInitDone = new Set();
  const detailFolderLimits = new Map();
  let detailFlatListLimit = 300;
  let detailTreeCache = { key: "", root: null, tree: null, folderByPath: null };
  const webSeedTestResults = new Map();
  let lastDetailWebSeedsKey = "";

  // RSS, Scheduler, Network, Stats state
  let rssStore = { feeds: [], rules: [], seen_guids: [] };
  let rssSelectedFeedId = "";
  let rssActiveTab = "items";
  let rssItemSearch = "";
  let rssRecommendations = [];
  let rssRefreshing = false;
  let statsPeriodDays = 30;
  let inlineRenamingHash = null;
  let inlineCatPopoverEl = null;
  let colPickerPortaled = false;
  let lastCompactMode = null;
  let lastAppearanceKey = "";
  let lastSidebarCatsKey = "";
  let lastSidebarTagsKey = "";
  let cachedAppIconUri = "";
  let cachedCardsOffsetTop = -1;
  let scrollRafPending = false;
  let scrollRafEl = null;
  let addModalDedicatedMode = false;
  let scheduleActiveBrush = 0;
  let schedulePainting = false;
  let scheduleDraftGrid = null;
  let cachedNetInterfaces = [];
  let lastPortCheckResult = null;
  let lastBlocklistInfo = null;
  let lastTrackerListResult = null;
  let lastBackupResult = null;
  let statsChartBarsMeta = [];
  let statsDailyHoverIdx = -1;

  let appState = null;
  let uiReadySent = false;
  let hasReceivedInitialState = false;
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
  let activeLogFilter = "all";
  let pendingInspectPreview = null;
  let pendingTorrentBase64 = null;
  let addModalSourcePath = "";
  let addFileFilterQuery = "";
  let addFilesState = [];
  let addFilesByIndex = new Map();
  let addFilteredFiles = [];
  let renamedFilesMap = new Map();
  let addVirtualFolders = new Set();
  let addCollapsedFolders = new Set();
  let addSelectedRowIndices = new Set();
  let lastSelectedFileIdx = null;
  let editingFileIndex = null;
  let editingFolderPath = null;
  let rootRenameOriginalVal = "";
  let inlineRenameNeedsFocus = false;
  let addVisibleTreeRows = [];
  let addVisibleFileRowPosByIdx = new Map();
  let addDragPayload = null;
  let vfileScrollRaf = null;
  let magnetInspectTimer = null;
  let lastInspectedMagnet = "";
  let lastRomFilterStats = null;
  let isShiftHeld = false;
  const DEFAULT_1GAR_REGIONS = ["russia", "europe", "usa", "world", "japan"];
  let selected1garRegions = DEFAULT_1GAR_REGIONS.slice();
  const VFILE_ROW_HEIGHT = 36;
  let detailFileFilterQuery = "";
  let pendingDeleteHashes = [];
  let contextTargetHash = null;
  let stormUniversalCtx = null;
  let lastClickedHash = null;
  let lastCompletedSeq = null;
  let lastDiskSpace = { free_bytes: 0, total_bytes: 0 };
  let diskSpaceTimer = null;
  let sidebarDragging = false;
  let clipboardBannerTimer = null;
  let lastPromptedMagnet = "";
  let editTagInitialTags = [];
  let dragEnterDepth = 0;
  let lastMinervaResult = null;
  let lastMinervaToastAt = 0;

  const dropdownRegistry = new Map();
  let addTagPicker = null;
  let editTagPicker = null;
  let setDefaultTagPicker = null;

  // Per-torrent speed ring buffer for the drawer Graph tab
  const torrentSpeedHistory = new Map();
  const chartHoverMeta = new WeakMap();
  let pieceMapState = {
    states: [],
    progress: 0,
    mode: "estimated",
    piecesCount: 0,
    piecesCompleted: 0,
    hoverIdx: -1
  };

  // Render signatures to avoid clobbering DOM on identical updates
  let lastTranslatedLang = "";
  let lastRenderedLang = "";
  let lastRenderedOrderKey = "";
  let lastRenderedViewMode = "";
  let lastDetailInfoHash = "";
  let lastDetailInfoLang = "";
  let lastDetailFilesKey = "";
  let lastDetailFilesStructureKey = "";
  let lastDetailTrackersKey = "";
  let lastDetailPeersKey = "";
  let lastLogsKey = "";
  let lastQrSvg = "";

  // Storm Canvas animation state (runs ONLY when theme === "storm")
  let stormRafId = null;
  let stormParticles = [];
  let stormTime = 0;
  let stormReducedMotionMq = null;
  let stormReducedMotionBound = false;

  // Task Snapshot modal state
  let activeSnapTab = "export";
  let currentSnapPreview = null;
  let snapSelectedHashes = new Set();
  let snapPathRemaps = [];
  let snapTaskFilter = "";

  // Cached DOM refs & Track 1 virtualization / O(1) selection state
  const cardRefsMap = new WeakMap();
  const rowRefsMap = new WeakMap();
  const VIRTUAL_THRESHOLD = 80;
  const VIRTUAL_OVERSCAN = 24;
  let lastFilteredTorrents = [];
  let lastFilteredIndexByHash = new Map();
  let rowDomByHash = new Map();
  let prevSelectedSnapshot = new Set();
  let torrentByHash = new Map();
  let cachedAllForceStart = false;
  let cachedThemeVars = { accent: "#8b5cf6", isLight: false, fontFamily: "Segoe UI, sans-serif" };
  let cachedUiScale = 1;
  let cachedTableSortableThs = [];
  let cachedDetailsTabBtns = null;
  let cachedDetailsPaneEls = null;
  let detailInfoValEls = new Map();
  let cachedDetailFilesUi = null;
  let mainListScrollRaf = null;
  let tableWrapScrollRaf = null;
  let lastVirtualSliceKey = "";
  let measuredCardHeight = 148;
  let measuredTableRowHeight = 0;
  let measuredCardGap = 10;
  const lastScrollPosByEl = new WeakMap();
  let isWindowFullscreen = false;
  let virtualTableTopSpacerEl = null;
  let virtualTableBottomSpacerEl = null;
  let virtualCardTopSpacerEl = null;
  let virtualCardBottomSpacerEl = null;

  function progressRatio(pct) {
    return Math.max(0, Math.min(1, (Number(pct) || 0) / 100)).toFixed(4);
  }

  function pushModalStack(id) {
    if (!id) return;
    const idx = modalOpenStack.indexOf(id);
    if (idx !== -1) modalOpenStack.splice(idx, 1);
    modalOpenStack.push(id);
  }

  function removeModalStack(id) {
    if (!id) return;
    const idx = modalOpenStack.indexOf(id);
    if (idx !== -1) modalOpenStack.splice(idx, 1);
  }

  function getTopmostVisibleModal() {
    for (let i = modalOpenStack.length - 1; i >= 0; i -= 1) {
      const el = document.getElementById(modalOpenStack[i]);
      if (el && !el.classList.contains("hidden") && !el.classList.contains("is-closing")) {
        return el;
      }
    }
    const visible = Array.from(document.querySelectorAll(".modal-backdrop:not(.hidden)"))
      .filter((el) => !el.classList.contains("is-closing"));
    return visible.length > 0 ? visible[visible.length - 1] : null;
  }

  function closeModalAnimated(elOrId) {
    const modal = typeof elOrId === "string" ? document.getElementById(elOrId) : elOrId;
    if (!modal || modal.classList.contains("hidden") || modal.classList.contains("is-closing")) return;
    removeModalStack(modal.id);
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove(modal.id);
    }
    const restoreFocus = () => {
      const prev = modalReturnFocus.get(modal.id);
      modalReturnFocus.delete(modal.id);
      if (prev && typeof prev.focus === "function" && document.contains(prev)) {
        try { prev.focus({ preventScroll: true }); } catch (err) { console.debug("[STORM]", err); }
      }
    };
    const prefersReduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReduced) {
      modal.classList.remove("is-closing");
      modal.classList.add("hidden");
      restoreFocus();
      syncWinMaxSnapRect(true);
      return;
    }
    modal.classList.add("is-closing");
    let finished = false;
    const finish = () => {
      if (finished) return;
      finished = true;
      modal.removeEventListener("transitionend", onEnd);
      modal.removeEventListener("animationend", onEnd);
      modal.classList.remove("is-closing");
      modal.classList.add("hidden");
      restoreFocus();
      syncWinMaxSnapRect(true);
    };
    const onEnd = (ev) => {
      if (
        ev.target === modal ||
        (ev.target && ev.target.classList && (ev.target.classList.contains("modal-card") || ev.target.classList.contains("modal-dialog")))
      ) {
        finish();
      }
    };
    modal.addEventListener("transitionend", onEnd);
    modal.addEventListener("animationend", onEnd);
    setTimeout(finish, 180);
  }

  function normalizeLang(l) {
    if (typeof window.STORM_NORMALIZE_LANG === "function") {
      return window.STORM_NORMALIZE_LANG(l);
    }
    return String(l || "").trim() || "en";
  }

  function detectOsLangFromState() {
    const osRaw = (appState && appState.os_language) || (typeof navigator !== "undefined" ? navigator.language : "en") || "en";
    return normalizeLang(osRaw);
  }

  function detectDefaultLang() {
    if (appState && appState.os_language) {
      return normalizeLang(appState.os_language);
    }
    if (typeof window.STORM_DETECT_OS_LANG === "function") {
      return window.STORM_DETECT_OS_LANG();
    }
    return normalizeLang(navigator.language || "en");
  }

  function effectiveLang() {
    const raw = (appState && appState.settings && appState.settings.language) || "auto";
    if (String(raw).trim().toLowerCase() === "auto") {
      return detectOsLangFromState();
    }
    return normalizeLang(raw);
  }

  function currentLang() {
    if (appState && appState.settings && appState.settings.language) {
      return effectiveLang();
    }
    const raw = window.STORM_CURRENT_LANG || detectDefaultLang();
    return normalizeLang(raw);
  }

  function formatNumber(n) {
    const val = Number(n) || 0;
    try {
      const lang = currentLang();
      return val.toLocaleString(lang === "ru" ? "ru-RU" : lang);
    } catch (_) {
      return String(val);
    }
  }

  function tr(key, fallback) {
    const lang = currentLang();
    if (typeof window.STORM_TR === "function") {
      const val = window.STORM_TR(key, lang);
      if (val && val !== key) return val;
    }
    const dict = (window.STORM_I18N && (window.STORM_I18N[lang] || window.STORM_I18N.en)) || {};
    if (dict[key]) return dict[key];
    if (window.STORM_I18N && window.STORM_I18N.en && window.STORM_I18N.en[key]) {
      return window.STORM_I18N.en[key];
    }
    const fbBucket = lang === "ru" ? FALLBACK_V13.ru : FALLBACK_V13.en;
    if (fbBucket && fbBucket[key]) return fbBucket[key];
    if (FALLBACK_V13.en[key]) return FALLBACK_V13.en[key];
    const fb20 = lang === "ru" ? FALLBACK_V20.ru : FALLBACK_V20.en;
    if (fb20 && fb20[key]) return fb20[key];
    if (FALLBACK_V20.en[key]) return FALLBACK_V20.en[key];
    if (fallback !== undefined && fallback !== null) {
      if (typeof fallback === "object") {
        return fallback[lang] || fallback.en || fallback.ru || key;
      }
      return String(fallback);
    }
    return key;
  }

  function trEx(key, fallback) {
    const lang = currentLang();
    const shared = tr(key, "");
    if (shared && shared !== key) return shared;
    const bucket = lang === "ru" ? EXTRA_TEXT.ru : (lang === "en" ? EXTRA_TEXT.en : null);
    if (bucket && bucket[key]) return bucket[key];
    if (fallback !== undefined && fallback !== null && String(fallback) !== "") {
      return String(fallback);
    }
    return (EXTRA_TEXT.en && EXTRA_TEXT.en[key]) || key;
  }

  function inferMinervaErrorCode(errorCode, rawFallback) {
    const code = String(errorCode || "").trim().toLowerCase();
    if (code) return code;
    const raw = String(rawFallback || "").toLowerCase();
    if (!raw) return "";
    if (raw.includes("connection refused") || raw.includes("10061") || raw.includes("actively refused")) return "connection_refused";
    if (raw.includes("timed out") || raw.includes("timeout")) return "timeout";
    if (raw.includes("dns") || raw.includes("lookup") || raw.includes("no such host") || raw.includes("resolve")) return "dns_error";
    if (raw.includes("csrf")) return "csrf_error";
    if (raw.includes("invalid url") || raw.includes("relative url") || raw.includes("parse")) return "invalid_url";
    if (raw.includes("http ") || raw.includes("status ")) return "http_error";
    if (raw.includes("error sending request") || raw.includes("connect") || raw.includes("unreachable") || raw.includes("network")) return "network_error";
    return "network_error";
  }

  function formatMinervaError(errorCode, url, statusCode, rawFallback) {
    const cleanUrl = String(url || (appState && appState.settings && appState.settings.minerva_url) || "http://127.0.0.1:3800").trim();
    const code = inferMinervaErrorCode(errorCode, rawFallback);
    const keyMap = {
      connection_refused: "minervaErrConnectionRefused",
      timeout: "minervaErrTimeout",
      dns_error: "minervaErrDns",
      http_error: "minervaErrHttp",
      invalid_url: "minervaErrInvalidUrl",
      csrf_error: "minervaErrCsrf",
      network_error: "minervaErrNetwork"
    };
    const i18nKey = keyMap[code] || "minervaErrNetwork";
    const statusStr = statusCode != null && statusCode !== "" ? String(statusCode) : "-";
    let template = tr(i18nKey);
    template = template
      .replace(/\{url\}/g, cleanUrl)
      .replace(/\{status\}/g, statusStr)
      .replace(/\{code\}/g, statusStr);
    return template;
  }

  function isActiveProgressState(t) {
    if (!t) return false;
    const raw = String(t.state || "").toLowerCase();
    return (
      raw === "downloading" ||
      raw === "forceddl" ||
      raw === "metadl" ||
      raw === "checkingdl" ||
      raw === "checkingup" ||
      raw === "checking" ||
      raw === "checkingresumedata" ||
      (t.dl_speed_bps || 0) > 0
    );
  }

  function selectTorrentHash(hash) {
    selectedHash = hash || null;
    const drawer = document.getElementById("detailsDrawer");
    const drawerOpen = !!(drawer && !drawer.classList.contains("collapsed"));
    if (selectedHashes.size > 1) {
      currentDetail = null;
      sendIpc("set_selected_torrent", { hash: null, drawer_open: drawerOpen, include_files: activeDetailTab === "files" });
      return;
    }
    sendIpc("set_selected_torrent", { hash: selectedHash, drawer_open: drawerOpen, include_files: activeDetailTab === "files" });
    if (!selectedHash) {
      currentDetail = null;
    }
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

  function pad2(n) {
    return String(n).padStart(2, "0");
  }

  function formatTime(unixSecs) {
    if (!unixSecs) return "-";
    const d = new Date(unixSecs * 1000);
    if (Number.isNaN(d.getTime())) return "-";
    const lang = currentLang();
    if (lang === "ru" || lang === "be" || lang === "uk" || lang === "de") {
      return `${pad2(d.getHours())}:${pad2(d.getMinutes())}:${pad2(d.getSeconds())}`;
    }
    try {
      return new Intl.DateTimeFormat(lang, { hour: "2-digit", minute: "2-digit", second: "2-digit" }).format(d);
    } catch (_) {
      return d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
    }
  }

  function formatDateTime(unixSecs) {
    if (!unixSecs) return "-";
    const d = new Date(unixSecs * 1000);
    if (Number.isNaN(d.getTime())) return "-";
    const lang = currentLang();
    if (lang === "ru" || lang === "be" || lang === "uk" || lang === "de") {
      return `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)}.${d.getFullYear()} ${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
    }
    try {
      return new Intl.DateTimeFormat(lang, {
        year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit"
      }).format(d);
    } catch (_) {
      return `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)}.${d.getFullYear()} ${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
    }
  }

  function formatDuration(secs) {
    const s = Math.max(0, Math.floor(Number(secs) || 0));
    const lc = currentLang();
    const uD = (lc === "ru" || lc === "be" || lc === "uk") ? "д" : "d";
    const uH = lc === "ru" ? "ч" : (lc === "be" || lc === "uk") ? "г" : "h";
    const uM = (lc === "ru" || lc === "be") ? "м" : lc === "uk" ? "хв" : "m";
    const d = Math.floor(s / 86400);
    const h = Math.floor((s % 86400) / 3600);
    const m = Math.floor((s % 3600) / 60);
    if (d > 0) return `${d}${uD} ${h}${uH} ${m}${uM}`;
    if (h > 0) return `${h}${uH} ${m}${uM}`;
    return `${m}${uM}`;
  }

  function isTorrentChecking(t) {
    if (!t) return false;
    if (t.checking_progress != null && Number.isFinite(Number(t.checking_progress))) return true;
    const raw = String(t.state || "").toLowerCase();
    return raw === "checking" || raw === "checkingdl" || raw === "checkingup" || raw === "checkingresumedata";
  }

  function classifyState(t) {
    const raw = String((t && t.state) || "").toLowerCase();
    if (raw === "error") return "error";
    if (isTorrentChecking(t)) return "checking";
    if (raw === "forceddl") return "forcedDL";
    if (raw === "forcedup") return "forcedUP";
    if (raw === "metadl" || raw === "metadata") return "metadata";
    if (raw === "queueddl" || raw === "queued") return "queued";
    if (raw === "pausedup" && isTorrentTrulyCompleted(t)) return "completed";
    if (raw === "pauseddl" || raw === "pausedup" || raw === "paused") return "paused";
    if (raw === "uploading" || raw === "stalledup" || raw === "seeding") return "seeding";
    if (raw === "downloading" || raw === "stalleddl") return "downloading";
    return isTorrentTrulyCompleted(t) ? "completed" : "downloading";
  }

  function stateLabel(bucket) {
    const map = {
      downloading: tr("state_downloading"),
      forcedDL: tr("stateForcedDl"),
      seeding: tr("state_seeding"),
      forcedUP: tr("stateForcedUp"),
      completed: tr("state_completed"),
      paused: tr("state_paused"),
      checking: tr("state_checking"),
      queued: tr("state_queued"),
      metadata: tr("state_metadata"),
      error: tr("state_error")
    };
    return map[bucket] || bucket;
  }

  function isTorrentTrulyCompleted(t) {
    if (!t) return false;
    const size = Math.max(0, Number(t.size_bytes) || 0);
    const dl = Math.max(0, Number(t.downloaded_bytes) || 0);
    const rem = t.remaining_bytes != null ? Math.max(0, Number(t.remaining_bytes) || 0) : Math.max(0, size - dl);
    if (rem > 0) return false;
    if (t.is_incomplete === true) return false;
    const st = String(t.state || "").toLowerCase();
    return st === "completed" || st === "seeding" || st === "stalledup" || st === "pausedup" || st === "forcedup" || (size > 0 && dl >= size);
  }

  function formatTorrentPctValue(t) {
    const raw = Math.min(100, Math.max(0, (Number(t && t.progress) || 0) * 100));
    if (!isTorrentTrulyCompleted(t) && raw >= 99.95) return 99.9;
    return raw;
  }

  function formatTorrentEtaCell(t) {
    return isTorrentTrulyCompleted(t) ? tr("state_completed") : formatEta(t && t.eta_secs);
  }

  function getTorrentStateBadge(t) {
    const bucket = classifyState(t);
    if (bucket === "checking") {
      const hasPct = t && t.checking_progress != null && Number.isFinite(Number(t.checking_progress));
      const pct = hasPct ? Math.min(100, Math.max(0, Number(t.checking_progress) * 100)).toFixed(1) : null;
      return {
        bucket: "checking",
        cls: "state-badge checking state-checking",
        label: pct !== null ? tr("stateCheckingPct", "Проверка: {pct}%").replace("{pct}", pct) : tr("state_checking")
      };
    }
    if (bucket === "forcedDL") {
      return {
        bucket: "downloading",
        cls: "state-badge downloading state-forced",
        label: tr("stateForcedDl", "Принудительная загрузка")
      };
    }
    if (bucket === "forcedUP") {
      return {
        bucket: "seeding",
        cls: "state-badge seeding state-forced",
        label: tr("stateForcedUp", "Принудительная раздача")
      };
    }
    return {
      bucket,
      cls: `state-badge ${bucket}`,
      label: stateLabel(bucket)
    };
  }

  function isTorrentPaused(t) {
    const raw = String(t.state || "").toLowerCase();
    return raw.startsWith("paused") || raw === "queueddl";
  }

  function matchesFilter(t, filterName) {
    const bucket = classifyState(t);
    if (filterName === "all") return true;
    if (filterName === "downloading") {
      return bucket === "downloading" || bucket === "forcedDL" || bucket === "metadata" || bucket === "checking";
    }
    if (filterName === "seeding") return bucket === "seeding" || bucket === "forcedUP";
    if (filterName === "completed") {
      return isTorrentTrulyCompleted(t) || bucket === "completed" || bucket === "seeding" || bucket === "forcedUP";
    }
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
        case "state":
          cmp = String(a.state || "").localeCompare(String(b.state || ""));
          break;
        case "progress":
          cmp = (a.progress || 0) - (b.progress || 0);
          break;
        case "dl_speed":
          cmp = (a.dl_speed_bps || 0) - (b.dl_speed_bps || 0);
          break;
        case "ul_speed":
        case "up_speed":
          cmp = (a.up_speed_bps || 0) - (b.up_speed_bps || 0);
          break;
        case "avg_speed":
          cmp = (a.avg_dl_speed_bps || 0) - (b.avg_dl_speed_bps || 0);
          break;
        case "size":
          cmp = (a.size_bytes || 0) - (b.size_bytes || 0);
          break;
        case "remaining":
          cmp = (a.remaining_bytes || 0) - (b.remaining_bytes || 0);
          break;
        case "eta":
          cmp = (a.eta_secs ?? 9e12) - (b.eta_secs ?? 9e12);
          break;
        case "peers":
          cmp = ((a.seeds_connected || 0) + (a.peers_connected || 0)) - ((b.seeds_connected || 0) + (b.peers_connected || 0));
          break;
        case "availability":
          cmp = (a.availability || 0) - (b.availability || 0);
          break;
        case "ratio":
          cmp = (a.ratio || 0) - (b.ratio || 0);
          break;
        case "category":
          cmp = String(a.category || "").localeCompare(String(b.category || ""));
          break;
        case "save_path":
          cmp = String(a.save_path || "").localeCompare(String(b.save_path || ""));
          break;
        default:
          cmp = (a.added_on || 0) - (b.added_on || 0);
          break;
      }
      if (cmp !== 0) return cmp * dir;
      return String(a.hash || "").localeCompare(String(b.hash || ""));
    });
  }

  function copyToClipboard(text, isSecret) {
    const val = String(text || "");
    if (!val) return;
    const looksSecret = Boolean(isSecret) || (/^[0-9]{4,8}$/.test(val.trim()));
    if (looksSecret && window.STORM_PRISM && window.STORM_PRISM.ClipboardGuard && typeof window.STORM_PRISM.ClipboardGuard.copySecret === "function") {
      window.STORM_PRISM.ClipboardGuard.copySecret(val, 30000).catch((err) => {
        console.debug("[PRISM:clipGuard]", err);
      });
    } else if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(val).catch((err) => {
        console.debug("clipboard write fallback to native IPC:", err);
      });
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
    } catch (err) { console.debug("[STORM]", err); }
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

  const popupHomeMap = new WeakMap();
  let activeCenteredPopup = null;

  function ensurePopupHead(el, titleText, onClose, iconHtml) {
    let head = el.querySelector(":scope > .storm-popup-head");
    if (!head) {
      head = document.createElement("div");
      head.className = "storm-popup-head";
      setSafeHtml(head, `<span class="storm-popup-title"></span>`);
      el.insertBefore(head, el.firstChild);
    }
    const tEl = head.querySelector(".storm-popup-title");
    if (tEl) {
      setSafeHtml(tEl, `${iconHtml || ""}<span>${escapeHtml(titleText || trEx("select_option_title", "Select Option"))}</span>`);
    }
  }

  function closeCenteredPopupElement(targetEl) {
    if (!activeCenteredPopup) return;
    if (targetEl && activeCenteredPopup.el !== targetEl) return;
    const { el, backdrop, onClose } = activeCenteredPopup;
    activeCenteredPopup = null;
    if (backdrop && backdrop.parentNode) backdrop.remove();
    el.classList.remove("is-centered-popup");
    el.classList.add("hidden");
    const home = popupHomeMap.get(el);
    if (home && home.parent && document.body.contains(home.parent)) {
      if (home.nextSibling && home.nextSibling.parentNode === home.parent) {
        home.parent.insertBefore(el, home.nextSibling);
      } else {
        home.parent.appendChild(el);
      }
    }
    if (typeof onClose === "function") onClose();
  }

  function openCenteredPopupElement(el, titleText, onClose, skipHeader) {
    if (!el) return;
    if (activeCenteredPopup && activeCenteredPopup.el !== el) {
      closeCenteredPopupElement();
    }
    if (!popupHomeMap.has(el) && el.parentNode) {
      popupHomeMap.set(el, { parent: el.parentNode, nextSibling: el.nextSibling });
    }
    let backdrop = document.getElementById("stormPopupBackdrop");
    if (!backdrop) {
      backdrop = document.createElement("div");
      backdrop.id = "stormPopupBackdrop";
      backdrop.className = "storm-popup-backdrop";
      let downOnBd = false;
      backdrop.addEventListener("pointerdown", (ev) => {
        downOnBd = (ev.target === backdrop);
      });
      backdrop.addEventListener("click", (ev) => {
        if (downOnBd && ev.target === backdrop) {
          closeCenteredPopupElement();
        }
        downOnBd = false;
      });
      document.body.appendChild(backdrop);
    }
    if (!skipHeader) {
      const icoHtml = (typeof titleText === "object" && titleText) ? titleText.iconHtml : "";
      const txtVal = (typeof titleText === "object" && titleText) ? titleText.text : titleText;
      ensurePopupHead(el, txtVal, () => closeCenteredPopupElement(el), icoHtml);
    }
    document.body.appendChild(el);
    el.classList.remove("is-custom-sized");
    el.classList.remove("is-custom-positioned");
    el.style.left = "";
    el.style.top = "";
    el.style.width = "";
    el.style.height = "";
    el.style.maxHeight = "";
    el.style.margin = "";
    el.style.transform = "";
    el.classList.remove("hidden");
    el.classList.add("is-centered-popup");
    activeCenteredPopup = { el, backdrop, onClose };
  }

  function closeAllCustomPopups(exceptRoot) {
    dropdownRegistry.forEach((ctrl) => {
      if (ctrl.root !== exceptRoot) ctrl.close();
    });
    [addTagPicker, editTagPicker, setDefaultTagPicker].forEach((picker) => {
      if (picker && picker.root !== exceptRoot) picker.close();
    });
    const datMenu = document.getElementById("addDatMenu");
    if (datMenu && (!exceptRoot || !datMenu.closest(".storm-dd") || datMenu.closest(".storm-dd") !== exceptRoot)) {
      closeCenteredPopupElement(datMenu);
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
    setSafeHtml(chevron, '<path d="M4 6l4 4 4-4"/>');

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

    function getLabelIconHtml() {
      const row = selectEl.closest(".form-row, .add-v2-field, .detail-cat-inline, .add-rom-controls, .toolbar-group");
      const lbl = row ? row.querySelector("label, .form-label, .add-v2-label") : null;
      const svg = lbl ? lbl.querySelector("svg.storm-ico") : null;
      return svg ? svg.outerHTML : "";
    }

    function getPopupTitle() {
      const row = selectEl.closest(".form-row, .add-v2-field, .detail-cat-inline, .add-rom-controls, .toolbar-group");
      const lbl = row ? row.querySelector("label, .form-label, .add-v2-label") : null;
      const text = (lbl && lbl.textContent.trim()) || selectEl.getAttribute("aria-label") || selectEl.title || trEx("select_option_title", "Select Option");
      return { text, iconHtml: getLabelIconHtml() };
    }

    function open() {
      if (selectEl.disabled) return;
      closeAllCustomPopups(root);
      closeColumnPickerPopover();
      closeContextMenu();
      sync();
      root.classList.add("open");
      trigger.setAttribute("aria-expanded", "true");
      isOpen = true;
      openCenteredPopupElement(menu, getPopupTitle(), () => {
        root.classList.remove("open", "drop-up");
        trigger.setAttribute("aria-expanded", "false");
        isOpen = false;
      });
      const activeItem = menu.querySelector(".storm-dd-item.active") || menu.querySelector(".storm-dd-item");
      if (activeItem) {
        requestAnimationFrame(() => activeItem.scrollIntoView({ block: "nearest" }));
      }
    }

    function close() {
      if (!isOpen) return;
      isOpen = false;
      root.classList.remove("open", "drop-up");
      trigger.setAttribute("aria-expanded", "false");
      closeCenteredPopupElement(menu);
      menu.classList.add("hidden");
    }

    function sync() {
      const options = Array.from(selectEl.options || []);
      const curVal = selectEl.value;
      const activeOpt = options.find((o) => o.value === curVal) || options[0];
      const leadIco = getLabelIconHtml();
      const activeText = activeOpt ? activeOpt.textContent : "";
      if (leadIco) {
        setSafeHtml(valSpan, `<span class="storm-dd-value-wrap">${leadIco}<span>${escapeHtml(activeText)}</span></span>`);
      } else {
        valSpan.textContent = activeText;
      }

      setSafeHtml(menu, "");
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

        const chk = document.createElement("span");
        chk.className = "ss-mark";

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

    setSafeHtml(root, `
      <div class="tag-picker-trigger" tabindex="0" role="button" aria-expanded="false">
        <div class="tag-chips-wrap"></div>
        <svg class="storm-dd-chevron" viewBox="0 0 24 24" fill="none" stroke="var(--ico-indigo)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round">
          <path d="M6 9l6 6 6-6"/>
        </svg>
      </div>
      <div class="tag-picker-menu hidden">
        <div class="tag-options-list"></div>
        <div class="tag-picker-create">
          <input class="storm-input" type="text"/>
          <button class="btn-3d btn-primary" type="button"></button>
        </div>
      </div>`);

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
        setSafeHtml(chipsWrap, `<span class="tag-picker-placeholder">${escapeHtml(tr("tags_placeholder_picker"))}</span>`);
      } else {
        setSafeHtml(chipsWrap, selectedTags
          .map((t) => `
            <span class="tag-chip">
              <span class="tag-chip-label">${escapeHtml(t)}</span>
              <button class="tag-chip-remove" data-remove-tag="${escapeHtml(t)}" type="button" aria-label="${escapeHtml(trEx("close_btn", "Close"))}"><svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 6l12 12M18 6L6 18" stroke="var(--ico-rose)"/></svg></button>
            </span>`)
          .join(""));
      }
    }

    function renderMenu() {
      newInput.placeholder = tr("new_tag_placeholder");
      addBtn.textContent = tr("add_tag_btn");
      const all = getAllKnownTags();
      if (all.length === 0) {
        setSafeHtml(optionsList, `<div class="tag-picker-empty">${escapeHtml(tr("no_tags_yet"))}</div>`);
      } else {
        setSafeHtml(optionsList, all
          .map((tag) => {
            const sel = selectedTags.includes(tag);
            return `
              <button class="tag-option ${sel ? "selected" : ""}" data-opt-tag="${escapeHtml(tag)}" type="button">
                <span class="tag-option-check">${sel ? "✓" : ""}</span>
                <span>${escapeHtml(tag)}</span>
              </button>`;
          })
          .join(""));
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

  const STORM_LAYOUT_KEY = "storm_layout_sizes_v1";
  const STORM_TABLE_COLS_KEY = "storm_table_col_widths_v1";
  const STORM_DETAIL_TRACKERS_KEY = "storm_subtable_trackers_w_v1";
  const STORM_DETAIL_PEERS_KEY = "storm_subtable_peers_w_v1";

  function loadLayoutSizes() {
    try {
      const raw = localStorage.getItem(STORM_LAYOUT_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (parsed && typeof parsed === "object") return parsed;
      }
    } catch (err) { console.debug("[STORM layout]", err); }
    return {};
  }

  function saveLayoutPatch(patch) {
    const cur = loadLayoutSizes();
    Object.assign(cur, patch);
    try {
      localStorage.setItem(STORM_LAYOUT_KEY, JSON.stringify(cur));
    } catch (err) { console.debug("[STORM layout]", err); }
  }

  function applySavedLayoutSizes() {
    const saved = loadLayoutSizes();
    const drawer = document.getElementById("detailsDrawer");
    const sc = cachedUiScale || 1;
    const maxDrawerH = Math.max(180, Math.round((window.innerHeight || 800) / sc - 130));
    if (drawer && saved.detailsHeight > 0) {
      drawer.style.height = `${Math.max(110, Math.min(maxDrawerH, Math.round(saved.detailsHeight)))}px`;
    }
    const chartBody = document.getElementById("speedChartBody");
    if (chartBody && saved.speedChartHeight > 0) {
      chartBody.style.height = `${Math.max(72, Math.min(460, Math.round(saved.speedChartHeight)))}px`;
    }
    const statsGrid = document.getElementById("statsGrid");
    if (statsGrid) {
      if (saved.statsHeight > 0) {
        const h = Math.max(64, Math.min(220, Math.round(saved.statsHeight)));
        statsGrid.querySelectorAll(".stat-card").forEach((c) => { c.style.minHeight = `${h}px`; });
      }
      if (Array.isArray(saved.statsCols) && saved.statsCols.length === 4) {
        const colsCss = saved.statsCols.map((w) => `minmax(120px, ${Math.max(0.4, Math.min(3, Number(w) || 1)).toFixed(3)}fr)`).join(" ");
        statsGrid.style.setProperty("--kpi-grid-cols", colsCss);
      }
    }
    const sbFooter = document.getElementById("sidebarFooter");
    if (sbFooter && saved.sidebarFooterHeight > 0) {
      sbFooter.style.height = `${Math.max(72, Math.min(360, Math.round(saved.sidebarFooterHeight)))}px`;
    }
    const root = document.documentElement;
    if (saved.detailFileSizeW > 0) root.style.setProperty("--detail-file-size-w", `${Math.max(60, Math.min(260, Math.round(saved.detailFileSizeW)))}px`);
    if (saved.detailFileProgW > 0) root.style.setProperty("--detail-file-prog-w", `${Math.max(70, Math.min(300, Math.round(saved.detailFileProgW)))}px`);
    if (saved.detailFilePrioW > 0) root.style.setProperty("--detail-file-prio-w", `${Math.max(76, Math.min(260, Math.round(saved.detailFilePrioW)))}px`);
    if (saved.addVfileSizeW > 0) root.style.setProperty("--add-vfile-size-w", `${Math.max(60, Math.min(260, Math.round(saved.addVfileSizeW)))}px`);
    if (saved.addVfilePrioW > 0) root.style.setProperty("--add-vfile-prio-w", `${Math.max(84, Math.min(280, Math.round(saved.addVfilePrioW)))}px`);
  }

  function resetAllLayoutSizes() {
    try {
      localStorage.removeItem(STORM_LAYOUT_KEY);
      localStorage.removeItem(STORM_TABLE_COLS_KEY);
      localStorage.removeItem(STORM_DETAIL_TRACKERS_KEY);
      localStorage.removeItem(STORM_DETAIL_PEERS_KEY);
      localStorage.removeItem("storm_add_modal_sidebar_w");
      const keysToDrop = [];
      for (let i = 0; i < localStorage.length; i += 1) {
        const k = localStorage.key(i);
        if (k && k.startsWith("storm_modal_size_")) keysToDrop.push(k);
      }
      keysToDrop.forEach((k) => localStorage.removeItem(k));
    } catch (err) { console.debug("[STORM layout]", err); }

    const drawer = document.getElementById("detailsDrawer");
    if (drawer) drawer.style.height = "";
    const chartBody = document.getElementById("speedChartBody");
    if (chartBody) chartBody.style.height = "";
    const statsGrid = document.getElementById("statsGrid");
    if (statsGrid) {
      statsGrid.style.removeProperty("--kpi-grid-cols");
      statsGrid.querySelectorAll(".stat-card").forEach((c) => { c.style.minHeight = ""; });
    }
    const sbFooter = document.getElementById("sidebarFooter");
    if (sbFooter) sbFooter.style.height = "";
    const root = document.documentElement;
    ["--detail-file-size-w", "--detail-file-prog-w", "--detail-file-prio-w", "--add-vfile-size-w", "--add-vfile-prio-w"].forEach((v) => root.style.removeProperty(v));
    root.style.setProperty("--sidebar-width", "268px");
    if (appState && appState.settings) {
      appState.settings.sidebar_width = 268;
      appState.settings.table_columns = DEFAULT_TABLE_COLUMNS.map((c) => Object.assign({}, c));
      updateSettingsPatch({ sidebar_width: 268, settings_modal_w: 0, settings_modal_h: 0 });
      sendIpc("save_table_columns", { columns: appState.settings.table_columns });
    }
    document.querySelectorAll(".modal-card, #colPickerPopover").forEach((card) => {
      card.style.position = "";
      card.style.left = "";
      card.style.top = "";
      card.style.width = "";
      card.style.height = "";
      card.style.margin = "";
      card.style.transform = "";
      card.classList.remove("is-custom-positioned");
    });
    const addBody = document.querySelector("#addModal .add-v2-body");
    if (addBody) addBody.style.removeProperty("--add-modal-sidebar-w");
    lastAppearanceKey = "";
    lastTableColsKey = "";
    lastTableVisibleColsKey = "";
    cachedCardsOffsetTop = -1;
    initSubTableResizers();
    renderTorrentsList();
    requestAnimationFrame(() => {
      redrawVisibleCanvases();
      syncWinMaxSnapRect(true);
    });
    if (typeof showToast === "function") {
      showToast("success", trEx("layout_sizes_reset_done", "Размеры панелей, окон и столбцов сброшены"));
    }
  }

  function getSavedActionsColWidth() {
    try {
      const raw = localStorage.getItem(STORM_TABLE_COLS_KEY);
      if (raw) {
        const obj = JSON.parse(raw);
        if (obj && typeof obj.actions === "number" && obj.actions >= 64) {
          return Math.min(260, Math.round(obj.actions));
        }
      }
    } catch (err) { console.debug("[STORM cols]", err); }
    return 92;
  }

  function saveTableColWidthLocal(colId, widthPx) {
    try {
      const raw = localStorage.getItem(STORM_TABLE_COLS_KEY);
      const obj = raw ? JSON.parse(raw) : {};
      obj[colId] = Math.round(widthPx);
      localStorage.setItem(STORM_TABLE_COLS_KEY, JSON.stringify(obj));
    } catch (err) { console.debug("[STORM cols]", err); }
  }

  function initResizableTableColumns(tableEl, storageKey, defaultWidths) {
    if (!tableEl) return;
    const ths = Array.from(tableEl.querySelectorAll("thead th"));
    if (ths.length === 0) return;
    let colgroup = tableEl.querySelector("colgroup");
    if (!colgroup) {
      colgroup = document.createElement("colgroup");
      tableEl.insertBefore(colgroup, tableEl.firstChild);
    }
    let saved = null;
    try {
      const raw = localStorage.getItem(storageKey);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length === ths.length) saved = parsed;
      }
    } catch (err) { console.debug("[STORM subtable]", err); }
    const widths = ths.map((_, i) => {
      const v = saved ? Number(saved[i]) : Number(defaultWidths[i]);
      return Math.max(48, Math.min(900, Math.round(v || 120)));
    });
    const applyWidths = () => {
      setSafeHtml(colgroup, widths.map((w) => `<col style="width:${w}px;"/>`).join(""));
      let total = 0;
      ths.forEach((th, i) => {
        th.style.width = `${widths[i]}px`;
        total += widths[i];
      });
      tableEl.style.width = `${total}px`;
    };
    applyWidths();

    ths.forEach((th, idx) => {
      if (th.querySelector(".col-resizer")) return;
      const handle = document.createElement("span");
      handle.className = "col-resizer";
      handle.setAttribute("data-storm-tip", trEx("tip_resize_col", "Перетащите для изменения ширины (двойной клик - сброс)"));
      th.appendChild(handle);
      handle.addEventListener("pointerdown", (e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        e.stopPropagation();
        const sc = cachedUiScale || 1;
        const startX = e.clientX;
        const startW = widths[idx];
        handle.classList.add("is-resizing", "resizing");
        if (typeof handle.setPointerCapture === "function") {
          try { handle.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
        }
        const onMove = (mv) => {
          widths[idx] = Math.max(48, Math.min(900, Math.round(startW + (mv.clientX - startX) / sc)));
          applyWidths();
        };
        const onUp = () => {
          handle.classList.remove("is-resizing", "resizing");
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          try { localStorage.setItem(storageKey, JSON.stringify(widths)); } catch (err) { console.debug("[STORM]", err); }
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });
      handle.addEventListener("dblclick", (e) => {
        e.preventDefault();
        e.stopPropagation();
        widths[idx] = Math.max(48, Math.min(900, Math.round(defaultWidths[idx] || 120)));
        applyWidths();
        try { localStorage.setItem(storageKey, JSON.stringify(widths)); } catch (err) { console.debug("[STORM]", err); }
      });
    });
  }

  function initSubTableResizers() {
    initResizableTableColumns(
      document.getElementById("detailTrackersTable"),
      STORM_DETAIL_TRACKERS_KEY,
      [260, 120, 74, 74, 130, 220, 108]
    );
    initResizableTableColumns(
      document.getElementById("detailPeersTable"),
      STORM_DETAIL_PEERS_KEY,
      [175, 175, 100, 96, 104, 104, 108, 108]
    );
  }

  function clampModalCardToViewport(card) {
    if (!card) return;
    if (!card.classList.contains("is-custom-sized") && !card.classList.contains("is-custom-positioned")) {
      return;
    }
    const sc = cachedUiScale || 1;
    const vw = (window.innerWidth || 1280) / sc;
    const vh = (window.innerHeight || 800) / sc;
    const isSettings = !!card.closest("#settingsModal");
    const isColPicker = card.id === "colPickerPopover";
    const pad = isSettings ? 24 : 32;
    const minW = isSettings
      ? Math.min(320, Math.max(240, vw - pad))
      : isColPicker
        ? Math.min(460, Math.max(280, vw - pad))
        : Math.min(card.classList.contains("modal-sm") ? 340 : 420, Math.max(240, vw - pad));
    const minH = isSettings
      ? Math.min(360, Math.max(200, vh - pad))
      : isColPicker
        ? Math.min(360, Math.max(240, vh - pad))
        : Math.min(220, Math.max(180, vh - pad));
    const maxW = Math.max(minW, vw - pad);
    const maxH = Math.max(minH, vh - pad);

    const rect = card.getBoundingClientRect();
    let curW = rect.width / sc;
    let curH = rect.height / sc;
    if (curW > maxW) {
      curW = maxW;
      card.style.width = `${Math.round(curW)}px`;
    } else if ((isSettings || isColPicker) && card.style.width && curW < minW) {
      curW = minW;
      card.style.width = `${Math.round(curW)}px`;
    }
    if (curH > maxH) {
      curH = maxH;
      card.style.height = `${Math.round(curH)}px`;
    } else if ((isSettings || isColPicker) && card.style.height && curH < minH) {
      curH = minH;
      card.style.height = `${Math.round(curH)}px`;
    }

    if (card.style.position === "fixed" || card.classList.contains("is-custom-positioned")) {
      const rLeft = rect.left / sc;
      const rTop = rect.top / sc;
      const clampedLeft = Math.max(8, Math.min(Math.max(8, vw - curW - 8), rLeft));
      const clampedTop = Math.max(8, Math.min(Math.max(8, vh - curH - 8), rTop));
      card.style.left = `${Math.round(clampedLeft)}px`;
      card.style.top = `${Math.round(clampedTop)}px`;
      card.style.transform = "none";
      card.classList.add("is-custom-positioned");
    } else if (rect.left / sc < 4 || rect.top / sc < 4) {
      card.style.position = "";
      card.style.left = "";
      card.style.top = "";
      card.style.margin = "";
      card.style.transform = "";
    }
  }

  function clampVisibleModals() {
    document.querySelectorAll(".modal-backdrop:not(.hidden) .modal-card").forEach((card) => {
      clampModalCardToViewport(card);
    });
    const colPop = document.getElementById("colPickerPopover");
    if (colPop && !colPop.classList.contains("hidden")) {
      clampModalCardToViewport(colPop);
    }
  }

  function restoreModalSize(modalId, cardOverride) {
    const backdrop = document.getElementById(modalId);
    const card = cardOverride || (backdrop ? backdrop.querySelector(".modal-card") : null);
    if (!card) return;

    // Always open centered at proportional 90% width x 90% height of the main window
    card.classList.remove("is-custom-positioned");
    card.classList.remove("is-custom-sized");
    if (card.id !== "colPickerPopover") {
      card.style.position = "";
    }
    card.style.left = "";
    card.style.top = "";
    card.style.width = "";
    card.style.height = "";
    card.style.margin = "";
    card.style.transform = "";
  }

  const modalReturnFocus = new Map();
  function focusableInModal(el) {
    if (!el) return [];
    return Array.from(el.querySelectorAll('button:not([disabled]), [href], input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'))
      .filter((n) => n.offsetParent !== null);
  }
  function openModal(backdropId) {
    const backdrop = document.getElementById(backdropId);
    if (!backdrop) return;
    if (document.activeElement && document.activeElement !== document.body && !backdrop.contains(document.activeElement)) {
      modalReturnFocus.set(backdropId, document.activeElement);
    }
    restoreModalSize(backdropId);
    backdrop.classList.remove("is-closing");
    backdrop.classList.remove("hidden");
    pushModalStack(backdropId);
    if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
      window.StormModalStack.push(backdropId, () => {
        if (backdropId === "addModal") closeAddModal(false);
        else closeModalAnimated(backdropId);
      });
    }
    syncWinMaxSnapRect(true);
    const card = backdrop.querySelector(".modal-card");
    requestAnimationFrame(() => {
      clampModalCardToViewport(card);
      const focusables = focusableInModal(card || backdrop);
      if (focusables.length > 0 && !backdrop.contains(document.activeElement)) {
        focusables[0].focus({ preventScroll: true });
      }
    });
  }

  function ensureModalResizeHandles(card, modalId) {
    if (!card) return;
    ["n", "s", "e", "w", "nw", "ne", "sw", "se"].forEach((dir) => {
      let handle = card.querySelector(`.modal-resize-${dir}`);
      if (!handle) {
        handle = document.createElement("div");
        handle.className = `modal-resize-${dir}`;
        handle.setAttribute("data-modal-resize", dir);
        if (dir === "se") {
          handle.setAttribute("data-storm-tip", trEx("tip_resize_window_dblclick", "Потяните для изменения размера (двойной клик - сброс)"));
        }
        card.appendChild(handle);
      }
    });
    const header = card.querySelector(".modal-head, .modal-header, .storm-upd-head, .hyp-cmd-head, .col-picker-head");
    if (header && !header.dataset.dragBound) {
      header.dataset.dragBound = "1";
      header.addEventListener("mousedown", (e) => {
        if (e.button !== 0) return;
        if (e.target.closest("button, input, select, a, [data-modal-resize]")) return;
        e.preventDefault();
        const sc = cachedUiScale || 1;
        const rect = card.getBoundingClientRect();
        const origLeft = rect.left / sc;
        const origTop = rect.top / sc;
        const origW = rect.width / sc;
        const origH = rect.height / sc;
        card.classList.add("is-custom-positioned");
        card.style.position = "fixed";
        card.style.margin = "0";
        card.style.setProperty("transform", "none", "important");
        card.style.setProperty("left", `${Math.round(origLeft)}px`, "important");
        card.style.setProperty("top", `${Math.round(origTop)}px`, "important");
        card.style.width = `${Math.round(origW)}px`;
        card.style.height = `${Math.round(origH)}px`;

        const startX = e.clientX;
        const startY = e.clientY;
        function onMove(ev) {
          const curSc = cachedUiScale || 1;
          const dx = (ev.clientX - startX) / curSc;
          const dy = (ev.clientY - startY) / curSc;
          const minLeft = 120 - origW;
          const maxLeft = window.innerWidth / curSc - 120;
          const maxTop = window.innerHeight / curSc - 56;
          card.style.left = `${Math.round(Math.max(minLeft, Math.min(maxLeft, origLeft + dx)))}px`;
          card.style.top = `${Math.round(Math.max(8, Math.min(maxTop, origTop + dy)))}px`;
        }
        function onUp() {
          window.removeEventListener("mousemove", onMove);
          window.removeEventListener("mouseup", onUp);
        }
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      });
    }
    if (card && !card.dataset.resizeResetBound) {
      card.dataset.resizeResetBound = "1";
      card.addEventListener("dblclick", (e) => {
        const handle = e.target.closest(".modal-resize-se");
        if (!handle) return;
        e.preventDefault();
        e.stopPropagation();
        try { localStorage.removeItem(`storm_modal_size_${modalId}`); } catch (err) { console.debug("[STORM]", err); }
        card.classList.remove("is-custom-positioned");
        card.classList.remove("is-custom-sized");
        if (card.id !== "colPickerPopover") card.style.position = "";
        card.style.left = "";
        card.style.top = "";
        card.style.width = "";
        card.style.height = "";
        card.style.margin = "";
        card.style.transform = "";
        if (modalId === "settingsModal" && appState && appState.settings) {
          updateSettingsPatch({ settings_modal_w: 0, settings_modal_h: 0 });
        }
      });
    }
  }

  function attachResizableDraggableWindow(card, modalId, opts = {}) {
    if (!card) return;
    ensureModalResizeHandles(card, modalId);
    if (card.dataset.resizeBound) return;
    card.dataset.resizeBound = "1";
    card.addEventListener("mousedown", (e) => {
      const handle = e.target.closest("[data-modal-resize]");
      if (!handle || e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();

      const sc = cachedUiScale || 1;
      const dir = handle.getAttribute("data-modal-resize");
      const rect = card.getBoundingClientRect();
      const rLeft = rect.left / sc;
      const rTop = rect.top / sc;
      const rRight = rect.right / sc;
      const rBottom = rect.bottom / sc;
      const rW = rect.width / sc;
      const rH = rect.height / sc;

      card.classList.add("is-resizing", "is-custom-positioned", "is-custom-sized");
      card.style.position = "fixed";
      card.style.margin = "0";
      card.style.setProperty("transform", "none", "important");
      card.style.setProperty("left", `${Math.round(rLeft)}px`, "important");
      card.style.setProperty("top", `${Math.round(rTop)}px`, "important");
      card.style.setProperty("width", `${Math.round(rW)}px`, "important");
      card.style.setProperty("height", `${Math.round(rH)}px`, "important");

      const startX = e.clientX;
      const startY = e.clientY;
      const isSettings = modalId === "settingsModal";
      const minW = opts.minW || (isSettings ? 320 : (card.classList.contains("modal-sm") ? 340 : 420));
      const minH = opts.minH || (isSettings ? 360 : 220);
      let didResize = false;

      function onMove(ev) {
        const curSc = cachedUiScale || 1;
        const dx = (ev.clientX - startX) / curSc;
        const dy = (ev.clientY - startY) / curSc;
        if (Math.abs(dx) > 2 || Math.abs(dy) > 2) didResize = true;
        let newW = rW;
        let newH = rH;
        let newLeft = rLeft;
        let newTop = rTop;

        if (dir.includes("e")) {
          const maxW = window.innerWidth / curSc - rLeft - 8;
          newW = Math.max(minW, Math.min(maxW, rW + dx));
        }
        if (dir.includes("w")) {
          const maxLeft = rRight - minW;
          newLeft = Math.max(8, Math.min(maxLeft, rLeft + dx));
          newW = rRight - newLeft;
        }
        if (dir.includes("s")) {
          const maxH = window.innerHeight / curSc - rTop - 8;
          newH = Math.max(minH, Math.min(maxH, rH + dy));
        }
        if (dir.includes("n")) {
          const maxTop = rBottom - minH;
          newTop = Math.max(8, Math.min(maxTop, rTop + dy));
          newH = rBottom - newTop;
        }

        card.style.setProperty("left", `${Math.round(newLeft)}px`, "important");
        card.style.setProperty("top", `${Math.round(newTop)}px`, "important");
        card.style.setProperty("width", `${Math.round(newW)}px`, "important");
        card.style.setProperty("height", `${Math.round(newH)}px`, "important");
        if (modalId === "addModal" && typeof renderVirtualFiles === "function") {
          renderVirtualFiles();
        }
      }

      function onUp() {
        window.removeEventListener("mousemove", onMove);
        window.removeEventListener("mouseup", onUp);
        card.classList.remove("is-resizing");
        if (didResize) {
          const curSc = cachedUiScale || 1;
          const finalRect = card.getBoundingClientRect();
          const rw = Math.round(finalRect.width / curSc);
          const rh = Math.round(finalRect.height / curSc);
          try {
            localStorage.setItem(
              `storm_modal_size_${modalId}`,
              JSON.stringify({ width: rw, height: rh })
            );
          } catch (err) { console.debug("[STORM]", err); }
          if (modalId === "settingsModal" && appState && appState.settings) {
            clearTimeout(settingsResizeTimer);
            settingsResizeTimer = setTimeout(() => {
              updateSettingsPatch({ settings_modal_w: rw, settings_modal_h: rh });
            }, 250);
          }
        }
        if (modalId === "addModal" && typeof renderVirtualFiles === "function") {
          renderVirtualFiles();
        }
      }

      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
    });
  }

  function initResizableDraggableModals() {
    document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
      const card = backdrop.querySelector(".modal-card");
      if (!card) return;
      attachResizableDraggableWindow(card, backdrop.id || "modal");
    });
    const colPop = document.getElementById("colPickerPopover");
    if (colPop) {
      attachResizableDraggableWindow(colPop, "colPickerPopover", { minW: 460, minH: 320 });
    }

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
    } catch (err) { console.debug("[STORM]", err); }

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
          } catch (err) { console.debug("[STORM]", err); }
        };
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      });
      splitter.addEventListener("dblclick", () => {
        applyAddSidebarWidth(296);
        try { localStorage.removeItem("storm_add_modal_sidebar_w"); } catch (err) { console.debug("[STORM]", err); }
      });
    }

    const resetBtn = document.getElementById("btnResetAddModalSize");
    if (resetBtn && !resetBtn.dataset.bound) {
      resetBtn.dataset.bound = "1";
      resetBtn.addEventListener("click", () => {
        const card = document.querySelector("#addModal .modal-card");
        if (card) {
          restoreModalSize("addModal", card);
        }
        applyAddSidebarWidth(296);
        try {
          localStorage.removeItem("storm_modal_size_addModal");
          localStorage.removeItem("storm_add_modal_sidebar_w");
        } catch (err) { console.debug("[STORM]", err); }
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

  function drawStormFrame(canvas, ctx, animate, dtScale) {
    const w = window.innerWidth || 1280;
    const h = window.innerHeight || 720;
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    ensureStormParticles(w, h);
    const step = typeof dtScale === "number" && Number.isFinite(dtScale) ? Math.min(2.5, Math.max(0.2, dtScale)) : 1;
    if (animate) stormTime += 0.012 * step;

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
      if (animate) {
        p.x += p.vx * step;
        p.y += p.vy * step;
        if (p.x > w + 10) p.x = -10;
        if (p.y > h + 10) {
          p.y = -10;
          p.x = Math.random() * w;
        }
      }
      ctx.fillStyle = `rgba(147, 197, 253, ${p.alpha.toFixed(3)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  function startStormCanvas() {
    const canvas = document.getElementById("storm-canvas");
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    if (!stormReducedMotionMq && window.matchMedia) {
      stormReducedMotionMq = window.matchMedia("(prefers-reduced-motion: reduce)");
    }
    if (stormReducedMotionMq && !stormReducedMotionBound) {
      stormReducedMotionBound = true;
      const onMotionChange = () => {
        if (!document.body.classList.contains("theme-storm")) return;
        if (stormReducedMotionMq.matches) {
          if (stormRafId !== null) {
            cancelAnimationFrame(stormRafId);
            stormRafId = null;
          }
          drawStormFrame(canvas, ctx, false);
        } else {
          startStormCanvas();
        }
      };
      if (typeof stormReducedMotionMq.addEventListener === "function") {
        stormReducedMotionMq.addEventListener("change", onMotionChange);
      } else if (typeof stormReducedMotionMq.addListener === "function") {
        stormReducedMotionMq.addListener(onMotionChange);
      }
    }

    if (stormReducedMotionMq && stormReducedMotionMq.matches) {
      if (stormRafId !== null) {
        cancelAnimationFrame(stormRafId);
        stormRafId = null;
      }
      drawStormFrame(canvas, ctx, false);
      return;
    }

    if (stormRafId !== null) return;

    let lastTs = 0;
    const tick = (ts) => {
      if (!document.body.classList.contains("theme-storm")) {
        stopStormCanvas();
        return;
      }
      if (stormReducedMotionMq && stormReducedMotionMq.matches) {
        stormRafId = null;
        drawStormFrame(canvas, ctx, false, 1);
        return;
      }
      if (document.hidden) {
        lastTs = 0;
        stormRafId = requestAnimationFrame(tick);
        return;
      }
      const dtMs = lastTs > 0 ? Math.min(64, Math.max(4, ts - lastTs)) : 16.667;
      lastTs = ts;
      drawStormFrame(canvas, ctx, true, dtMs / 16.667);
      stormRafId = requestAnimationFrame(tick);
    };

    stormRafId = requestAnimationFrame(tick);
  }

  // =========================================================================
  // Smooth 60fps Canvas Spline Charts, Piece Map, Hover Tooltips & Observers
  // =========================================================================

  function showCanvasTooltip(clientX, clientY, html) {
    const tip = document.getElementById("canvasTooltip");
    if (!tip) return;
    setSafeHtml(tip, html);
    tip.classList.remove("hidden");
    const tw = tip.offsetWidth || 160;
    const th = tip.offsetHeight || 40;
    const x = Math.max(10, Math.min((window.innerWidth || 1280) - tw - 10, clientX - tw / 2));
    let y = clientY - th - 14;
    if (y < 10) y = clientY + 16;
    tip.style.left = `${Math.round(x)}px`;
    tip.style.top = `${Math.round(y)}px`;
  }

  function hideCanvasTooltip() {
    const tip = document.getElementById("canvasTooltip");
    if (tip) tip.classList.add("hidden");
  }

  function sampleTimestampSecs(s) {
    if (!s) return 0;
    if (typeof s.timestamp_ms === "number" && s.timestamp_ms > 0) {
      return Math.floor(s.timestamp_ms / 1000);
    }
    if (typeof s.timestamp === "number" && s.timestamp > 0) {
      return s.timestamp > 1e12 ? Math.floor(s.timestamp / 1000) : Math.floor(s.timestamp);
    }
    return 0;
  }

  function getCanvasCssSize(canvas) {
    if (!canvas) return { width: 0, height: 0 };
    const cached = canvasSizeCache.get(canvas);
    if (cached && cached.width >= 10 && cached.height >= 4) {
      return cached;
    }
    const w = canvas.clientWidth || 0;
    const h = canvas.clientHeight || 0;
    if (w >= 10 && h >= 4) {
      const sz = { width: w, height: h };
      canvasSizeCache.set(canvas, sz);
      return sz;
    }
    const rect = canvas.getBoundingClientRect();
    const sz = { width: rect.width, height: rect.height };
    if (sz.width >= 10 && sz.height >= 4) canvasSizeCache.set(canvas, sz);
    return sz;
  }

  function drawSplineChart(canvas, samples, dlColor, ulColor, hoverIdxOverride) {
    if (!canvas) return;
    const rect = getCanvasCssSize(canvas);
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

    const rawArr = Array.isArray(samples) ? samples : [];
    const data = rawArr.length > 1
      ? rawArr
      : rawArr.length === 1
        ? [{ dl_bps: rawArr[0].dl_bps || 0, up_bps: rawArr[0].up_bps || 0, timestamp: sampleTimestampSecs(rawArr[0]) - 1 }, rawArr[0]]
        : [{ dl_bps: 0, up_bps: 0 }, { dl_bps: 0, up_bps: 0 }];

    let maxRate = 1024;
    for (let i = 0; i < data.length; i += 1) {
      if ((data[i].dl_bps || 0) > maxRate) maxRate = data[i].dl_bps;
      if ((data[i].up_bps || 0) > maxRate) maxRate = data[i].up_bps;
    }
    maxRate = maxRate * 1.15;

    const padTop = 10;
    const padBottom = 10;
    const padLeft = 6;
    const padRight = 68;
    const plotW = Math.max(20, cw - padLeft - padRight);
    const plotH = Math.max(20, ch - padTop - padBottom);

    const isLight = cachedThemeVars.isLight;
    const gridColor = isLight ? "rgba(15, 23, 42, 0.09)" : "rgba(255, 255, 255, 0.08)";
    const baseColor = isLight ? "rgba(15, 23, 42, 0.16)" : "rgba(255, 255, 255, 0.15)";
    const labelColor = isLight ? "#5a647a" : "#9cb0db";

    ctx.lineWidth = 1;
    const uiChartFont = cachedThemeVars.fontFamily || "Segoe UI, sans-serif";
    ctx.font = `600 10px ${uiChartFont}`;
    ctx.fillStyle = labelColor;
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";

    const lines = 3;
    for (let g = 0; g <= lines; g += 1) {
      const y = Math.round(padTop + (plotH * g) / lines) + 0.5;
      ctx.strokeStyle = g === lines ? baseColor : gridColor;
      ctx.beginPath();
      ctx.moveTo(padLeft, y);
      ctx.lineTo(padLeft + plotW, y);
      ctx.stroke();
      const rateAtLine = maxRate * (1 - g / lines);
      ctx.fillText(formatSpeed(rateAtLine), cw - 4, y);
    }

    const computePoints = (getter) => {
      const pts = [];
      const count = data.length;
      for (let i = 0; i < count; i += 1) {
        const x = padLeft + (plotW * i) / Math.max(1, count - 1);
        const norm = Math.min(1, Math.max(0, getter(data[i]) / maxRate));
        const y = padTop + plotH * (1 - norm);
        pts.push({ x, y });
      }
      return pts;
    };

    const drawSeries = (pts, strokeHex, fillRgbaTop, fillRgbaBottom) => {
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

    const ulPts = computePoints((s) => s.up_bps || 0);
    const dlPts = computePoints((s) => s.dl_bps || 0);
    drawSeries(ulPts, ulColor, "rgba(16, 185, 129, 0.24)", "rgba(16, 185, 129, 0.01)");
    drawSeries(dlPts, dlColor, "rgba(56, 189, 248, 0.28)", "rgba(56, 189, 248, 0.02)");

    const prevMeta = chartHoverMeta.get(canvas);
    const hoverIdx = hoverIdxOverride !== undefined
      ? hoverIdxOverride
      : (prevMeta && typeof prevMeta.hoverIdx === "number" ? prevMeta.hoverIdx : -1);

    if (hoverIdx >= 0 && hoverIdx < data.length) {
      const hx = dlPts[hoverIdx].x;
      ctx.save();
      ctx.strokeStyle = isLight ? "rgba(15, 23, 42, 0.32)" : "rgba(255, 255, 255, 0.35)";
      ctx.lineWidth = 1;
      ctx.setLineDash([3, 3]);
      ctx.beginPath();
      ctx.moveTo(hx, padTop);
      ctx.lineTo(hx, padTop + plotH);
      ctx.stroke();
      ctx.restore();

      const drawDot = (pt, color) => {
        ctx.beginPath();
        ctx.arc(pt.x, pt.y, 4, 0, Math.PI * 2);
        ctx.fillStyle = color;
        ctx.fill();
        ctx.lineWidth = 1.6;
        ctx.strokeStyle = isLight ? "#ffffff" : "#0f172a";
        ctx.stroke();
      };
      drawDot(ulPts[hoverIdx], ulColor);
      drawDot(dlPts[hoverIdx], dlColor);
    }

    chartHoverMeta.set(canvas, {
      data,
      padLeft,
      padTop,
      plotW,
      plotH,
      maxRate,
      dlColor,
      ulColor,
      hoverIdx
    });

    ctx.restore();
  }

  function bindChartHover(canvas) {
    if (!canvas || canvas.dataset.hoverBound) return;
    canvas.dataset.hoverBound = "1";
    canvas.addEventListener("mousemove", (e) => {
      const meta = chartHoverMeta.get(canvas);
      if (!meta || !meta.data || meta.data.length === 0) return;
      const rect = canvas.getBoundingClientRect();
      const relX = e.clientX - rect.left - meta.padLeft;
      const ratio = Math.max(0, Math.min(1, relX / Math.max(1, meta.plotW)));
      const idx = Math.round(ratio * (meta.data.length - 1));
      const sample = meta.data[idx];
      if (!sample) return;

      const lastSample = meta.data[meta.data.length - 1];
      const tCur = sampleTimestampSecs(sample);
      const tLast = sampleTimestampSecs(lastSample);
      const secAgo = (tLast > 0 && tCur > 0 && tLast >= tCur)
        ? (tLast - tCur)
        : (meta.data.length - 1 - idx);
      const timeText = tr("graphHoverTime").replace("{sec}", String(secAgo));
      const html = `
        <div style="font-weight:700;margin-bottom:2px;">${escapeHtml(timeText)}</div>
        <div style="color:${meta.dlColor};">↓ ${escapeHtml(formatSpeed(sample.dl_bps || 0))}</div>
        <div style="color:${meta.ulColor};">↑ ${escapeHtml(formatSpeed(sample.up_bps || 0))}</div>`;
      showCanvasTooltip(e.clientX, e.clientY, html);
      if (meta.hoverIdx !== idx) {
        drawSplineChart(canvas, meta.data, meta.dlColor, meta.ulColor, idx);
      }
    });
    canvas.addEventListener("mouseleave", () => {
      const meta = chartHoverMeta.get(canvas);
      hideCanvasTooltip();
      if (meta && meta.hoverIdx !== -1) {
        drawSplineChart(canvas, meta.data, meta.dlColor, meta.ulColor, -1);
      }
    });
  }

  function buildDisplayPieceStates(pieceStates, progressFallback) {
    if (Array.isArray(pieceStates) && pieceStates.length > 0) {
      return pieceStates;
    }
    const bins = 160;
    const p = Math.max(0, Math.min(1, Number(progressFallback) || 0));
    const arr = new Array(bins).fill(0);
    if (p >= 0.9999) {
      arr.fill(2);
      return arr;
    }
    if (p > 0) {
      const done = Math.min(bins, Math.max(1, Math.round(p * bins)));
      for (let i = 0; i < done; i += 1) arr[i] = 2;
      if (done < bins) arr[done] = 1;
    }
    return arr;
  }

  function drawPieceMap(canvas, pieceStates, progressFallback, mode, piecesCount, hoverIdxOverride) {
    if (!canvas) return;
    const states = buildDisplayPieceStates(pieceStates, progressFallback);
    const cleanMode = mode || (Array.isArray(pieceStates) && pieceStates.length > 0 ? "exact" : "estimated");
    const hoverIdx = hoverIdxOverride !== undefined ? hoverIdxOverride : pieceMapState.hoverIdx;

    pieceMapState = {
      states,
      progress: Math.max(0, Math.min(1, Number(progressFallback) || 0)),
      mode: cleanMode,
      piecesCount: Number(piecesCount) || 0,
      piecesCompleted: pieceMapState.piecesCompleted || 0,
      hoverIdx
    };

    const rect = getCanvasCssSize(canvas);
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

    const total = states.length;
    if (total === 0) {
      ctx.restore();
      return;
    }

    const accent = cachedThemeVars.accent || "#8b5cf6";
    const isLight = cachedThemeVars.isLight;
    const emptyColor = isLight ? "rgba(15, 23, 42, 0.12)" : "rgba(255, 255, 255, 0.09)";
    const activeColor = cleanMode === "checking" ? "#f59e0b" : "#38bdf8";

    const doneGrad = ctx.createLinearGradient(0, 0, cw, ch);
    doneGrad.addColorStop(0, accent);
    doneGrad.addColorStop(0.55, "#10b981");
    doneGrad.addColorStop(1, "#34d399");

    const segW = cw / total;
    const gap = segW > 3.2 ? 1 : 0.4;

    for (let i = 0; i < total; i += 1) {
      const val = states[i];
      ctx.fillStyle = val === 2 ? doneGrad : val === 1 ? activeColor : emptyColor;
      const x = i * segW;
      const bw = Math.max(1, segW - gap);
      ctx.fillRect(x, 1, bw, Math.max(2, ch - 2));
    }

    if (hoverIdx >= 0 && hoverIdx < total) {
      const hx = hoverIdx * segW;
      const hbw = Math.max(2, segW);
      ctx.strokeStyle = isLight ? "#0f172a" : "#ffffff";
      ctx.lineWidth = 1.5;
      ctx.strokeRect(hx + 0.5, 0.5, Math.max(2, hbw - 1), Math.max(2, ch - 1));
    }

    ctx.restore();
  }

  function bindPieceMapHover(canvas) {
    if (!canvas || canvas.dataset.hoverBound) return;
    canvas.dataset.hoverBound = "1";
    canvas.addEventListener("mousemove", (e) => {
      const states = pieceMapState.states || [];
      if (states.length === 0) return;
      const rect = canvas.getBoundingClientRect();
      const relX = Math.max(0, Math.min(rect.width - 1, e.clientX - rect.left));
      const idx = Math.min(states.length - 1, Math.floor((relX / Math.max(1, rect.width)) * states.length));
      const val = states[idx];
      const totalPieces = pieceMapState.piecesCount > 0 ? pieceMapState.piecesCount : states.length;
      const fromPiece = Math.floor((idx * totalPieces) / states.length) + 1;
      const toPiece = Math.max(fromPiece, Math.floor(((idx + 1) * totalPieces) / states.length));
      const statusText = val === 2
        ? tr("pieceMapDone")
        : val === 1
          ? tr("pieceMapActive")
          : tr("pieceMapMissing");
      const pct = (pieceMapState.progress * 100).toFixed(1);
      const label = tr("pieceMapTooltip")
        .replace("{from}", formatNumber(fromPiece))
        .replace("{to}", formatNumber(toPiece))
        .replace("{status}", statusText)
        .replace("{pct}", pct);
      showCanvasTooltip(e.clientX, e.clientY, escapeHtml(label));
      if (pieceMapState.hoverIdx !== idx) {
        drawPieceMap(canvas, states, pieceMapState.progress, pieceMapState.mode, pieceMapState.piecesCount, idx);
      }
    });
    canvas.addEventListener("mouseleave", () => {
      hideCanvasTooltip();
      if (pieceMapState.hoverIdx !== -1) {
        drawPieceMap(canvas, pieceMapState.states, pieceMapState.progress, pieceMapState.mode, pieceMapState.piecesCount, -1);
      }
    });
  }

  function getDetailSpeedSeries(hash, detail) {
    if (detail && Array.isArray(detail.speed_history) && detail.speed_history.length > 0) {
      return detail.speed_history;
    }
    return torrentSpeedHistory.get(hash) || [];
  }

  function redrawVisibleCanvases() {
    if (!appState) return;
    const chartCard = document.getElementById("speedChartCard");
    if (chartCard && !chartCard.classList.contains("hidden") && !chartCard.classList.contains("collapsed")) {
      drawSplineChart(document.getElementById("speedChart"), appState.speed_history || [], "#38bdf8", "#10b981");
    }
    const drawer = document.getElementById("detailsDrawer");
    if (drawer && !drawer.classList.contains("collapsed") && selectedHash) {
      const liveT = (appState.torrents || []).find((x) => x.hash === selectedHash);
      const detail = currentDetail && currentDetail.torrent && currentDetail.torrent.hash === selectedHash ? currentDetail : null;
      const t = liveT || (detail && detail.torrent);
      if (t) {
        if (activeDetailTab === "general") {
          drawPieceMap(
            document.getElementById("pieceMapCanvas"),
            detail ? detail.piece_states : [],
            t.progress || 0,
            detail ? detail.piece_map_mode : "",
            t.pieces_count || 0
          );
        } else if (activeDetailTab === "graph") {
          drawSplineChart(
            document.getElementById("detailSpeedChart"),
            getDetailSpeedSeries(t.hash, detail),
            "#38bdf8",
            "#10b981"
          );
        }
      }
    }
  }

  function initCanvasResizeObservers() {
    if (typeof ResizeObserver === "undefined") return;
    let rafPending = false;
    const scheduleRedraw = () => {
      if (rafPending) return;
      rafPending = true;
      requestAnimationFrame(() => {
        rafPending = false;
        redrawVisibleCanvases();
        const statsModal = document.getElementById("statsModal");
        if (statsModal && !statsModal.classList.contains("hidden")) {
          drawStatsDailyChart();
        }
      });
    };
    const ro = new ResizeObserver((entries) => {
      for (let i = 0; i < entries.length; i += 1) {
        const entry = entries[i];
        if (entry.target && entry.target.tagName === "CANVAS") {
          canvasSizeCache.set(entry.target, {
            width: entry.contentRect.width,
            height: entry.contentRect.height
          });
        }
      }
      scheduleRedraw();
    });
    ["speedChart", "pieceMapCanvas", "detailSpeedChart", "statsDailyChart"].forEach((id) => {
      const el = document.getElementById(id);
      if (el) {
        ro.observe(el);
        if (el.parentElement) ro.observe(el.parentElement);
      }
    });
  }

  // =========================================================================
  // Appearance & Translations
  // =========================================================================

  function applyAppearance(settings) {
    if (!settings) return;
    const theme = normalizeThemeId(settings.theme || "midnight");
    const cssTheme = themeCssClass(theme);
    const navStruct = normalizeNavStructure(settings.nav_structure || "s1");
    const iconPack = normalizeIconPack(settings.icon_pack || "sculpted_toy_hd");
    const layoutView = normalizeLayoutView(settings.layout_view || "flagship");
    const iconOnly = !!settings.icon_only_nav;
    const reducedMotion = !!settings.reduced_motion;
    const rawBlur = Number(settings.glass_blur);
    const glassBlur = Math.max(0, Math.min(28, Number.isFinite(rawBlur) ? Math.round(rawBlur) : 18));
    const glassEnabled = settings.glass_enabled !== false;
    const dotGridEnabled = settings.dot_grid_enabled !== false;
    const compact = !!settings.compact_mode;
    const density = settings.ui_density || "comfortable";
    const dense = density === "compact";
    const spacious = density === "spacious";
    const sbCollapsed = !!settings.sidebar_collapsed;
    const isMax = document.body.classList.contains("is-maximized");
    const isMobDrawer = document.body.classList.contains("mobile-drawer-open");
    const accent = settings.accent || "#8B5CF6";
    const activeFontId = normalizeFontId(settings.font);
    const rawScale = settings.ui_scale || "auto";
    const swVal = !sidebarDragging && settings.sidebar_width ? Math.max(224, Math.min(560, Number(settings.sidebar_width) || 268)) : 0;
    const rawLang = settings.language || "auto";
    const normLang = String(rawLang).trim().toLowerCase() === "auto" ? detectOsLangFromState() : normalizeLang(rawLang);

    const appearanceKey = `${theme}|${navStruct}|${iconPack}|${layoutView}|${iconOnly ? 1 : 0}|${reducedMotion ? 1 : 0}|${glassBlur}|${glassEnabled ? 1 : 0}|${dotGridEnabled ? 1 : 0}|${compact ? 1 : 0}|${density}|${sbCollapsed ? 1 : 0}|${isMax ? 1 : 0}|${isMobDrawer ? 1 : 0}|${accent}|${activeFontId}|${rawScale}|${swVal}|${normLang}`;
    if (appearanceKey === lastAppearanceKey) {
      return;
    }
    lastAppearanceKey = appearanceKey;

    document.body.className = `${cssTheme}${compact ? " compact-mode" : ""}${dense ? " density-compact" : ""}${spacious ? " density-spacious" : ""}${sbCollapsed ? " sidebar-collapsed" : ""}${reducedMotion ? " reduced-motion" : ""}${!glassEnabled ? " st-no-glass" : ""}${!dotGridEnabled ? " st-no-dots" : ""}${isMax ? " is-maximized" : ""}${isMobDrawer ? " mobile-drawer-open" : ""}`;
    document.body.setAttribute("data-theme-id", theme);
    document.body.setAttribute("data-struct", navStruct);
    document.body.setAttribute("data-icon-pack", iconPack);
    document.body.setAttribute("data-layout-view", layoutView);
    document.body.setAttribute("data-icon-only", iconOnly ? "1" : "0");
    if (window.STORM_PRISM && window.STORM_PRISM.EcoPerf) {
      window.STORM_PRISM.EcoPerf.setTier(reducedMotion ? "eco" : (glassBlur < 10 ? "balanced" : "full"));
    }
    applyDesktopPrismIcons(iconPack);

    const ribbon = document.getElementById("compactRibbon");
    if (ribbon) ribbon.classList.toggle("hidden", !compact);

    if (compact && lastCompactMode !== true) {
      const drawer = document.getElementById("detailsDrawer");
      if (drawer && !drawer.classList.contains("collapsed")) {
        drawer.classList.add("collapsed");
      }
      sendIpc("set_detail_view_state", {
        open: false,
        tab: activeDetailTab,
        hash: selectedHash,
        request_now: false
      });
    }
    lastCompactMode = compact;

    const sbBtn = document.getElementById("btnToggleSidebar");
    if (sbBtn) sbBtn.classList.toggle("active", sbCollapsed);

    const btnGrad = resolveAccentButtonGradient(accent);
    const accentRgb = hexToRgbTuple(accent);
    const lightMode = isLightTheme(theme);
    document.documentElement.style.setProperty("--accent", accent);
    document.documentElement.style.setProperty("--accent-rgb", accentRgb);
    document.documentElement.style.setProperty("--t-accent", accent);
    document.documentElement.style.setProperty("--t-accent-rgb", accentRgb);
    document.documentElement.style.setProperty("--accent-fg", "#ffffff");
    document.documentElement.style.setProperty("--s-btn-top", btnGrad.top);
    document.documentElement.style.setProperty("--s-btn-bot", btnGrad.bot);
    document.documentElement.style.setProperty("--st-glass-blur", `${glassBlur}px`);
    let metaScheme = document.querySelector('meta[name="color-scheme"]');
    if (!metaScheme) {
      metaScheme = document.createElement("meta");
      metaScheme.name = "color-scheme";
      document.head.appendChild(metaScheme);
    }
    metaScheme.content = lightMode ? "only light" : "only dark";
    let metaThemeColor = document.querySelector('meta[name="theme-color"]');
    if (metaThemeColor) {
      metaThemeColor.content = lightMode ? "#f8fafd" : "#0a091c";
    }

    const fontEntry = FONTS.find((f) => f.id === activeFontId) || FONTS[0];
    const resolvedFont = fontEntry ? (FONT_STACKS[fontEntry.id] || fontEntry.family) : '"Century Gothic", "Segoe UI", sans-serif';
    if (fontEntry) {
      document.documentElement.style.setProperty("--font-family", resolvedFont);
    }

    cachedThemeVars = {
      accent,
      isLight: isLightTheme(theme),
      fontFamily: resolvedFont
    };

    const scaleVal = rawScale === "auto" ? 1 : (parseInt(rawScale, 10) || 100) / 100;
    cachedUiScale = scaleVal;
    document.documentElement.style.setProperty("--ui-scale", String(scaleVal));
    document.documentElement.style.setProperty("--storm-ui-scale", String(scaleVal));
    const nextGap = compact ? 6 : (dense ? 7 : 10);
    const nextCardLayoutKey = `${compact}|${density}|${scaleVal}|${activeFontId}|${layoutView}`;
    if (measuredCardGap !== nextGap || window.__stormLastCardLayoutKey !== nextCardLayoutKey) {
      measuredCardGap = nextGap;
      measuredCardHeight = 0;
      measuredTableRowHeight = 0;
      cachedCardsOffsetTop = -1;
      window.__stormLastCardLayoutKey = nextCardLayoutKey;
    }

    if (swVal > 0) {
      document.documentElement.style.setProperty("--sidebar-width", `${swVal}px`);
    }

    window.STORM_CURRENT_LANG = normLang;
    document.documentElement.lang = normLang;
    document.documentElement.dir = (normLang === "ar" || normLang === "ur") ? "rtl" : "ltr";

    const compactBtn = document.getElementById("btnCompact");
    if (compactBtn) {
      compactBtn.classList.toggle("active", compact);
      const cTip = trEx(compact ? "tip_exit_compact" : "tip_compact", compact ? "Exit Compact Mode" : "Compact Mode");
      compactBtn.setAttribute("data-storm-tip", cTip);
      compactBtn.setAttribute("aria-label", cTip);
    }

    // DEF-012: zero background canvas shader loops by default
    stopStormCanvas();
    cachedCardsOffsetTop = -1;
    requestAnimationFrame(() => syncWinMaxSnapRect());
  }

  function translateStaticUi(force) {
    const lang = currentLang();
    if (!force && lastTranslatedLang === lang) return;
    lastTranslatedLang = lang;

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (!el.dataset.i18nFallback) {
        el.dataset.i18nFallback = el.textContent || "";
      }
      if (k) el.textContent = trEx(k, el.dataset.i18nFallback);
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      const k = el.getAttribute("data-i18n-title");
      if (k) {
        el.setAttribute("data-storm-tip", trEx(k, el.getAttribute("data-storm-tip") || ""));
        el.removeAttribute("title");
      }
    });
    syncDesktopLangFlag();
    document.querySelectorAll("[data-i18n-aria]").forEach((el) => {
      const k = el.getAttribute("data-i18n-aria");
      if (k) el.setAttribute("aria-label", trEx(k, el.getAttribute("aria-label") || ""));
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const k = el.getAttribute("data-i18n-placeholder");
      if (k) el.setAttribute("placeholder", trEx(k, el.getAttribute("placeholder") || ""));
    });
    document.querySelectorAll("#statusFilterNav .nav-pill, #hypHorizNav .nav-pill").forEach((btn) => {
      const lbl = btn.querySelector(".nav-lbl");
      if (lbl && lbl.textContent) {
        btn.setAttribute("data-tip", lbl.textContent.trim());
        btn.setAttribute("data-storm-tip", lbl.textContent.trim()); btn.removeAttribute("title");
      }
    });
    const sbRes = document.getElementById("sidebarResizer");
    if (sbRes) {
      const rTip = trEx("resize_sidebar_tip", "Drag to resize sidebar, double-click to reset");
      sbRes.setAttribute("data-storm-tip", rTip);
      sbRes.setAttribute("aria-label", rTip);
    }

    const searchInp = document.getElementById("searchInput");
    if (searchInp) searchInp.placeholder = tr("search_placeholder");
    const addMagInp = document.getElementById("addMagnetInput");
    if (addMagInp) addMagInp.placeholder = tr("addMagnetMultiPlaceholder", "magnet:?xt=urn:btih:... (по одной ссылке в строке)");
    const rssFilterInp = document.getElementById("rssItemFilter");
    if (rssFilterInp) rssFilterInp.placeholder = tr("rssSearchPlaceholder", "Поиск выпусков...");
    const customNameInp = document.getElementById("addCustomName");
    if (customNameInp) customNameInp.placeholder = tr("custom_name_placeholder");
    const incPathInp = document.getElementById("addIncompletePath");
    if (incPathInp) incPathInp.placeholder = tr("incomplete_path_placeholder");
    const btnInspectMag = document.getElementById("btnInspectMagnet");
    if (btnInspectMag) btnInspectMag.textContent = trEx("load_metadata");
    const infoHashEl = document.getElementById("addInfoHash");
    if (infoHashEl) infoHashEl.setAttribute("data-storm-tip", trEx("copy_hash"));
    const addFilterInp = document.getElementById("addFileFilterInput");
    if (addFilterInp) addFilterInp.placeholder = tr("filter_files_placeholder");
    const detFilterInp = document.getElementById("detailFileFilterInput");
    if (detFilterInp) detFilterInp.placeholder = tr("filter_files_placeholder");
    const ipBlInp = document.getElementById("setIpBlocklistUrl");
    if (ipBlInp) ipBlInp.placeholder = tr("ip_blocklist_placeholder", ipBlInp.placeholder);
    const sideNewTagInp = document.getElementById("inpSidebarNewTag");
    if (sideNewTagInp) sideNewTagInp.placeholder = tr("new_tag_placeholder");
    const snapSearchInp = document.getElementById("snapTaskSearch");
    if (snapSearchInp) snapSearchInp.placeholder = tr("snap_tasks_filter");

    const titleMap = [
      ["btnTitleAltSpeed", "speed_limit_toggle"],
      ["btnCompact", "tip_compact"],
      ["btnOpenGuide", "tip_guide"],
      ["btnSettings", "tip_settings"],
      ["btnToggleMiniWidget", "btnMiniWidget"],
      ["btnWinMin", "tip_min"],
      ["btnWinMax", document.body.classList.contains("is-maximized") ? "tip_restore" : "tip_max"],
      ["btnWinClose", "tip_close"],
      ["btnPresetCategories", "preset_categories_btn"],
      ["btnToggleSidebar", "toggleSidebar"],
      ["tipRomHideBeta", "oneG1rTipBeta"],
      ["tipRomHideProto", "oneG1rTipProto"],
      ["tipRomHideDemo", "oneG1rTipDemo"],
      ["tipRomHideSample", "oneG1rTipSample"],
      ["tipRomHideUnl", "oneG1rTipUnl"],
      ["tipRomHidePirate", "oneG1rTipPirate"],
      ["tipRomHideBios", "oneG1rTipBios"]
    ];
    for (let i = 0; i < titleMap.length; i += 1) {
      const el = document.getElementById(titleMap[i][0]);
      if (el) el.setAttribute("data-storm-tip", tr(titleMap[i][1]));
    }
    const btnCreateCat = document.getElementById("btnCreateCategory");
    if (btnCreateCat) btnCreateCat.setAttribute("data-storm-tip", trEx("create_category"));
    const btnCreateTag = document.getElementById("btnCreateTag");
    if (btnCreateTag) btnCreateTag.setAttribute("data-storm-tip", trEx("add_tag"));
    const btnAddInlineCat = document.getElementById("btnAddInlineCat");
    if (btnAddInlineCat) btnAddInlineCat.setAttribute("data-storm-tip", trEx("create_category"));

    // V1.3 shared i18n keys
    const v13Map = [
      ["lblPmDone", "pieceMapDone"],
      ["lblPmActive", "pieceMapActive"],
      ["lblPmMissing", "pieceMapMissing"],
      ["lblGraphPeakDl", "graphPeakDl"],
      ["lblGraphPeakUl", "graphPeakUl"],
      ["lblGraphAvgDl", "graphAvgDl"],
      ["lblGraphAvgUl", "graphAvgUl"],
      ["btnLogFilterAll", "logFilterAll"],
      ["btnLogFilterInfo", "logFilterInfo"],
      ["btnLogFilterWarn", "logFilterWarn"],
      ["btnLogFilterError", "logFilterError"],
      ["btnCopyLogs", "logCopyBtn"],
      ["ctxQueueTop", "queueTop"],
      ["ctxQueueUp", "queueUp"],
      ["ctxQueueDown", "queueDown"],
      ["ctxQueueBottom", "queueBottom"],
      ["lblReannounce", "trackerReannounce"],
      ["lblAddTrackersDialog", "trackerAddInline"],
      ["lblBoostTrackers", "trackerBoost"],
      ["lblMinervaAutoSyncHint", "minervaAutoSyncHint"],
      ["lblSideDiskIo", "sideDiskIo"],
      ["lblBtnOpenCreator", "btnCreateTorrent"],
      ["lblBtnOpenRss", "btnRss"],
      ["lblBtnOpenStats", "btnStats"],
      ["lblTableColumnsBtn", "colPickerBtn"],
      ["lblToggleGraphBtn", "toggleGraphBtn"],
      ["lblToolbarStartAll", "startAll"],
      ["lblToolbarPauseAll", "stopAll"],
      ["lblToolbarForceStartAll", "forceStartAll"],
      ["lblToolbarRecheckAll", "recheckAll"],
      ["lblOneG1rHide", "oneG1rHideLabel"],
      ["lblOneGarRegions", "oneGarRegionsLabel"],
      ["lblFloatingWidgetSize", "widgetSizeLabel"],
      ["optWidgetSizeCompact", "widgetSizeCompact"],
      ["optWidgetSizeStandard", "widgetSizeStandard"],
      ["optWidgetSizeExpanded", "widgetSizeExpanded"],
      ["lblFloatingWidgetAlwaysOnTop", "widgetAlwaysOnTop"],
      ["lblFloatingWidgetShowGraph", "widgetShowGraph"],
      ["lblFloatingWidgetShowTopTorrent", "widgetShowTopTorrent"],
      ["lblCreatorSourceInfo", "creatorSourceInfo"],
      ["lblCreatorTotalSize", "creatorTotalSize"],
      ["lblCreatorFilesCount", "creatorFilesCount"],
      ["lblCreatorAutoPiece", "creatorAutoPiece"],
      ["btnRssTabRecs", "rssRecTab"],
      ["lblRssRecTitle", "rssRecTitle"],
      ["lblRssRecDesc", "rssRecDesc"],
      ["btnStatsPeriod7", "statsPeriod7d"],
      ["btnStatsPeriod14", "statsPeriod14d"],
      ["btnStatsPeriod30", "statsPeriod30d"],
      ["lblStatsToday", "statsToday"],
      ["lblStatsWeek", "statsWeek"],
      ["lblStatsMonth", "statsMonth"],
      ["lblStatsAllTime", "statsAllTime"],
      ["lblStatsStatusDist", "statsStatusDist"],
      ["lblStatsTopLargest", "statsTopLargest"],
      ["lblStatsTopUploaded", "statsTopUploaded"],
      ["lblStatsDrivesTitle", "statsByDrive"],
      ["lblColPickerTitle", "colPickerTitle"],
      ["btnResetTableColumns", "colResetDefaults"],
      ["btnDetailFilesTree", "filesViewTree"],
      ["btnDetailFilesList", "filesViewList"],
      ["btnDetailFilesExpandAll", "filesExpandAll"],
      ["btnDetailFilesCollapseAll", "filesCollapseAll"],
      ["lblRefreshTrackerList", "trackerSubRefresh"],
      ["lblWebSeedsTitle", "webSeedsTitle"],
      ["tabBtnAutomation", "tabAutomation"],
      ["lblGameModeTitle", "gameModeTitle"],
      ["lblGameModeEnabled", "gameModeEnable"],
      ["lblGameModeFullscreen", "gameModeFullscreen"],
      ["lblGameModeAction", "gameModeAction"],
      ["optGameModeLimit", "gameModeActionLimit"],
      ["optGameModePause", "gameModeActionPause"],
      ["lblGameModeDl", "gameModeDlLimit"],
      ["lblGameModeUl", "gameModeUlLimit"],
      ["lblGameModeProcesses", "gameModeProcesses"],
      ["lblScheduleGridTitle", "schedGridTitle"],
      ["lblSchedMode0", "schedModeNormal"],
      ["lblSchedMode1", "schedModeAlt"],
      ["lblSchedMode2", "schedModePaused"],
      ["lblSchedMode3", "schedModeTurbo"],
      ["btnClearScheduleGrid", "schedClearAll"],
      ["lblPostActionsTitle", "postActionsTitle"],
      ["lblAutoMoveCompleted", "autoMoveCompleted"],
      ["lblAutoExtractArchives", "autoExtractArchives"],
      ["lblPostCmdEnabled", "postCmdEnable"],
      ["lblDiskGuardTitle", "diskGuardTitle"],
      ["lblDiskGuardMinGb", "diskGuardMinGb"],
      ["lblVpnBindTitle", "vpnSecurityTitle"],
      ["btnRefreshNetInterfaces", "refreshInterfaces"],
      ["lblVpnKillSwitch", "vpnKillSwitch"],
      ["lblVpnAutoResume", "vpnAutoResume"],
      ["lblProxyTitle", "proxyTitle"],
      ["lblProxyType", "proxyType"],
      ["lblProxyHost", "proxyHost"],
      ["lblProxyPort", "proxyPort"],
      ["lblProxyUser", "proxyUser"],
      ["lblProxyPass", "proxyPass"],
      ["lblIpBlocklistTitle", "ipFilterTitle"],
      ["lblPortDiagTitle", "portDiagTitle"],
      ["btnDiagnosePort", "portDiagCheckBtn"],
      ["lblTrackerSubTitle", "trackerSubTitle"],
      ["btnSettingsRefreshTrackers", "trackerSubRefresh"],
      ["lblTrackerListAutoUpdate", "trackerSubAuto"],
      ["lblWindowsToasts", "windowsToastsEnable"],
      ["lblFloatingWidgetTitle", "floatingWidgetTitle"],
      ["lblFloatingWidgetOpacity", "floatingWidgetOpacity"],
      ["lblFullBackupTitle", "backupTitle"],
      ["btnExportFullBackup", "backupExportBtn"],
      ["btnImportFullBackup", "backupImportBtn"],
      ["lblCreateTorrentTitle", "creatorTitle"],
      ["lblCreateSource", "creatorSource"],
      ["btnPickCreateSourceFile", "creatorPickFile"],
      ["btnPickCreateSourceFolder", "creatorPickFolder"],
      ["lblCreateOutput", "creatorOutput"],
      ["lblCreatePieceLength", "creatorPieceSize"],
      ["lblCreatePrivate", "creatorPrivate"],
      ["lblCreateStartSeeding", "creatorStartSeeding"],
      ["lblCreateTags", "createTags"],
      ["lblCreateComment", "creatorComment"],
      ["lblCreateTrackers", "creatorTrackers"],
      ["lblCreateWebSeeds", "creatorWebSeeds"],
      ["btnStartCreateTorrent", "creatorCreateBtn"],
      ["lblRssModalTitle", "rssTitle"],
      ["btnRssRefreshAll", "rssRefreshAll"],
      ["btnRssTabItems", "rssFeedsTab"],
      ["btnRssTabRules", "rssRulesTab"],
      ["lblRssRuleEditorTitle", "rssRuleEditorTitle"],
      ["btnRssNewRule", "rssAddRule"],
      ["lblRssRuleName", "rssRuleName"],
      ["lblRssRuleEnabled", "rssRuleEnabled"],
      ["lblRssRuleFeeds", "rssRuleFeeds"],
      ["lblRssRuleMust", "rssMustContain"],
      ["lblRssRuleMustNot", "rssMustNotContain"],
      ["lblRssRuleTags", "rssRuleTags"],
      ["lblRssRuleRegex", "rssUseRegex"],
      ["lblRssRulePaused", "rssRulePaused"],
      ["lblRssRule1g1r", "rssApply1g1r"],
      ["btnRssSaveRule", "rssSaveRule"],
      ["lblStatsModalTitle", "statsTitle"],
      ["lblStatTotalDl", "statsAllTimeDl"],
      ["lblStatTotalUl", "statsAllTimeUl"],
      ["lblStatRatio", "statsAllTimeRatio"],
      ["lblStatPeakDl", "statsPeakDl"],
      ["lblStatPeakUl", "statsPeakUl"],
      ["lblStatCompleted", "statsCompleted"],
      ["lblStatsDailyTitle", "statsDailyChart"],
      ["lblStatsCategoriesTitle", "statsByCategory"],
      ["btnResetLifetimeStats", "statsResetBtn"],
      ["lblStatsResetConfirm", "statsResetConfirm"],
      ["ctxSetCategory", "changeCategory"]
    ];
    for (let i = 0; i < v13Map.length; i += 1) {
      const el = document.getElementById(v13Map[i][0]);
      if (el) el.textContent = tr(v13Map[i][1]);
    }

    // Extra bilingual labels
    const map = [
      ["lblSidebarTags", "sidebar_tags"],
      ["lblAddTags", "tags_label"],
      ["lblRenameTags", "tags_label"],
      ["lblRenameTrackers", "trackers_multiline_label"],
      ["thTrackerMessage", "tracker_message"],
      ["lblHealthRam", "health_ram"],
      ["lblKpiTraffic", "kpi_traffic"],
      ["lblReseedSignal", "reseed_signal"],
      ["ctxReseedRequest", "reseed_request"],
      ["lblReseedSectionTitle", "reseed_section_title"],
      ["lblReseedAutoSignal", "reseed_auto_signal"],
      ["lblReseedAutoEmail", "reseed_auto_email"],
      ["lblReseedStallMins", "reseed_stall_mins"],
      ["lblReseedCooldownHours", "reseed_cooldown_hours"],
      ["lblReseedDefaultEmail", "reseed_default_email"],
      ["lblSmtpHost", "smtp_host"],
      ["lblSmtpPort", "smtp_port"],
      ["lblSmtpTlsMode", "smtp_tls_mode"],
      ["lblSmtpFrom", "smtp_from"],
      ["lblSmtpUser", "smtp_user"],
      ["lblSmtpPass", "smtp_pass"],
      ["btnTestSmtp", "smtp_test_btn"],
      ["reseedModalTitle", "reseed_modal_title"],
      ["lblReseedDetectedEmails", "reseed_detected_emails"],
      ["lblReseedDetectedUrls", "reseed_detected_urls"],
      ["lblReseedTo", "reseed_to"],
      ["lblReseedSubject", "reseed_subject"],
      ["lblReseedBody", "reseed_body"],
      ["btnReseedOpenSettings", "reseed_open_settings"],
      ["btnReseedCopyBody", "reseed_copy_body"],
      ["btnReseedMailto", "reseed_mailto_btn"],
      ["btnReseedTrackerSignal", "reseed_tracker_signal_btn"],
      ["btnReseedSendSmtp", "reseed_send_smtp_btn"],
      ["lblDetailFirstLast", "detail_first_last"],
      ["lblDetailLimits", "detail_limits"],
      ["ctxCopyHash", "copy_hash"],
      ["ctxRename", "rename"],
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
    const rootRenBtn = document.getElementById("vfileRootRenameBtn");
    if (rootRenBtn) rootRenBtn.setAttribute("data-storm-tip", tr("addRenameFolderTip", "Переименовать папку"));
    const rootAddBtn = document.getElementById("vfileRootAddFolderBtn");
    if (rootAddBtn) rootAddBtn.setAttribute("data-storm-tip", tr("addSubfolderTip", "Создать подпапку"));
    const rootRowEl = document.getElementById("vfileRootRow");
    if (rootRowEl) rootRowEl.setAttribute("data-storm-tip", tr("addDropToRootTip", "Перетащите сюда для переноса в корень"));
    const vpEl = document.getElementById("vfileViewport");
    if (vpEl) vpEl.dataset.dropRootTip = tr("addDropToRootTip", "Перетащите сюда для переноса в корень");
    syncAllDropdowns();
    if (addTagPicker) addTagPicker.refresh();
    if (editTagPicker) editTagPicker.refresh();
    if (setDefaultTagPicker) setDefaultTagPicker.refresh();
    updateAddModalTitle();
    updateAddMultiSelBar();
    updateAddSelectedStats();
    updateAddRomSavingsBadge();
    renderVirtualFiles();
    updateLanSecurityBadge();
    const snapModal = document.getElementById("taskSnapshotModal");
    if (snapModal && !snapModal.classList.contains("hidden")) {
      renderSnapshotExportSummary();
      if (currentSnapPreview) {
        renderSnapshotPreview(currentSnapPreview);
      }
    }
  }

  function updateSettingsPatch(patch) {
    if (!appState || !appState.settings) return;
    const prevLang = appState.settings.language;
    const merged = Object.assign({}, appState.settings, patch);
    appState.settings = merged;
    applyAppearance(merged);
    if (patch && patch.language !== undefined && patch.language !== prevLang) {
      translateStaticUi(true);
      const sm = document.getElementById("settingsModal");
      if (sm && !sm.classList.contains("hidden")) {
        renderSettingsModal();
      }
    }
    if (patch) {
      if (patch.theme !== undefined) {
        const curT = normalizeThemeId(merged.theme || "midnight");
        document.querySelectorAll("#themeChips [data-set-theme]").forEach((b) => {
          b.classList.toggle("active", b.getAttribute("data-set-theme") === curT);
        });
      }
      if (patch.accent !== undefined) {
        const curA = String(merged.accent || "").toUpperCase();
        document.querySelectorAll("#accentDots [data-set-accent]").forEach((b) => {
          b.classList.toggle("active", String(b.getAttribute("data-set-accent") || "").toUpperCase() === curA);
        });
      }
      if (patch.font !== undefined) {
        const curF = normalizeFontId(merged.font);
        document.querySelectorAll("#fontPills [data-set-font]").forEach((b) => {
          b.classList.toggle("active", b.getAttribute("data-set-font") === curF);
        });
      }
      if (patch.nav_structure !== undefined) {
        const curS = normalizeNavStructure(merged.nav_structure);
        document.querySelectorAll("#navStructureGrid [data-set-nav-struct]").forEach((b) => {
          b.classList.toggle("active", b.getAttribute("data-set-nav-struct") === curS);
        });
      }
      if (patch.icon_pack !== undefined) {
        const curP = normalizeIconPack(merged.icon_pack);
        document.querySelectorAll("#iconPackGrid [data-set-icon-pack]").forEach((b) => {
          b.classList.toggle("active", b.getAttribute("data-set-icon-pack") === curP);
        });
      }
      if (patch.layout_view !== undefined) {
        const curV = normalizeLayoutView(merged.layout_view);
        document.querySelectorAll("#layoutViewGrid [data-set-layout-view]").forEach((b) => {
          b.classList.toggle("active", b.getAttribute("data-set-layout-view") === curV);
        });
      }
    }
    sendIpc("update_settings", merged);
    renderAll();
  }

  // =========================================================================
  // Rendering: Titlebar, Sidebar, KPIs, Charts, Torrent List/Table
  // =========================================================================

  function renderRuntimeBadges() {
    const bar = document.getElementById("runtimeBadgesBar");
    if (!bar || !appState) return;
    const pills = [];
    if (appState.game_mode_active) {
      const reason = appState.game_mode_reason ? ` (${appState.game_mode_reason})` : "";
      pills.push({
        cls: "runtime-pill is-game",
        tab: "automation",
        label: tr("runtimeGameMode", "Игровой режим"),
        title: `${tr("runtimeGameMode", "Игровой режим")}${reason}`
      });
    }
    if (appState.vpn_kill_switch_active) {
      pills.push({
        cls: "runtime-pill is-vpn-alert",
        tab: "network",
        label: tr("runtimeVpnAlert", "VPN Kill Switch"),
        title: tr("runtimeVpnAlert", "VPN Kill Switch")
      });
    }
    if (appState.disk_guard_triggered) {
      pills.push({
        cls: "runtime-pill is-disk-alert",
        tab: "automation",
        label: tr("runtimeDiskAlert", "Мало места на диске"),
        title: tr("runtimeDiskAlert", "Мало места на диске")
      });
    }
    const smode = String(appState.schedule_mode || "normal").toLowerCase();
    if (smode && smode !== "normal") {
      const sLabel = smode === "alt"
        ? tr("runtimeScheduleAlt", "Тихий лимит")
        : smode === "paused"
          ? tr("runtimeSchedulePaused", "Пауза")
          : smode === "turbo"
            ? tr("runtimeScheduleTurbo", "Турбо")
            : smode;
      pills.push({
        cls: `runtime-pill is-schedule is-${smode}`,
        tab: "automation",
        label: sLabel,
        title: `${tr("schedGridTitle", "Планировщик скорости 7x24")}: ${sLabel}`
      });
    }
    const sig = `${currentLang()}|${pills.map((p) => `${p.cls}:${p.label}:${p.title}`).join("|")}`;
    if (sig === lastRuntimeBadgesKey) return;
    lastRuntimeBadgesKey = sig;
    setSafeHtml(bar, pills
      .map((p) => `<button class="${escapeHtml(p.cls)}" data-runtime-tab="${escapeHtml(p.tab)}" type="button" data-storm-tip="${escapeHtml(p.title)}">${escapeHtml(p.label)}</button>`)
      .join(""));
  }

  function renderHeaderAndKpis() {
    if (!appState) return;
    const ver = String(appState.version || "3.2.8").replace(/^[vV]/, "");
    const titleTextEl = document.getElementById("titleText");
    if (titleTextEl) titleTextEl.textContent = "STORM TORRENT";

    renderRuntimeBadges();

    const miniBtn = document.getElementById("btnToggleMiniWidget");
    if (miniBtn) {
      miniBtn.classList.toggle("active", !!appState.floating_widget_visible);
    }

    const dl = appState.total_dl_bps || 0;
    const ul = appState.total_up_bps || 0;
    const dht = appState.dht_nodes || 0;
    const statsEl = document.getElementById("titleLiveStats");
    if (statsEl) {
      let dlSpan = statsEl.querySelector(".title-stat-dl");
      let ulSpan = statsEl.querySelector(".title-stat-ul");
      let dhtSpan = statsEl.querySelector(".title-stat-dht");
      if (!dlSpan || !ulSpan || !dhtSpan) {
        setSafeHtml(statsEl, '<span class="title-stat-dl"></span>' +
          '<span class="title-stat-ul"></span>' +
          '<span class="title-stat-dht"></span>');
        dlSpan = statsEl.querySelector(".title-stat-dl");
        ulSpan = statsEl.querySelector(".title-stat-ul");
        dhtSpan = statsEl.querySelector(".title-stat-dht");
      }
      const nextDlTxt = `↓ ${formatSpeed(dl)}`;
      const nextUlTxt = `↑ ${formatSpeed(ul)}`;
      const nextDhtTxt = `DHT ${dht}`;
      if (dlSpan.textContent !== nextDlTxt) dlSpan.textContent = nextDlTxt;
      if (ulSpan.textContent !== nextUlTxt) ulSpan.textContent = nextUlTxt;
      if (dhtSpan.textContent !== nextDhtTxt) dhtSpan.textContent = nextDhtTxt;
    }

    if (appState.app_icon_data_uri) cachedAppIconUri = appState.app_icon_data_uri;
    const iconSrc = cachedAppIconUri || "/icon.png";
    const tIcon = document.getElementById("titleIcon");
    const bIcon = document.getElementById("bodyIcon");
    if (tIcon && cachedAppIconUri && tIcon.getAttribute("src") !== iconSrc) {
      tIcon.src = iconSrc;
    }
    if (bIcon && cachedAppIconUri && bIcon.getAttribute("src") !== iconSrc) {
      bIcon.src = iconSrc;
    }

    const upd = appState.update_info;
    const updPill = document.getElementById("btnUpdatePill");
    if (updPill) {
      const latestClean = upd && upd.latest_version ? String(upd.latest_version).replace(/^[vV]/, "") : "";
      if (upd && upd.update_available && latestClean) {
        updPill.classList.remove("hidden");
        document.getElementById("updatePillText").textContent =
          `${trEx("update_available")}: ${latestClean}`;
      } else {
        updPill.classList.add("hidden");
      }
    }

    const altOn = !!(appState.settings && appState.settings.alt_speed_enabled);
    const altBtn = document.getElementById("btnTitleAltSpeed");
    if (altBtn) {
      altBtn.classList.toggle("active", altOn);
      altBtn.setAttribute("data-storm-tip", altOn ? tr("alt_speed_on") : tr("alt_speed_off"));
    }

    const torrents = appState.torrents || [];
    let activeCount = 0;
    let peersSum = 0;
    for (let i = 0; i < torrents.length; i += 1) {
      if (torrents[i].dl_speed_bps > 0 || torrents[i].up_speed_bps > 0) activeCount += 1;
      peersSum += (torrents[i].peers_connected || 0) + (torrents[i].seeds_connected || 0);
    }

    document.getElementById("kpiDlSpeed").textContent = formatSpeed(dl);
    document.getElementById("kpiUlSpeed").textContent = formatSpeed(ul);
    const kpiCardDl = document.getElementById("kpiCardDl");
    const kpiCardUl = document.getElementById("kpiCardUl");
    if (kpiCardDl) kpiCardDl.classList.toggle("is-transferring", dl > 0);
    if (kpiCardUl) kpiCardUl.classList.toggle("is-transferring", ul > 0);

    const s = appState.settings || {};
    const effDlLim = s.alt_speed_enabled ? s.alt_dl_limit_kib : s.dl_limit_kib;
    const effUlLim = s.alt_speed_enabled ? s.alt_up_limit_kib : s.up_limit_kib;
    const dlLimitStr = `${effDlLim} ${tr("unit_kbps")}`;
    const ulLimitStr = `${effUlLim} ${tr("unit_kbps")}`;
    document.getElementById("kpiDlSub").textContent = effDlLim > 0
      ? tr("kpiLimitValue").replace("{val}", dlLimitStr).replace("{limit}", dlLimitStr).replace("{value}", dlLimitStr)
      : tr("kpiLimitUnlimited");
    document.getElementById("kpiUlSub").textContent = effUlLim > 0
      ? tr("kpiLimitValue").replace("{val}", ulLimitStr).replace("{limit}", ulLimitStr).replace("{value}", ulLimitStr)
      : tr("kpiLimitUnlimited");

    document.getElementById("kpiActiveTorrents").textContent = `${activeCount} / ${torrents.length}`;
    const peersTpl = tr("kpiPeersLabel");
    document.getElementById("kpiPeersSub").textContent = (peersTpl.includes("{n}") || peersTpl.includes("{count}"))
      ? peersTpl.replace("{n}", String(peersSum)).replace("{count}", String(peersSum))
      : `${peersTpl}: ${peersSum}`;

    const sesDl = appState.session_downloaded_bytes || 0;
    const sesUl = appState.session_uploaded_bytes || 0;
    const sesRatio = sesDl > 0 ? (sesUl / sesDl).toFixed(2) : "0.00";
    document.getElementById("kpiSessionTraffic").textContent = `${formatBytes(sesDl)} / ${formatBytes(sesUl)}`;
    const ratioTpl = tr("kpiRatioLabel");
    document.getElementById("kpiSessionRatio").textContent = (ratioTpl.includes("{val}") || ratioTpl.includes("{ratio}"))
      ? ratioTpl.replace("{val}", sesRatio).replace("{ratio}", sesRatio)
      : `${ratioTpl}: ${sesRatio}`;

    document.getElementById("chartDlLive").textContent = formatSpeed(dl);
    document.getElementById("chartUlLive").textContent = formatSpeed(ul);
    updateSpeedLedMeter(dl, ul);

    const cDl = document.getElementById("compactDlSpeed");
    const cUl = document.getElementById("compactUlSpeed");
    const cAct = document.getElementById("compactActiveCount");
    if (cDl) cDl.textContent = formatSpeed(dl);
    if (cUl) cUl.textContent = formatSpeed(ul);
    if (cAct) cAct.textContent = `${activeCount} / ${torrents.length}`;

    // Graph visibility & collapse
    const showGraph = s.show_speed_graph !== false;
    const chartCard = document.getElementById("speedChartCard");
    chartCard.classList.toggle("hidden", !showGraph);
    document.getElementById("btnToggleGraph").classList.toggle("active", showGraph);
    syncSpeedProfileButtons(s);
    if (showGraph && !chartCard.classList.contains("collapsed")) {
      const sh = appState.speed_history || [];
      const lastPt = sh.length ? sh[sh.length - 1] : null;
      const scCanvas = document.getElementById("speedChart");
      const scFp = `${sh.length}|${lastPt ? `${lastPt.dl_bps}:${lastPt.up_bps}:${lastPt.timestamp || ""}` : ""}|${scCanvas ? scCanvas.clientWidth : 0}x${scCanvas ? scCanvas.clientHeight : 0}`;
      if (scFp !== _lastSpeedChartFp) {
        _lastSpeedChartFp = scFp;
        drawSplineChart(scCanvas, sh, "#38bdf8", "#10b981");
      }
    }
  }

  function getMergedCategories() {
    const rawCats = (appState && Array.isArray(appState.categories)) ? appState.categories : [];
    const torrents = (appState && Array.isArray(appState.torrents)) ? appState.torrents : [];
    const byLower = new Map();
    for (let i = 0; i < rawCats.length; i += 1) {
      const c = rawCats[i];
      if (!c || !c.name) continue;
      const name = String(c.name).trim();
      if (!name) continue;
      byLower.set(name.toLowerCase(), { name, save_path: c.save_path || "" });
    }
    for (let i = 0; i < torrents.length; i += 1) {
      const t = torrents[i];
      const cat = String((t && t.category) || "").trim();
      if (!cat) continue;
      const key = cat.toLowerCase();
      if (!byLower.has(key)) {
        byLower.set(key, { name: cat, save_path: t.save_path || "" });
      }
    }
    return Array.from(byLower.values()).sort((a, b) => a.name.localeCompare(b.name));
  }

  function getExcludeFlagValues() {
    const read = (id) => {
      const el = document.getElementById(id);
      return el ? !!el.checked : true;
    };
    return {
      excludeBeta: read("chkRomHideBeta"),
      excludeProto: read("chkRomHideProto"),
      excludeDemo: read("chkRomHideDemo"),
      excludeSample: read("chkRomHideSample"),
      excludeUnl: read("chkRomHideUnl"),
      excludePirate: read("chkRomHidePirate"),
      excludeBios: read("chkRomHideBios")
    };
  }

  function resetAll7ExcludeFlags(checked) {
    const val = checked !== false;
    [
      "chkRomHideBeta",
      "chkRomHideProto",
      "chkRomHideDemo",
      "chkRomHideSample",
      "chkRomHideUnl",
      "chkRomHidePirate",
      "chkRomHideBios"
    ].forEach((id) => {
      const el = document.getElementById(id);
      if (el) el.checked = val;
    });
  }

  function closeColumnPickerPopover() {
    const pop = document.getElementById("colPickerPopover");
    if (!pop) return;
    closeCenteredPopupElement(pop);
    pop.classList.add("hidden");
    pop.classList.remove("is-custom-positioned");
    pop.style.left = "";
    pop.style.top = "";
    pop.style.transform = "";
    requestAnimationFrame(() => syncWinMaxSnapRect(true));
  }

  function positionColPickerPopover() {
    const pop = document.getElementById("colPickerPopover");
    if (!pop) return;
    pop.classList.remove("is-custom-positioned");
    pop.style.left = "";
    pop.style.top = "";
    pop.style.transform = "";
    openCenteredPopupElement(pop, tr("colPickerTitle", "Настройка столбцов таблицы"), () => {
      pop.classList.add("hidden");
      pop.classList.remove("is-custom-positioned");
      pop.style.left = "";
      pop.style.top = "";
      pop.style.transform = "";
      requestAnimationFrame(() => syncWinMaxSnapRect(true));
    }, true);
    restoreModalSize("colPickerPopover", pop);
    ensureModalResizeHandles(pop, "colPickerPopover");
    requestAnimationFrame(() => {
      clampModalCardToViewport(pop);
      syncWinMaxSnapRect(true);
    });
  }

  function closeInlineCategoryPopover() {
    if (inlineCatPopoverEl) {
      inlineCatPopoverEl.remove();
      inlineCatPopoverEl = null;
    }
  }

  function openInlineCategoryPopover(hash, anchorEl) {
    closeInlineCategoryPopover();
    closeContextMenu();
    closeColumnPickerPopover();
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (!t || !anchorEl) return;
    const cats = getMergedCategories();
    const curCat = String(t.category || "");
    const targetHashes = selectedHashes.has(hash) && selectedHashes.size > 1 ? Array.from(selectedHashes) : [hash];

    const pop = document.createElement("div");
    pop.className = "inline-cat-popover";
    pop.setAttribute("role", "menu");
    const items = [
      `<button type="button" class="inline-cat-item ${!curCat ? "active" : ""}" data-cat-pick="">${escapeHtml(tr("noCategory", "Без категории"))}</button>`
    ];
    for (let i = 0; i < cats.length; i += 1) {
      const name = cats[i].name;
      const act = curCat.toLowerCase() === name.toLowerCase();
      items.push(`<button type="button" class="inline-cat-item ${act ? "active" : ""}" data-cat-pick="${escapeHtml(name)}">${escapeHtml(name)}</button>`);
    }
    items.push(`<button type="button" class="inline-cat-item inline-cat-create" data-cat-create="1">${escapeHtml(tr("createCategoryShort", "+ Создать категорию"))}</button>`);
    setSafeHtml(pop, items.join(""));

    document.body.appendChild(pop);
    inlineCatPopoverEl = pop;

    const rect = anchorEl.getBoundingClientRect();
    const popW = Math.max(168, pop.offsetWidth || 180);
    const popH = Math.min(pop.offsetHeight || 220, window.innerHeight - 16);
    const left = Math.max(8, Math.min(window.innerWidth - popW - 8, rect.left));
    let top = rect.bottom + 4;
    if (top + popH > window.innerHeight - 8 && rect.top - popH - 4 >= 8) {
      top = rect.top - popH - 4;
    }
    pop.style.left = `${Math.round(left)}px`;
    pop.style.top = `${Math.round(top)}px`;

    pop.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const createBtn = ev.target.closest("[data-cat-create]");
      if (createBtn) {
        closeInlineCategoryPopover();
        document.getElementById("catOldName").value = "";
        document.getElementById("lblCategoryModalTitle").textContent = trEx("create_category");
        document.getElementById("catNameInput").value = "";
        document.getElementById("catPathInput").value = (appState && appState.settings && appState.settings.download_dir) || "";
        openModal("categoryModal");
        document.getElementById("catNameInput").focus();
        return;
      }
      const pickBtn = ev.target.closest("[data-cat-pick]");
      if (!pickBtn) return;
      const nextCat = pickBtn.getAttribute("data-cat-pick") || "";
      closeInlineCategoryPopover();
      sendIpc("set_category", { hashes: targetHashes, category: nextCat });
    });
  }

  function startInlineTorrentRename(hostEl, hash) {
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (!t || !hostEl) return;
    if (hostEl.querySelector(".inline-rename-input")) return;
    inlineRenamingHash = hash;
    const origName = String(t.name || "");
    const inp = document.createElement("input");
    inp.type = "text";
    inp.className = "inline-rename-input";
    inp.value = origName;

    let finished = false;
    const cleanup = (commit) => {
      if (finished) return;
      finished = true;
      inlineRenamingHash = null;
      const nextVal = inp.value.trim();
      hostEl.textContent = (commit && nextVal) ? nextVal : origName;
      hostEl.setAttribute("data-storm-tip", (commit && nextVal) ? nextVal : origName);
      if (commit && nextVal && nextVal !== origName) {
        sendIpc("rename_torrent", { hash, name: nextVal });
      }
    };

    hostEl.textContent = "";
    hostEl.appendChild(inp);
    inp.focus();
    inp.select();

    inp.addEventListener("click", (ev) => ev.stopPropagation());
    inp.addEventListener("dblclick", (ev) => ev.stopPropagation());
    inp.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") {
        ev.preventDefault();
        ev.stopPropagation();
        cleanup(true);
      } else if (ev.key === "Escape") {
        ev.preventDefault();
        ev.stopPropagation();
        cleanup(false);
      }
    });
    inp.addEventListener("blur", () => cleanup(true));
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
    document.querySelectorAll("#hypHorizNav [data-horiz-badge]").forEach((b) => {
      const fk = b.getAttribute("data-horiz-badge");
      if (fk && counts[fk] !== undefined) b.textContent = String(counts[fk]);
    });

    document.querySelectorAll("#statusFilterNav .nav-pill, #hypHorizNav .nav-pill").forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-filter") === activeFilter);
    });

    // Categories (fingerprinted to avoid redundant innerHTML rebuilds)
    const cats = getMergedCategories();
    const catNamesLower = new Set(cats.map((c) => c.name.toLowerCase()));
    const catEl = document.getElementById("sidebarCategories");
    const catsKey = `${currentLang()}|${activeCategory}|${cats.map((c) => `${c.name}:${catCounts[c.name] || 0}:${c.save_path || ""}`).join("\u001f")}`;
    if (catsKey !== lastSidebarCatsKey) {
      lastSidebarCatsKey = catsKey;
      if (cats.length === 0) {
        setSafeHtml(catEl, `<div class="card-sub" style="padding:2px 6px;">${escapeHtml(trEx("no_categories"))}</div>`);
      } else {
        setSafeHtml(catEl, cats
          .map((c) => {
            const isAct = activeCategory === c.name;
            const cnt = catCounts[c.name] || 0;
            return `
              <div class="cat-item-wrap">
                <button class="nav-pill ${isAct ? "active" : ""}" data-select-cat="${escapeHtml(c.name)}" type="button" data-storm-tip="${escapeHtml(c.save_path || "")}">
                  ${renderMonolithIcon("folder", 18)}
                  <span class="cat-item-name">${escapeHtml(c.name)}</span>
                  <span class="nav-badge">${cnt}</span>
                </button>
                <div class="cat-item-actions">
                  <button class="btn-icon-sm" data-edit-cat="${escapeHtml(c.name)}" type="button" data-storm-tip="${escapeHtml(tr("edit_category"))}">
                    ${renderMonolithIcon("edit", 14)}
                  </button>
                  <button class="btn-icon-sm danger" data-delete-cat="${escapeHtml(c.name)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}">
                    ${renderMonolithIcon("close", 14)}
                  </button>
                </div>
              </div>`;
          })
          .join(""));
      }
    }

    // Tags (filter out exact-category duplicates, fingerprinted)
    const allTags = Array.from(new Set([...(appState.tags || []), ...Object.keys(tagCounts)]))
      .filter((tag) => tag && !catNamesLower.has(String(tag).trim().toLowerCase()))
      .sort();
    const tagEl = document.getElementById("sidebarTags");
    const tagsKey = `${currentLang()}|${activeTag}|${allTags.map((tg) => `${tg}:${tagCounts[tg] || 0}`).join("\u001f")}`;
    if (tagsKey !== lastSidebarTagsKey) {
      lastSidebarTagsKey = tagsKey;
      if (allTags.length === 0) {
        setSafeHtml(tagEl, `<div class="card-sub" style="padding:2px 6px;">${escapeHtml(trEx("no_tags"))}</div>`);
      } else {
        setSafeHtml(tagEl, allTags
          .map((tag) => {
            const isAct = activeTag === tag;
            const cnt = tagCounts[tag] || 0;
            return `
              <div class="sidebar-tag-chip ${isAct ? "active" : ""}" data-select-tag="${escapeHtml(tag)}" role="button" tabindex="0">
                <span>${escapeHtml(tag)} (${cnt})</span>
                <button class="sidebar-tag-del" data-delete-tag="${escapeHtml(tag)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}" aria-label="${escapeHtml(tr("btn_delete"))}">${renderMonolithIcon("close", 12)}</button>
              </div>`;
          })
          .join(""));
      }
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
    const diskIoEl = document.getElementById("sideDiskIo");
    if (diskIoEl) {
      const nextIo = `R: ${formatSpeed(appState.disk_read_bps || 0)} / W: ${formatSpeed(appState.disk_write_bps || 0)}`;
      if (diskIoEl.textContent !== nextIo) diskIoEl.textContent = nextIo;
    }

    const minerva = appState.minerva || {};
    document.getElementById("sidebarMinervaDot").classList.toggle("online", !!minerva.connected);
    document.getElementById("sidebarMinervaState").textContent = minerva.connected
      ? tr("minerva_status_online")
      : tr("minerva_status_offline");
  }

  let cachedBulkBarEl = null;
  let cachedBulkTextEl = null;
  let cachedToolbarEls = null;

  function renderBulkSelectionBar() {
    if (!cachedBulkBarEl) {
      cachedBulkBarEl = document.getElementById("bulkSelectionBar");
      cachedBulkTextEl = document.getElementById("bulkSelectedText");
    }
    if (!cachedBulkBarEl) return;
    if (selectedHashes.size > 1) {
      cachedBulkBarEl.classList.remove("hidden");
      if (cachedBulkTextEl) {
        const nextTxt = `${tr("multi_selected_count")}: ${formatNumber(selectedHashes.size)}`;
        if (cachedBulkTextEl.textContent !== nextTxt) cachedBulkTextEl.textContent = nextTxt;
      }
    } else {
      cachedBulkBarEl.classList.add("hidden");
    }
  }

  function renderToolbarState() {
    const s = (appState && appState.settings) || {};
    if (!cachedToolbarEls) {
      cachedToolbarEls = {
        sortSel: document.getElementById("sortSelect"),
        sortDirSvg: document.getElementById("sortDirIcon"),
        btnViewCards: document.getElementById("btnViewCards"),
        btnViewTable: document.getElementById("btnViewTable"),
        colWrap: document.getElementById("tableColumnsWrap"),
        btnStart: document.getElementById("btnToolbarStart"),
        btnPause: document.getElementById("btnToolbarPause"),
        btnForceStart: document.getElementById("btnToolbarForceStart"),
        btnRecheck: document.getElementById("btnToolbarRecheck"),
        btnDelete: document.getElementById("btnToolbarDelete")
      };
    }
    const els = cachedToolbarEls;
    const sortSel = els.sortSel;
    if (sortSel && sortSel.value !== (s.sort_by || "added")) {
      sortSel.value = s.sort_by || "added";
      const sortCtrl = dropdownRegistry.get(sortSel);
      if (sortCtrl) sortCtrl.sync();
    }
    if (els.sortDirSvg) {
      const nextTransform = s.sort_desc === false ? "rotate(180deg)" : "rotate(0deg)";
      if (els.sortDirSvg.style.transform !== nextTransform) els.sortDirSvg.style.transform = nextTransform;
    }

    const activeSortBy = s.sort_by || "added";
    const activeSortDesc = s.sort_desc !== false;
    for (let i = 0; i < cachedTableSortableThs.length; i += 1) {
      const th = cachedTableSortableThs[i];
      const col = th.getAttribute("data-sort") || th.getAttribute("data-col-sort") || "";
      const isSorted = col === activeSortBy || (col === "added" && activeSortBy === "added_on") || (col === "up_speed" && activeSortBy === "ul_speed");
      th.classList.toggle("is-sorted", isSorted);
      const arrow = th._sortArrowEl || th.querySelector(".sort-arrow");
      if (arrow) {
        th._sortArrowEl = arrow;
        const nextArrow = isSorted ? (activeSortDesc ? " ↓" : " ↑") : "";
        if (arrow.textContent !== nextArrow) arrow.textContent = nextArrow;
      }
    }

    const mode = s.view_mode || "cards";
    if (els.btnViewCards) els.btnViewCards.classList.toggle("active", mode === "cards");
    if (els.btnViewTable) els.btnViewTable.classList.toggle("active", mode === "table");
    if (els.colWrap) els.colWrap.classList.toggle("hidden", mode !== "table");

    const hasAny = ((appState && Array.isArray(appState.torrents)) ? appState.torrents.length : lastFilteredTorrents.length) > 0;
    const hasSel = selectedHashes.size > 0;
    if (els.btnStart) els.btnStart.disabled = !hasAny;
    if (els.btnPause) els.btnPause.disabled = !hasAny;
    if (els.btnForceStart) {
      els.btnForceStart.disabled = !hasAny;
      els.btnForceStart.classList.toggle("active", hasAny && cachedAllForceStart);
    }
    if (els.btnRecheck) els.btnRecheck.disabled = !hasAny;
    if (els.btnDelete) els.btnDelete.disabled = !hasSel;
    renderBulkSelectionBar();
  }

  function syncSelectionUiFast() {
    const prevMulti = prevSelectedSnapshot.size > 1;
    const nextMulti = selectedHashes.size > 1;

    prevSelectedSnapshot.forEach((h) => {
      if (!selectedHashes.has(h)) {
        const el = rowDomByHash.get(h);
        if (el) el.classList.remove("selected", "multi-selected");
      }
    });

    selectedHashes.forEach((h) => {
      if (!prevSelectedSnapshot.has(h)) {
        const el = rowDomByHash.get(h);
        if (el) {
          el.classList.add("selected");
          if (nextMulti) el.classList.add("multi-selected");
        }
      }
    });

    if (prevMulti !== nextMulti) {
      rowDomByHash.forEach((el, h) => {
        if (selectedHashes.has(h)) {
          el.classList.toggle("multi-selected", nextMulti);
        }
      });
    }

    prevSelectedSnapshot = new Set(selectedHashes);
    renderToolbarState();
  }

  function getIconPlaySvg() { return renderMonolithIcon("play", 16); }
  function getIconPauseSvg() { return renderMonolithIcon("pause", 16); }

  function buildTorrentTagsHtml(t) {
    const catHtml = t.category ? `<span class="mini-chip">${escapeHtml(t.category)}</span>` : "";
    const tagsHtml = (t.tags || [])
      .slice(0, 4)
      .map((tag) => `<span class="mini-chip">${escapeHtml(tag)}</span>`)
      .join("");
    return `${catHtml}${tagsHtml}`;
  }

  function getEffectiveTableColumns() {
    const saved = (appState && appState.settings && Array.isArray(appState.settings.table_columns))
      ? appState.settings.table_columns
      : [];
    const byId = new Map();
    for (let i = 0; i < saved.length; i += 1) {
      const c = saved[i];
      if (c && TABLE_COLUMNS_META[c.id]) {
        byId.set(c.id, {
          id: c.id,
          visible: c.visible !== false,
          width: Math.max(56, Math.min(640, Number(c.width) || 110))
        });
      }
    }
    const merged = [];
    for (let i = 0; i < DEFAULT_TABLE_COLUMNS.length; i += 1) {
      const def = DEFAULT_TABLE_COLUMNS[i];
      merged.push(byId.get(def.id) || Object.assign({}, def));
    }
    if (!merged.some((c) => c.visible)) {
      merged[0].visible = true;
    }
    return merged;
  }

  function renderColumnPicker() {
    const listEl = document.getElementById("colPickerList");
    if (!listEl) return;
    const cols = getEffectiveTableColumns();
    setSafeHtml(listEl, cols
      .map((c) => {
        const meta = TABLE_COLUMNS_META[c.id];
        const lbl = tr(meta.labelKey, c.id);
        return `
          <label class="col-picker-item">
            <input class="storm-checkbox" type="checkbox" data-col-toggle="${escapeHtml(c.id)}" ${c.visible ? "checked" : ""}/>
            <span>${escapeHtml(lbl)}</span>
          </label>`;
      })
      .join(""));
  }

  function renderTableHeaderIfNeeded(visibleCols) {
    const thead = document.getElementById("torrentTableHead");
    const tableEl = document.getElementById("torrentTable");
    const colgroupEl = document.getElementById("torrentTableColGroup");
    if (!thead) return;
    const lang = currentLang();
    const s = (appState && appState.settings) || {};
    const activeSortBy = s.sort_by || "added";
    const activeSortDesc = s.sort_desc !== false;
    const actionsW = getSavedActionsColWidth();
    const key = `${lang}|${visibleCols.map((c) => `${c.id}:${c.width}`).join(",")}|actions:${actionsW}`;

    if (key !== lastTableColsKey && !tableColResizing) {
      lastTableColsKey = key;
      const totalW = visibleCols.reduce((sum, c) => sum + (Number(c.width) || 100), 0) + actionsW;
      if (colgroupEl) {
        setSafeHtml(colgroupEl, visibleCols.map((c) => `<col data-col-id="${escapeHtml(c.id)}" style="width:${c.width}px;"/>`).join("")
          + `<col data-col-id="actions" style="width:${actionsW}px;"/>`);
      }
      if (tableEl) {
        tableEl.style.width = `${totalW}px`;
      }
      const resizerTip = escapeHtml(trEx("tip_resize_col", "Перетащите для изменения ширины (двойной клик - автоподбор)"));
      const thHtml = visibleCols
        .map((c) => {
          const meta = TABLE_COLUMNS_META[c.id];
          const lbl = tr(meta.labelKey, c.id);
          return `
            <th class="sortable" data-col-id="${escapeHtml(c.id)}" data-sort="${escapeHtml(meta.sortKey)}" data-col-sort="${escapeHtml(meta.sortKey)}" style="width:${c.width}px;min-width:48px;">
              <span>${escapeHtml(lbl)}</span><span class="sort-arrow" aria-hidden="true"></span>
              <span class="col-resizer" data-col-resize="${escapeHtml(c.id)}" data-storm-tip="${resizerTip}"></span>
            </th>`;
        })
        .join("");
      setSafeHtml(thead, `<tr>${thHtml}<th data-col-id="actions" style="width:${actionsW}px;min-width:64px;"><span>${escapeHtml(tr("col_actions", "Действия"))}</span><span class="col-resizer" data-col-resize="actions" data-storm-tip="${resizerTip}"></span></th></tr>`);
      cachedTableSortableThs = Array.from(thead.querySelectorAll("th.sortable"));
    }

    for (let i = 0; i < cachedTableSortableThs.length; i += 1) {
      const th = cachedTableSortableThs[i];
      const col = th.getAttribute("data-sort") || th.getAttribute("data-col-sort") || "";
      const isSorted = col === activeSortBy || (col === "added" && activeSortBy === "added_on") || (col === "up_speed" && activeSortBy === "ul_speed");
      th.classList.toggle("is-sorted", isSorted);
      const arrow = th._sortArrowEl || th.querySelector(".sort-arrow");
      if (arrow) {
        th._sortArrowEl = arrow;
        const nextArrow = isSorted ? (activeSortDesc ? " ↓" : " ↑") : "";
        if (arrow.textContent !== nextArrow) arrow.textContent = nextArrow;
      }
    }
  }

  function formatTableSizeCell(t) {
    if (isTorrentChecking(t)) {
      return `${formatBytes(t.downloaded_bytes)} / ${formatBytes(t.size_bytes)}`;
    }
    return formatBytes(t.size_bytes);
  }

  function cardInnerHtml(t) {
    const badge = getTorrentStateBadge(t);
    const bucket = badge.bucket;
    const pct = Math.min(100, Math.max(0, (t.progress || 0) * 100));
    const paused = isTorrentPaused(t);
    const activeProg = isActiveProgressState(t);

    return `
      <div class="torrent-card-top">
        <div class="torrent-title-group">
          <div class="torrent-icon">
            ${renderMonolithIcon("torrent", 22)}
          </div>
          <div class="torrent-name-wrap">
            <div class="torrent-name" data-field="name" data-storm-tip="${escapeHtml(t.name)}">${escapeHtml(t.name)}</div>
            <div class="torrent-subline">
              <span data-field="size">${escapeHtml(formatBytes(t.downloaded_bytes))} / ${escapeHtml(formatBytes(t.size_bytes))}</span>
              <span class="torrent-tags-inline" data-field="tags">${buildTorrentTagsHtml(t)}</span>
            </div>
          </div>
        </div>
        <div class="torrent-actions">
          <span class="${badge.cls}" data-field="state">${escapeHtml(badge.label)}</span>
          ${!isTorrentTrulyCompleted(t) ? `<button class="btn-icon-sm btn-reseed-action${(t.seeds_connected || 0) === 0 ? " is-needed" : ""}" data-card-act="reseed" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(tr("reseed_tip", "Подать сигнал трекерам/DHT и отправить письмо автору"))}">${renderMonolithIcon("bell", 16)}</button>` : ""}
          <button class="btn-icon-sm" data-field="toggle-btn" data-card-act="${paused ? "resume" : "pause"}" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(paused ? tr("resume_torrent") : tr("pause_torrent"))}">
            ${paused ? getIconPlaySvg() : getIconPauseSvg()}
          </button>
          <button class="btn-icon-sm" data-card-act="open_folder" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(tr("open_folder"))}">
            ${renderMonolithIcon("folder_open", 16)}
          </button>
          <button class="btn-icon-sm danger" data-card-act="delete" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(tr("remove_torrent"))}">
            ${renderMonolithIcon("trash", 16)}
          </button>
        </div>
      </div>

      <div class="torrent-progress-row">
        <div class="torrent-progress-track">
          <div class="torrent-progress-fill progress-fill ${bucket}${activeProg ? " is-active" : ""}" data-field="progress-fill" style="transform:scaleX(${progressRatio(pct)});"></div>
        </div>
        <span class="torrent-pct-label" data-field="progress-pct">${formatTorrentPctValue(t).toFixed(1)}%</span>
      </div>

      <div class="torrent-meta-grid">
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_download_speed"))}</span>
          <span class="torrent-meta-val" data-field="dl">${escapeHtml(formatSpeed(t.dl_speed_bps))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_upload_speed"))}</span>
          <span class="torrent-meta-val" data-field="ul">${escapeHtml(formatSpeed(t.up_speed_bps))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_eta"))}</span>
          <span class="torrent-meta-val" data-field="eta">${escapeHtml(formatTorrentEtaCell(t))}</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_peers"))}</span>
          <span class="torrent-meta-val" data-field="peers">${t.peers_connected || 0} (${t.peers_total || 0}) / ${t.seeds_connected || 0} (${t.seeds_total || 0})</span>
        </div>
        <div class="torrent-meta-item">
          <span class="torrent-meta-lbl">${escapeHtml(tr("meta_ratio"))}</span>
          <span class="torrent-meta-val" data-field="ratio">${(t.ratio || 0).toFixed(2)}</span>
        </div>
      </div>`;
  }

  function setTextIfChanged(el, value) {
    if (el && el.textContent !== value) el.textContent = value;
  }

  function getCardRefs(cardEl) {
    let refs = cardRefsMap.get(cardEl);
    if (!refs) {
      refs = {
        name: cardEl.querySelector('[data-field="name"]'),
        size: cardEl.querySelector('[data-field="size"]'),
        tags: cardEl.querySelector('[data-field="tags"]'),
        state: cardEl.querySelector('[data-field="state"]'),
        toggleBtn: cardEl.querySelector('[data-field="toggle-btn"]'),
        fill: cardEl.querySelector('[data-field="progress-fill"]'),
        pct: cardEl.querySelector('[data-field="progress-pct"]'),
        dl: cardEl.querySelector('[data-field="dl"]'),
        ul: cardEl.querySelector('[data-field="ul"]'),
        eta: cardEl.querySelector('[data-field="eta"]'),
        peers: cardEl.querySelector('[data-field="peers"]'),
        ratio: cardEl.querySelector('[data-field="ratio"]')
      };
      cardRefsMap.set(cardEl, refs);
    }
    return refs;
  }

  function getRowRefs(rowEl) {
    let refs = rowRefsMap.get(rowEl);
    if (!refs) {
      refs = {
        name: rowEl.querySelector('[data-field="name"]'),
        size: rowEl.querySelector('[data-field="size"]'),
        remaining: rowEl.querySelector('[data-field="remaining"]'),
        fill: rowEl.querySelector('[data-field="progress-fill"]'),
        pct: rowEl.querySelector('[data-field="progress-pct"]'),
        state: rowEl.querySelector('[data-field="state"]'),
        dl: rowEl.querySelector('[data-field="dl"]'),
        ul: rowEl.querySelector('[data-field="ul"]'),
        avg_speed: rowEl.querySelector('[data-field="avg_speed"]'),
        eta: rowEl.querySelector('[data-field="eta"]'),
        peers: rowEl.querySelector('[data-field="peers"]'),
        availability: rowEl.querySelector('[data-field="availability"]'),
        ratio: rowEl.querySelector('[data-field="ratio"]'),
        catBtn: rowEl.querySelector("[data-inline-cat]"),
        category: rowEl.querySelector('[data-field="category"]'),
        added_on: rowEl.querySelector('[data-field="added_on"]'),
        save_path: rowEl.querySelector('[data-field="save_path"]'),
        toggleBtn: rowEl.querySelector('[data-field="toggle-btn"]')
      };
      rowRefsMap.set(rowEl, refs);
    }
    return refs;
  }

  function torrentRenderSig(t) {
    const lang = currentLang();
    const tagsStr = Array.isArray(t.tags) ? t.tags.slice(0, 4).join(",") : "";
    return `${lang}|${t.state}|${Math.round((t.progress || 0) * 1000)}|${t.downloaded_bytes || 0}|${t.size_bytes || 0}|${t.remaining_bytes ?? ""}|${t.dl_speed_bps || 0}|${t.up_speed_bps || 0}|${t.avg_dl_speed_bps || 0}|${t.eta_secs ?? ""}|${t.peers_connected || 0}/${t.peers_total || 0}/${t.seeds_connected || 0}/${t.seeds_total || 0}|${(Number(t.availability) || 0).toFixed(2)}|${(t.ratio || 0).toFixed(2)}|${t.name || ""}|${t.category || ""}|${tagsStr}|${t.save_path || ""}|${t.force_start ? 1 : 0}|${t.added_on || 0}|${inlineRenamingHash === t.hash ? 1 : 0}`;
  }

  function patchTorrentCard(cardEl, t) {
    const sig = torrentRenderSig(t);
    if (cardEl._stormSig === sig) return;
    cardEl._stormSig = sig;
    const refs = getCardRefs(cardEl);
    const badge = getTorrentStateBadge(t);
    const bucket = badge.bucket;
    const pct = formatTorrentPctValue(t);
    const pctStr = `${pct.toFixed(1)}%`;
    const scaleStr = `scaleX(${progressRatio(pct)})`;
    const paused = isTorrentPaused(t);
    const activeProg = isActiveProgressState(t);

    if (inlineRenamingHash !== t.hash) {
      const nameStr = String(t.name || "");
      setTextIfChanged(refs.name, nameStr);
      if (refs.name && refs.name.getAttribute("data-storm-tip") !== nameStr) refs.name.setAttribute("data-storm-tip", nameStr);
    }

    setTextIfChanged(refs.size, `${formatBytes(t.downloaded_bytes)} / ${formatBytes(t.size_bytes)}`);

    const tagsKey = `${t.category || ""}|${(t.tags || []).slice(0, 4).join(",")}`;
    if (refs.tags && refs.tags.dataset.tagsKey !== tagsKey) {
      refs.tags.dataset.tagsKey = tagsKey;
      setSafeHtml(refs.tags, buildTorrentTagsHtml(t));
    }

    if (refs.state) {
      if (refs.state.className !== badge.cls) refs.state.className = badge.cls;
      if (refs.state.textContent !== badge.label) refs.state.textContent = badge.label;
    }

    if (refs.toggleBtn) {
      const wantAct = paused ? "resume" : "pause";
      if (refs.toggleBtn.getAttribute("data-card-act") !== wantAct) {
        refs.toggleBtn.setAttribute("data-card-act", wantAct);
        refs.toggleBtn.setAttribute("data-storm-tip", paused ? tr("resume_torrent") : tr("pause_torrent"));
        setSafeHtml(refs.toggleBtn, paused ? getIconPlaySvg() : getIconPauseSvg());
      }
    }

    if (refs.fill) {
      const wantFillCls = `torrent-progress-fill progress-fill ${bucket}${activeProg ? " is-active" : ""}`;
      if (refs.fill.className !== wantFillCls) refs.fill.className = wantFillCls;
      if (refs.fill.style.transform !== scaleStr) refs.fill.style.transform = scaleStr;
    }
    setTextIfChanged(refs.pct, pctStr);
    setTextIfChanged(refs.dl, formatSpeed(t.dl_speed_bps));
    setTextIfChanged(refs.ul, formatSpeed(t.up_speed_bps));
    setTextIfChanged(refs.eta, formatTorrentEtaCell(t));
    setTextIfChanged(refs.peers, `${t.peers_connected || 0} (${t.peers_total || 0}) / ${t.seeds_connected || 0} (${t.seeds_total || 0})`);
    setTextIfChanged(refs.ratio, (t.ratio || 0).toFixed(2));
  }

  function tableCellHtml(colId, t, badge, pct, activeProg) {
    switch (colId) {
      case "name":
        return `<td class="col-name" data-col="name" data-field="name" data-storm-tip="${escapeHtml(t.name)} - ${escapeHtml(tr("inlineRenameTip", "Двойной клик для переименования"))}">${escapeHtml(t.name)}</td>`;
      case "state":
        return `<td><span class="${badge.cls}" data-field="state">${escapeHtml(badge.label)}</span></td>`;
      case "progress":
        return `<td><div class="table-progress"><div class="torrent-progress-track"><div class="torrent-progress-fill progress-fill ${badge.bucket}${activeProg ? " is-active" : ""}" data-field="progress-fill" style="transform:scaleX(${progressRatio(pct)});"></div></div><span data-field="progress-pct">${pct.toFixed(1)}%</span></div></td>`;
      case "size":
        return `<td class="num" data-field="size">${escapeHtml(formatTableSizeCell(t))}</td>`;
      case "remaining":
        return `<td class="num" data-field="remaining">${escapeHtml(formatBytes(t.remaining_bytes ?? Math.max(0, (t.size_bytes || 0) - (t.downloaded_bytes || 0))))}</td>`;
      case "dl_speed":
        return `<td class="num" data-field="dl">${escapeHtml(formatSpeed(t.dl_speed_bps))}</td>`;
      case "up_speed":
        return `<td class="num" data-field="ul">${escapeHtml(formatSpeed(t.up_speed_bps))}</td>`;
      case "avg_speed":
        return `<td class="num" data-field="avg_speed">${escapeHtml(formatSpeed(t.avg_dl_speed_bps || 0))}</td>`;
      case "eta":
        return `<td class="num" data-field="eta">${escapeHtml(formatTorrentEtaCell(t))}</td>`;
      case "peers":
        return `<td class="num" data-field="peers">${t.seeds_connected || 0} (${t.seeds_total || 0}) / ${t.peers_connected || 0} (${t.peers_total || 0})</td>`;
      case "availability":
        return `<td class="num" data-field="availability">${(Number(t.availability) || 0).toFixed(2)}</td>`;
      case "ratio":
        return `<td class="num" data-field="ratio">${(t.ratio || 0).toFixed(2)}</td>`;
      case "category":
        return `<td data-col="category" data-field="category"><button type="button" class="inline-cat-btn" data-inline-cat="${escapeHtml(t.hash)}" data-storm-tip="${escapeHtml(tr("inlineCategoryTip", "Нажмите для смены категории"))}">${escapeHtml(t.category || tr("noCategory", "Без категории"))}</button></td>`;
      case "added_on":
        return `<td class="num" data-field="added_on">${escapeHtml(formatDateTime(t.added_on))}</td>`;
      case "save_path":
        return `<td data-field="save_path" data-storm-tip="${escapeHtml(t.save_path || "")}">${escapeHtml(t.save_path || "-")}</td>`;
      default:
        return "<td>-</td>";
    }
  }

  function tableRowInnerHtml(t, visibleCols) {
    const badge = getTorrentStateBadge(t);
    const pct = formatTorrentPctValue(t);
    const paused = isTorrentPaused(t);
    const activeProg = isActiveProgressState(t);
    const incomplete = !isTorrentTrulyCompleted(t);
    const reseedBtn = incomplete
      ? `<button class="btn-icon-sm btn-reseed-action${(t.seeds_connected || 0) === 0 ? " is-needed" : ""}" data-card-act="reseed" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(tr("reseed_tip", "Подать сигнал трекерам/DHT и отправить письмо автору"))}">${renderMonolithIcon("bell", 15)}</button>`
      : "";
    const cells = visibleCols.map((c) => tableCellHtml(c.id, t, badge, pct, activeProg)).join("");
    return `${cells}
      <td class="num row-actions-cell">
        ${reseedBtn}
        <button class="btn-icon-sm" data-field="toggle-btn" data-card-act="${paused ? "resume" : "pause"}" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(paused ? tr("resume_torrent") : tr("pause_torrent"))}">
          ${paused ? getIconPlaySvg() : getIconPauseSvg()}
        </button>
        <button class="btn-icon-sm danger" data-card-act="delete" data-hash="${escapeHtml(t.hash)}" type="button" data-storm-tip="${escapeHtml(tr("remove_torrent"))}">
          ${renderMonolithIcon("trash", 15)}
        </button>
      </td>`;
  }

  function patchTorrentTableRow(rowEl, t) {
    const sig = torrentRenderSig(t);
    if (rowEl._stormSig === sig) return;
    rowEl._stormSig = sig;
    const refs = getRowRefs(rowEl);
    const badge = getTorrentStateBadge(t);
    const pct = formatTorrentPctValue(t);
    const pctStr = `${pct.toFixed(1)}%`;
    const scaleStr = `scaleX(${progressRatio(pct)})`;
    const paused = isTorrentPaused(t);
    const activeProg = isActiveProgressState(t);

    if (inlineRenamingHash !== t.hash) {
      const nameStr = String(t.name || "");
      setTextIfChanged(refs.name, nameStr);
      if (refs.name && refs.name.getAttribute("data-storm-tip") !== nameStr) refs.name.setAttribute("data-storm-tip", nameStr);
    }
    setTextIfChanged(refs.size, formatTableSizeCell(t));
    setTextIfChanged(refs.remaining, formatBytes(t.remaining_bytes ?? Math.max(0, (t.size_bytes || 0) - (t.downloaded_bytes || 0))));

    if (refs.fill) {
      const wantFillCls = `torrent-progress-fill progress-fill ${badge.bucket}${activeProg ? " is-active" : ""}`;
      if (refs.fill.className !== wantFillCls) refs.fill.className = wantFillCls;
      if (refs.fill.style.transform !== scaleStr) refs.fill.style.transform = scaleStr;
    }
    setTextIfChanged(refs.pct, pctStr);

    if (refs.state) {
      if (refs.state.className !== badge.cls) refs.state.className = badge.cls;
      if (refs.state.textContent !== badge.label) refs.state.textContent = badge.label;
    }

    setTextIfChanged(refs.dl, formatSpeed(t.dl_speed_bps));
    setTextIfChanged(refs.ul, formatSpeed(t.up_speed_bps));
    setTextIfChanged(refs.avg_speed, formatSpeed(t.avg_dl_speed_bps || 0));
    setTextIfChanged(refs.eta, formatTorrentEtaCell(t));
    setTextIfChanged(refs.peers, `${t.seeds_connected || 0} (${t.seeds_total || 0}) / ${t.peers_connected || 0} (${t.peers_total || 0})`);
    setTextIfChanged(refs.availability, (Number(t.availability) || 0).toFixed(2));
    setTextIfChanged(refs.ratio, (t.ratio || 0).toFixed(2));
    const nextCatLbl = t.category || tr("noCategory", "Без категории");
    if (refs.catBtn) {
      if (refs.catBtn.textContent !== nextCatLbl) refs.catBtn.textContent = nextCatLbl;
    } else {
      setTextIfChanged(refs.category, nextCatLbl);
    }
    setTextIfChanged(refs.added_on, formatDateTime(t.added_on));
    setTextIfChanged(refs.save_path, t.save_path || "-");
    if (refs.save_path && refs.save_path.getAttribute("data-storm-tip") !== String(t.save_path || "")) refs.save_path.setAttribute("data-storm-tip", String(t.save_path || ""));

    if (refs.toggleBtn) {
      const wantAct = paused ? "resume" : "pause";
      if (refs.toggleBtn.getAttribute("data-card-act") !== wantAct) {
        refs.toggleBtn.setAttribute("data-card-act", wantAct);
        refs.toggleBtn.setAttribute("data-storm-tip", paused ? tr("resume_torrent") : tr("pause_torrent"));
        setSafeHtml(refs.toggleBtn, paused ? getIconPlaySvg() : getIconPauseSvg());
      }
    }
  }

  function getTableRowHeight() {
    const d = (appState && appState.settings && appState.settings.ui_density) || "comfortable";
    if (d === "compact") return 34;
    if (d === "spacious") return 48;
    return 42;
  }

  function getEffectiveTableRowHeight() {
    return measuredTableRowHeight >= 24 ? measuredTableRowHeight : getTableRowHeight();
  }

  function getActiveListScrollEl(viewMode) {
    if (viewMode === "table") {
      const wrap = document.getElementById("torrentTableWrap");
      if (wrap && !wrap.classList.contains("hidden") && wrap.scrollHeight > wrap.clientHeight + 2) {
        return wrap;
      }
    }
    return document.getElementById("mainScroll");
  }

  function computeVirtualRange(listLen, container, rowPitch, viewMode, forcedScrollTop) {
    if (listLen <= VIRTUAL_THRESHOLD) {
      return { startIdx: 0, endIdx: listLen, isVirtualized: false };
    }
    const maxIdx = Math.max(0, listLen - 1);
    const activeScroll = getActiveListScrollEl(viewMode);
    const st = (typeof forcedScrollTop === "number" && forcedScrollTop >= 0)
      ? forcedScrollTop
      : (activeScroll ? activeScroll.scrollTop : 0);
    const viewH = (activeScroll && activeScroll.clientHeight > 0)
      ? activeScroll.clientHeight
      : (window.innerHeight || 720);

    let relTop = Math.max(0, st);
    let relBottom = Math.max(relTop + 1, st + viewH);

    // Zero-reflow path for table mode; cached offset path for cards mode
    if (viewMode !== "table" && activeScroll && container) {
      if (cachedCardsOffsetTop < 0) {
        const scale = cachedUiScale || 1;
        const sRect = activeScroll.getBoundingClientRect();
        const lRect = container.getBoundingClientRect();
        cachedCardsOffsetTop = Math.max(0, ((lRect.top - sRect.top) / scale) + activeScroll.scrollTop);
      }
      relTop = Math.max(0, st - cachedCardsOffsetTop);
      relBottom = Math.max(relTop + 1, (st + viewH) - cachedCardsOffsetTop);
    }

    const firstVis = Math.max(0, Math.min(maxIdx, Math.floor(relTop / rowPitch)));
    const lastVis = Math.max(firstVis + 1, Math.min(listLen, Math.ceil(relBottom / rowPitch)));
    const startIdx = Math.max(0, firstVis - VIRTUAL_OVERSCAN);
    const endIdx = Math.min(listLen, Math.max(startIdx + 1, lastVis + VIRTUAL_OVERSCAN));
    return { startIdx, endIdx, isVirtualized: true };
  }

  function ensureTableSpacerEl(existingEl, colCount, heightPx) {
    let tr = existingEl;
    if (!tr) {
      tr = document.createElement("tr");
      tr.className = "virtual-spacer";
      tr.setAttribute("aria-hidden", "true");
      const td = document.createElement("td");
      const inner = document.createElement("div");
      inner.className = "virtual-spacer-inner";
      td.appendChild(inner);
      tr.appendChild(td);
    }
    const td = tr.firstElementChild;
    const hStr = `${Math.round(heightPx)}px`;
    if (td) {
      if (td.colSpan !== colCount) td.colSpan = colCount;
      if (td.style.height !== hStr) td.style.height = hStr;
      let inner = td.firstElementChild;
      if (!inner) {
        inner = document.createElement("div");
        inner.className = "virtual-spacer-inner";
        td.appendChild(inner);
      }
      if (inner.style.height !== hStr) inner.style.height = hStr;
    }
    if (tr.style.height !== hStr) tr.style.height = hStr;
    return tr;
  }

  function ensureCardSpacerEl(existingEl, heightPx) {
    let div = existingEl;
    if (!div) {
      div = document.createElement("div");
      div.className = "virtual-card-spacer";
      div.setAttribute("aria-hidden", "true");
    }
    const hStr = `${Math.round(heightPx)}px`;
    if (div.style.height !== hStr) div.style.height = hStr;
    return div;
  }

  function mountTorrentSlice(list, viewMode, visibleCols, forcePatch, needStructuralRebuild) {
    const cardsEl = document.getElementById("torrentCardsList");
    const tableBodyEl = document.getElementById("torrentTableBody");
    const container = viewMode === "table" ? tableBodyEl : cardsEl;
    if (!container) return;

    const activeScroll = getActiveListScrollEl(viewMode);
    const savedScrollTop = needStructuralRebuild && activeScroll ? activeScroll.scrollTop : 0;

    if (needStructuralRebuild) {
      setSafeHtml(container, "");
      rowDomByHash.clear();
      lastVirtualSliceKey = "";
      if (viewMode === "table") {
        virtualTableTopSpacerEl = null;
        virtualTableBottomSpacerEl = null;
        measuredTableRowHeight = 0;
      } else {
        virtualCardTopSpacerEl = null;
        virtualCardBottomSpacerEl = null;
      }
    }

    const gap = viewMode === "table" ? 0 : (measuredCardGap || 10);
    const estCardH = measuredCardHeight > 40 ? measuredCardHeight : 148;
    const rowPitch = viewMode === "table" ? getEffectiveTableRowHeight() : (estCardH + gap);
    const colCount = visibleCols ? (visibleCols.length + 1) : 1;

    const forcedScrollTop = needStructuralRebuild && savedScrollTop > 0 ? savedScrollTop : undefined;
    const { startIdx, endIdx, isVirtualized } = computeVirtualRange(list.length, container, rowPitch, viewMode, forcedScrollTop);
    const sliceKey = `${viewMode}:${startIdx}:${endIdx}:${list.length}:${rowPitch}`;
    if (!forcePatch && !needStructuralRebuild && sliceKey === lastVirtualSliceKey) {
      return;
    }
    lastVirtualSliceKey = sliceKey;

    rowDomByHash.forEach((el, h) => {
      const idx = lastFilteredIndexByHash.get(h);
      if (idx === undefined || idx < startIdx || idx >= endIdx) {
        el.remove();
        rowDomByHash.delete(h);
      }
    });

    let cursor = null;
    const topPx = (isVirtualized && startIdx > 0) ? Math.max(0, startIdx * rowPitch - gap) : 0;
    if (viewMode === "table") {
      if (topPx > 0) {
        virtualTableTopSpacerEl = ensureTableSpacerEl(virtualTableTopSpacerEl, colCount, topPx);
        if (container.firstChild !== virtualTableTopSpacerEl) {
          container.insertBefore(virtualTableTopSpacerEl, container.firstChild);
        }
        cursor = virtualTableTopSpacerEl;
      } else if (virtualTableTopSpacerEl && virtualTableTopSpacerEl.parentNode === container) {
        virtualTableTopSpacerEl.remove();
      }
    } else {
      if (topPx > 0) {
        virtualCardTopSpacerEl = ensureCardSpacerEl(virtualCardTopSpacerEl, topPx);
        if (container.firstChild !== virtualCardTopSpacerEl) {
          container.insertBefore(virtualCardTopSpacerEl, container.firstChild);
        }
        cursor = virtualCardTopSpacerEl;
      } else if (virtualCardTopSpacerEl && virtualCardTopSpacerEl.parentNode === container) {
        virtualCardTopSpacerEl.remove();
      }
    }

    const isMulti = selectedHashes.size > 1;
    for (let i = startIdx; i < endIdx; i += 1) {
      const t = list[i];
      const isSel = selectedHashes.has(t.hash);
      let el = rowDomByHash.get(t.hash);
      if (!el) {
        if (viewMode === "table") {
          el = document.createElement("tr");
          el.setAttribute("data-hash", t.hash);
          el.setAttribute("tabindex", "0");
          el.setAttribute("role", "row");
          el.setAttribute("aria-selected", isSel ? "true" : "false");
          el.className = isSel ? (isMulti ? "selected multi-selected" : "selected") : "";
          setSafeHtml(el, tableRowInnerHtml(t, visibleCols));
          el._stormSig = torrentRenderSig(t);
        } else {
          el = document.createElement("article");
          el.setAttribute("data-hash", t.hash);
          el.setAttribute("tabindex", "0");
          el.setAttribute("role", "option");
          el.setAttribute("aria-selected", isSel ? "true" : "false");
          el.className = isSel ? (isMulti ? "torrent-card selected multi-selected" : "torrent-card selected") : "torrent-card";
          setSafeHtml(el, cardInnerHtml(t));
          el._stormSig = torrentRenderSig(t);
        }
        rowDomByHash.set(t.hash, el);
      } else {
        el.classList.toggle("selected", isSel);
        el.classList.toggle("multi-selected", isMulti && isSel);
        el.setAttribute("aria-selected", isSel ? "true" : "false");
        if (forcePatch) {
          if (viewMode === "table") patchTorrentTableRow(el, t);
          else patchTorrentCard(el, t);
        }
      }
      const expectedNext = cursor ? cursor.nextSibling : container.firstChild;
      if (expectedNext !== el) {
        container.insertBefore(el, expectedNext);
      }
      cursor = el;
    }

    if (viewMode === "cards" && measuredCardHeight === 0 && startIdx < endIdx) {
      const firstCard = rowDomByHash.get(list[startIdx].hash);
      if (firstCard && firstCard.offsetHeight > 40) {
        measuredCardHeight = firstCard.offsetHeight;
      }
    } else if (viewMode === "table" && measuredTableRowHeight === 0 && startIdx < endIdx) {
      const firstRow = rowDomByHash.get(list[startIdx].hash);
      if (firstRow) {
        const rh = firstRow.getBoundingClientRect().height / (cachedUiScale || 1);
        if (rh >= 24 && rh <= 80) {
          measuredTableRowHeight = Math.round(rh);
        }
      }
    }

    const remCount = isVirtualized ? Math.max(0, list.length - endIdx) : 0;
    const actualCardH = measuredCardHeight > 40 ? measuredCardHeight : estCardH;
    const actualPitch = viewMode === "table" ? getEffectiveTableRowHeight() : (actualCardH + gap);
    const botPx = remCount > 0 ? Math.max(0, remCount * actualPitch - gap) : 0;

    if (viewMode === "table") {
      if (botPx > 0) {
        virtualTableBottomSpacerEl = ensureTableSpacerEl(virtualTableBottomSpacerEl, colCount, botPx);
        const afterCursor = cursor ? cursor.nextSibling : container.firstChild;
        if (afterCursor !== virtualTableBottomSpacerEl) {
          container.insertBefore(virtualTableBottomSpacerEl, afterCursor);
        }
      } else if (virtualTableBottomSpacerEl && virtualTableBottomSpacerEl.parentNode === container) {
        virtualTableBottomSpacerEl.remove();
      }
    } else {
      if (botPx > 0) {
        virtualCardBottomSpacerEl = ensureCardSpacerEl(virtualCardBottomSpacerEl, botPx);
        const afterCursor = cursor ? cursor.nextSibling : container.firstChild;
        if (afterCursor !== virtualCardBottomSpacerEl) {
          container.insertBefore(virtualCardBottomSpacerEl, afterCursor);
        }
      } else if (virtualCardBottomSpacerEl && virtualCardBottomSpacerEl.parentNode === container) {
        virtualCardBottomSpacerEl.remove();
      }
    }

    if (needStructuralRebuild && activeScroll && savedScrollTop > 0) {
      activeScroll.scrollTop = savedScrollTop;
    }
  }

  function renderVirtualizedSliceOnly() {
    if (lastFilteredTorrents.length <= VIRTUAL_THRESHOLD) return;
    const viewMode = (appState && appState.settings && appState.settings.view_mode) || "cards";
    const visibleCols = viewMode === "table" ? getEffectiveTableColumns().filter((c) => c.visible) : null;
    mountTorrentSlice(lastFilteredTorrents, viewMode, visibleCols, false, false);
  }

  function ensureTorrentIndexVisible(idx, hash) {
    if (idx < 0 || idx >= lastFilteredTorrents.length) return;
    const rowEl = rowDomByHash.get(hash);
    const viewMode = (appState && appState.settings && appState.settings.view_mode) || "cards";
    const scrollEl = getActiveListScrollEl(viewMode);
    if (!scrollEl) return;
    if (rowEl && lastFilteredTorrents.length <= VIRTUAL_THRESHOLD) {
      if (typeof rowEl.scrollIntoView === "function") {
        rowEl.scrollIntoView({ block: "nearest" });
      }
      return;
    }
    const gap = viewMode === "table" ? 0 : (measuredCardGap || 10);
    const rowH = viewMode === "table" ? getEffectiveTableRowHeight() : (measuredCardHeight > 40 ? measuredCardHeight : 148);
    const pitch = rowH + gap;
    const container = viewMode === "table" ? document.getElementById("torrentTableBody") : document.getElementById("torrentCardsList");
    const scale = cachedUiScale || 1;
    let listOffsetInScroll = 0;
    if (container) {
      const sRect = scrollEl.getBoundingClientRect();
      const lRect = container.getBoundingClientRect();
      listOffsetInScroll = ((lRect.top - sRect.top) / scale) + scrollEl.scrollTop;
    }
    const itemTop = listOffsetInScroll + idx * pitch;
    const itemBottom = itemTop + rowH;
    const viewTop = scrollEl.scrollTop + (viewMode === "table" ? rowH : 0);
    const viewBottom = scrollEl.scrollTop + scrollEl.clientHeight;
    if (itemTop < viewTop) {
      scrollEl.scrollTop = Math.max(0, itemTop - (viewMode === "table" ? rowH : 8));
      renderVirtualizedSliceOnly();
    } else if (itemBottom > viewBottom) {
      scrollEl.scrollTop = Math.max(0, itemBottom - scrollEl.clientHeight + 8);
      renderVirtualizedSliceOnly();
    } else if (!rowEl) {
      renderVirtualizedSliceOnly();
    }
  }

  function renderTorrentsList() {
    const list = getFilteredTorrents();
    lastFilteredTorrents = list;
    lastFilteredIndexByHash.clear();
    for (let i = 0; i < list.length; i += 1) {
      lastFilteredIndexByHash.set(list[i].hash, i);
    }

    const totalCount = ((appState && appState.torrents) || []).length;
    const viewMode = (appState && appState.settings && appState.settings.view_mode) || "cards";
    const lang = currentLang();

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
      rowDomByHash.clear();
      setSafeHtml(tableBodyEl, "");
      setSafeHtml(cardsEl, "");
      virtualTableTopSpacerEl = null;
      virtualTableBottomSpacerEl = null;
      virtualCardTopSpacerEl = null;
      virtualCardBottomSpacerEl = null;
      lastVirtualSliceKey = "";
      lastRenderedOrderKey = "";
      prevSelectedSnapshot = new Set(selectedHashes);
      return;
    }

    emptyEl.classList.add("hidden");

    if (viewMode === "table") {
      cardsEl.classList.add("hidden");
      tableWrapEl.classList.remove("hidden");
      const visibleCols = getEffectiveTableColumns().filter((c) => c.visible);
      const visColsKey = visibleCols.map((c) => c.id).join(",");
      renderTableHeaderIfNeeded(visibleCols);
      const needStructuralRebuild = lastRenderedViewMode !== viewMode || lastRenderedLang !== lang || lastTableVisibleColsKey !== visColsKey;
      lastTableVisibleColsKey = visColsKey;
      mountTorrentSlice(list, viewMode, visibleCols, true, needStructuralRebuild);
    } else {
      tableWrapEl.classList.add("hidden");
      cardsEl.classList.remove("hidden");
      const needStructuralRebuild = lastRenderedViewMode !== viewMode || lastRenderedLang !== lang;
      mountTorrentSlice(list, viewMode, null, true, needStructuralRebuild);
    }

    prevSelectedSnapshot = new Set(selectedHashes);
    lastRenderedViewMode = viewMode;
    lastRenderedLang = lang;
  }

  // =========================================================================
  // Details Drawer Rendering (Frame-Locked + In-Place Patching)
  // =========================================================================

  function localizeTrackerStatus(status) {
    const s = String(status || "").trim().toLowerCase();
    if (s === "working" || s === "ok" || s === "active") return { cls: "working", label: trEx("tracker_working") };
    if (s === "updating" || s === "announcing") return { cls: "updating", label: tr("trackerStatusUpdating") };
    if (s === "paused") return { cls: "paused", label: tr("trackerStatusPaused") };
    if (s === "disabled") return { cls: "disabled", label: trEx("status_disabled") };
    if (s === "error" || s === "failed") return { cls: "error", label: tr("state_error") };
    return { cls: s || "paused", label: status || "-" };
  }

  function updateDetailGraphStats(series) {
    let peakDl = 0;
    let peakUl = 0;
    let sumDl = 0;
    let sumUl = 0;
    const len = Array.isArray(series) ? series.length : 0;
    for (let i = 0; i < len; i += 1) {
      const dl = Number(series[i].dl_bps || 0);
      const ul = Number(series[i].up_bps || 0);
      if (dl > peakDl) peakDl = dl;
      if (ul > peakUl) peakUl = ul;
      sumDl += dl;
      sumUl += ul;
    }
    const avgDl = len > 0 ? sumDl / len : 0;
    const avgUl = len > 0 ? sumUl / len : 0;
    const setVal = (id, v) => {
      const el = document.getElementById(id);
      if (el && el.textContent !== v) el.textContent = v;
    };
    setVal("valGraphPeakDl", formatSpeed(peakDl));
    setVal("valGraphPeakUl", formatSpeed(peakUl));
    setVal("valGraphAvgDl", formatSpeed(avgDl));
    setVal("valGraphAvgUl", formatSpeed(avgUl));
  }

  function renderDetailsDrawer() {
    const drawer = document.getElementById("detailsDrawer");
    if (drawer && drawer.classList.contains("collapsed")) return;

    const emptyMsg = document.getElementById("detailEmptyMsg");
    const genContent = document.getElementById("detailGeneralContent");
    const titlePill = document.getElementById("detailSelectedTitle");

    if (selectedHashes.size > 1) {
      let totalSize = 0;
      let totalDownloaded = 0;
      selectedHashes.forEach((h) => {
        const item = torrentByHash.get(h);
        if (item) {
          totalSize += Number(item.size_bytes) || 0;
          totalDownloaded += Number(item.downloaded_bytes) || 0;
        }
      });
      const summary = `${tr("multi_selected_count")}: ${formatNumber(selectedHashes.size)} - ${formatBytes(totalDownloaded)} / ${formatBytes(totalSize)}`;
      if (emptyMsg) {
        if (emptyMsg.textContent !== summary) emptyMsg.textContent = summary;
        emptyMsg.classList.remove("hidden");
      }
      if (genContent) genContent.classList.add("hidden");
      if (titlePill) {
        const pillStr = `${tr("multi_selected_count")}: ${formatNumber(selectedHashes.size)}`;
        if (titlePill.textContent !== pillStr) titlePill.textContent = pillStr;
        titlePill.classList.remove("hidden");
      }
      if (lastDetailInfoHash !== "__multi__") {
        lastDetailInfoHash = "__multi__";
        lastDetailFilesKey = "";
        lastDetailFilesStructureKey = "";
        lastDetailTrackersKey = "";
        lastDetailWebSeedsKey = "";
        lastDetailPeersKey = "";
        detailInfoValEls.clear();
        setSafeHtml(document.getElementById("detailFilesList"), "");
        setSafeHtml(document.getElementById("detailTrackersBody"), "");
        const wsList = document.getElementById("detailWebSeedsList");
        if (wsList) setSafeHtml(wsList, "");
        setSafeHtml(document.getElementById("detailPeersBody"), "");
      }
      if (activeDetailTab === "log") renderLogsTab();
      return;
    }

    const liveT = selectedHash ? (torrentByHash.get(selectedHash) || null) : null;
    const detail = currentDetail && currentDetail.torrent && currentDetail.torrent.hash === selectedHash
      ? currentDetail
      : null;

    if (!liveT && !detail) {
      const noSelTxt = tr("detail_no_selection");
      if (emptyMsg.textContent !== noSelTxt) emptyMsg.textContent = noSelTxt;
      emptyMsg.classList.remove("hidden");
      genContent.classList.add("hidden");
      titlePill.classList.add("hidden");
      lastDetailInfoHash = "";
      lastDetailFilesKey = "";
      lastDetailFilesStructureKey = "";
      lastDetailTrackersKey = "";
      lastDetailWebSeedsKey = "";
      lastDetailPeersKey = "";
      detailInfoValEls.clear();
      setSafeHtml(document.getElementById("detailFilesList"), "");
      setSafeHtml(document.getElementById("detailTrackersBody"), "");
      const wsList = document.getElementById("detailWebSeedsList");
      if (wsList) setSafeHtml(wsList, "");
      setSafeHtml(document.getElementById("detailPeersBody"), "");
      if (activeDetailTab === "log") renderLogsTab();
      return;
    }

    // ALWAYS overlay the freshest live torrent entry on top of detail.torrent so Card, Table & Drawer NEVER disagree
    const t = liveT ? Object.assign({}, detail ? detail.torrent : {}, liveT) : detail.torrent;

    emptyMsg.classList.add("hidden");
    genContent.classList.remove("hidden");
    titlePill.classList.remove("hidden");
    if (titlePill.textContent !== t.name) titlePill.textContent = t.name;

    const lang = currentLang();

    if (activeDetailTab === "general") {
      const piecesStr = `${formatNumber(t.pieces_completed || 0)} / ${formatNumber(t.pieces_count || 0)} (${formatBytes(t.piece_length || 0)})`;
      const pieceStatsEl = document.getElementById("detailPieceStats");
      if (pieceStatsEl && pieceStatsEl.textContent !== piecesStr) pieceStatsEl.textContent = piecesStr;

      const rawMode = (detail && detail.piece_map_mode)
        || (String(t.state || "").toLowerCase().includes("checking") ? "checking" : "estimated");
      const modePill = document.getElementById("detailPieceMode");
      if (modePill) {
        const modeKey = rawMode === "exact"
          ? "pieceMapModeExact"
          : rawMode === "checking"
            ? "pieceMapModeChecking"
            : "pieceMapModeEstimated";
        const modeTxt = tr(modeKey);
        if (modePill.textContent !== modeTxt) modePill.textContent = modeTxt;
        const modeCls = `piece-map-mode-pill is-${rawMode}`;
        if (modePill.className !== modeCls) modePill.className = modeCls;
      }

      pieceMapState.piecesCompleted = t.pieces_completed || 0;
      const pmStates = detail && Array.isArray(detail.piece_states) ? detail.piece_states : [];
      const pmCanvas = document.getElementById("pieceMapCanvas");
      const pmSample = pmStates.length ? `${pmStates[0]}:${pmStates[pmStates.length >> 1]}:${pmStates[pmStates.length - 1]}` : "";
      const pmFp = `${t.hash}|${rawMode}|${t.pieces_completed || 0}/${t.pieces_count || 0}|${(t.progress || 0).toFixed(4)}|${pmStates.length}|${pmSample}|${pmCanvas ? pmCanvas.clientWidth : 0}`;
      if (pmFp !== _lastPieceMapFp) {
        _lastPieceMapFp = pmFp;
        drawPieceMap(pmCanvas, pmStates, t.progress || 0, rawMode, t.pieces_count || 0);
      }

      const chkSeq = document.getElementById("chkDetailSequential");
      const chkFirstLast = document.getElementById("chkDetailFirstLast");
      if (chkSeq && document.activeElement !== chkSeq) chkSeq.checked = !!t.sequential;
      if (chkFirstLast && document.activeElement !== chkFirstLast) chkFirstLast.checked = !!t.first_last_piece;
      const detCatSel = document.getElementById("selDetailCategory");
      if (detCatSel && document.activeElement !== detCatSel) {
        const cats = getMergedCategories();
        const catsKey = cats.map((c) => c.name).join("|");
        if (detCatSel.dataset.catsKey !== catsKey) {
          detCatSel.dataset.catsKey = catsKey;
          setSafeHtml(detCatSel, `<option value="">${escapeHtml(tr("noCategory", "Без категории"))}</option>` +
            cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""));
        }
        detCatSel.value = t.category || "";
        const detDd = dropdownRegistry.get(detCatSel);
        if (detDd) detDd.sync();
      }

      const dlInput = document.getElementById("inpDetailDlLimit");
      const ulInput = document.getElementById("inpDetailUlLimit");
      if (dlInput && document.activeElement !== dlInput) {
        dlInput.value = t.dl_limit_bps > 0 ? String(Math.round(t.dl_limit_bps / 1024)) : "0";
      }
      if (ulInput && document.activeElement !== ulInput) {
        ulInput.value = t.up_limit_bps > 0 ? String(Math.round(t.up_limit_bps / 1024)) : "0";
      }

      // In-place patching for #detailInfoGrid (keeps "Создано в программе" untouched)
      const kvItems = [
        ["hash", tr("detail_info_hash"), t.hash],
        ["save_path", tr("detail_save_path"), t.save_path || "-"],
        ["size", tr("detail_total_size"), formatBytes(t.size_bytes)],
        ["downloaded", tr("detail_downloaded"), formatBytes(t.downloaded_bytes)],
        ["uploaded", tr("detail_uploaded"), formatBytes(t.uploaded_bytes)],
        ["ratio", tr("meta_ratio"), (t.ratio || 0).toFixed(3)],
        ["eta", tr("meta_eta"), formatTorrentEtaCell(t)],
        ["pieces", tr("detail_pieces"), `${formatNumber(t.pieces_completed || 0)} / ${formatNumber(t.pieces_count || 0)}`],
        ["created_by", tr("detail_created_by"), (detail && detail.created_by) || "-"],
        ["comment", tr("detail_comment"), (detail && detail.comment) || "-"]
      ];
      const infoGrid = document.getElementById("detailInfoGrid");
      if (lastDetailInfoHash !== t.hash || lastDetailInfoLang !== lang || detailInfoValEls.size === 0) {
        lastDetailInfoHash = t.hash;
        lastDetailInfoLang = lang;
        setSafeHtml(infoGrid, kvItems
          .map(([k, lbl, v]) => `<div class="detail-kv"><span class="detail-k">${escapeHtml(lbl)}</span><span class="detail-v" data-info-key="${escapeHtml(k)}">${escapeHtml(v)}</span></div>`)
          .join(""));
        detailInfoValEls.clear();
        const spans = infoGrid.querySelectorAll("[data-info-key]");
        for (let i = 0; i < spans.length; i += 1) {
          detailInfoValEls.set(spans[i].getAttribute("data-info-key"), spans[i]);
        }
      } else {
        for (let i = 0; i < kvItems.length; i += 1) {
          const [k, , v] = kvItems[i];
          const vEl = detailInfoValEls.get(k);
          const vStr = String(v == null ? "-" : v);
          if (vEl && vEl.textContent !== vStr) vEl.textContent = vStr;
        }
      }
    } else if (activeDetailTab === "files") {
      const files = (detail && detail.files) || [];
      renderDetailFilesSection(t, files, lang);
    } else if (activeDetailTab === "trackers") {
      const trackers = (detail && detail.trackers) || [];
      const trackersKey = `${lang}:${JSON.stringify(trackers)}`;
      if (trackersKey !== lastDetailTrackersKey) {
        lastDetailTrackersKey = trackersKey;
        const tb = document.getElementById("detailTrackersBody");
        if (trackers.length === 0) {
          setSafeHtml(tb, `<tr><td colspan="7" style="color:var(--muted);">${escapeHtml(trEx("no_trackers"))}</td></tr>`);
        } else {
          setSafeHtml(tb, trackers
            .map((trItem) => {
              const st = localizeTrackerStatus(trItem.error ? "error" : trItem.status);
              const msg = trItem.message || trItem.error || "-";
              const editable = /^(https?|udp|wss?):\/\//i.test(String(trItem.url || "").trim());
              const actHtml = editable
                ? `<div class="tracker-row-actions">
                    <button class="btn-icon-sm" data-edit-tracker="${escapeHtml(trItem.url)}" type="button" data-storm-tip="${escapeHtml(tr("editBtn", "Изменить"))}">
                      ${renderMonolithIcon("edit", 14)}
                    </button>
                    <button class="btn-icon-sm danger is-danger" data-remove-tracker="${escapeHtml(trItem.url)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}">
                      ${renderMonolithIcon("close", 13)}
                    </button>
                  </div>`
                : "-";
              return `
                <tr>
                  <td>${escapeHtml(trItem.url)}</td>
                  <td><span class="tracker-status-pill is-${escapeHtml(st.cls)} ${escapeHtml(st.cls)}">${escapeHtml(st.label)}</span></td>
                  <td class="num">${trItem.seeds || 0}</td>
                  <td class="num">${trItem.peers || 0}</td>
                  <td>${escapeHtml(trItem.next_announce ? formatTime(trItem.next_announce) : "-")}</td>
                  <td data-storm-tip="${escapeHtml(msg)}">${escapeHtml(msg)}</td>
                  <td class="num">${actHtml}</td>
                </tr>`;
            })
            .join(""));
        }
      }
      renderDetailWebSeeds(detail, lang);
    } else if (activeDetailTab === "peers") {
      const peers = (detail && detail.peers) || [];
      const peersKey = JSON.stringify(peers);
      if (peersKey !== lastDetailPeersKey) {
        lastDetailPeersKey = peersKey;
        const pb = document.getElementById("detailPeersBody");
        if (peers.length === 0) {
          setSafeHtml(pb, `<tr><td colspan="8" style="color:var(--muted);">${escapeHtml(trEx("no_peers"))}</td></tr>`);
        } else {
          setSafeHtml(pb, peers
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
            .join(""));
        }
      }
    } else if (activeDetailTab === "graph") {
      const series = getDetailSpeedSeries(t.hash, detail);
      updateDetailGraphStats(series);
      drawSplineChart(document.getElementById("detailSpeedChart"), series, "#38bdf8", "#10b981");
    } else if (activeDetailTab === "log") {
      renderLogsTab();
    }
  }

  function getExpandedFolderSet(hash, rootNode, totalFiles) {
    let set = detailExpandedFolders.get(hash);
    if (!set) {
      set = new Set();
      detailExpandedFolders.set(hash, set);
    }
    if (!detailFolderInitDone.has(hash) && rootNode) {
      detailFolderInitDone.add(hash);
      if (totalFiles <= 200) {
        const expandAll = (node) => {
          for (const child of node.folders.values()) {
            set.add(child.path);
            expandAll(child);
          }
        };
        expandAll(rootNode);
      } else if (rootNode.folders.size === 1 && rootNode.files.length === 0) {
        const onlyRoot = rootNode.folders.values().next().value;
        if (onlyRoot) set.add(onlyRoot.path);
      }
    }
    return set;
  }

  function buildDetailFileTree(hash, files) {
    let filesSig = 0;
    for (let i = 0; i < files.length; i += 1) {
      const f = files[i];
      filesSig += Math.round((f.progress || 0) * 1000) + (f.priority || 0) * 7 + (f.included ? 1 : 0);
    }
    const cacheKey = `${hash}|${files.length}|${files.length > 0 ? (files[0].relative_path || "") + "|" + (files[files.length - 1].relative_path || "") : ""}|${filesSig}`;
    if (detailTreeCache.key === cacheKey && detailTreeCache.tree) {
      return detailTreeCache;
    }
    const root = {
      path: "",
      name: "",
      depth: -1,
      folders: new Map(),
      files: [],
      allIndices: [],
      totalSize: 0,
      downloadedSize: 0,
      includedCount: 0,
      prioMin: 9,
      prioMax: -1
    };
    const folderByPath = new Map();
    folderByPath.set("", root);

    for (let i = 0; i < files.length; i += 1) {
      const f = files[i];
      const norm = String(f.relative_path || f.name || "").replace(/\\/g, "/").replace(/^\/+|\/+$/g, "");
      const parts = norm.split("/").filter(Boolean);
      const fileName = parts.length > 0 ? parts[parts.length - 1] : (f.name || `file_${f.index}`);
      let cur = root;
      let accPath = "";
      for (let d = 0; d < parts.length - 1; d += 1) {
        const seg = parts[d];
        accPath = accPath ? `${accPath}/${seg}` : seg;
        let child = cur.folders.get(seg);
        if (!child) {
          child = {
            path: accPath,
            name: seg,
            depth: d,
            folders: new Map(),
            files: [],
            allIndices: [],
            totalSize: 0,
            downloadedSize: 0,
            includedCount: 0,
            prioMin: 9,
            prioMax: -1
          };
          cur.folders.set(seg, child);
          folderByPath.set(accPath, child);
        }
        cur = child;
      }
      cur.files.push({ file: f, baseName: fileName, normPath: norm, depth: Math.max(0, parts.length - 1) });
    }

    const aggregate = (node) => {
      for (const child of node.folders.values()) {
        aggregate(child);
        for (let i = 0; i < child.allIndices.length; i += 1) node.allIndices.push(child.allIndices[i]);
        node.totalSize += child.totalSize;
        node.downloadedSize += child.downloadedSize;
        node.includedCount += child.includedCount;
        if (child.prioMin < node.prioMin) node.prioMin = child.prioMin;
        if (child.prioMax > node.prioMax) node.prioMax = child.prioMax;
      }
      for (let i = 0; i < node.files.length; i += 1) {
        const f = node.files[i].file;
        const sz = Number(f.size_bytes) || 0;
        const dl = Number(f.downloaded_bytes) || Math.round(sz * (Number(f.progress) || 0));
        node.allIndices.push(f.index);
        node.totalSize += sz;
        node.downloadedSize += dl;
        if (f.included) node.includedCount += 1;
        const pr = Number(f.priority) || 0;
        if (pr < node.prioMin) node.prioMin = pr;
        if (pr > node.prioMax) node.prioMax = pr;
      }
    };
    aggregate(root);
    detailTreeCache = { key: cacheKey, root, tree: root, folderByPath };
    return detailTreeCache;
  }

  function buildDetailFileRowHtml(f, displayLabel, depthPx) {
    const pct = Math.min(100, Math.max(0, (f.progress || 0) * 100));
    const fullPath = f.relative_path || f.name || "";
    const indentStyle = depthPx > 0 ? `padding-left:${11 + depthPx}px;` : "";
    return `
      <div class="file-row-ext file-tree-row tree-file-row" data-file-idx="${f.index}" data-detail-file-name="${escapeHtml(fullPath.toLowerCase())}" style="${indentStyle}">
        <input class="storm-checkbox" type="checkbox" data-file-check="${f.index}" ${f.included ? "checked" : ""}/>
        <span class="file-name" data-storm-tip="${escapeHtml(fullPath)}">${escapeHtml(displayLabel)}</span>
        <span class="file-size">${escapeHtml(formatBytes(f.size_bytes))}</span>
        <div class="file-progress-wrap">
          <div class="file-progress-track"><div class="file-progress-fill" data-file-progress-fill style="width:${pct.toFixed(1)}%;"></div></div>
          <span data-file-progress-text style="min-width:40px;text-align:right;">${pct.toFixed(0)}%</span>
        </div>
        <select class="storm-select file-priority-select" data-file-prio="${f.index}">
          <option value="0" ${f.priority === 0 ? "selected" : ""}>${escapeHtml(tr("priority_skip"))}</option>
          <option value="1" ${f.priority === 1 ? "selected" : ""}>${escapeHtml(tr("priority_low"))}</option>
          <option value="2" ${f.priority === 2 ? "selected" : ""}>${escapeHtml(tr("priority_normal"))}</option>
          <option value="3" ${f.priority === 3 ? "selected" : ""}>${escapeHtml(tr("priority_high"))}</option>
        </select>
        <div class="file-row-actions">
          <button class="btn-icon-sm tree-rename-btn" data-rename-file="${f.index}" data-old-path="${escapeHtml(fullPath)}" type="button" data-storm-tip="${escapeHtml(tr("renameFileTitle", "Переименовать файл"))}">
            ${renderMonolithIcon("edit", 13)}
          </button>
          <button class="btn-3d btn-ghost btn-sm" data-file-stream="${f.index}" type="button">${escapeHtml(trEx("stream_btn"))}</button>
        </div>
      </div>`;
  }

  function buildDetailFolderRowHtml(node, isOpen) {
    const pct = node.totalSize > 0 ? Math.min(100, (node.downloadedSize / node.totalSize) * 100) : 0;
    const totalCnt = node.allIndices.length;
    const allChecked = totalCnt > 0 && node.includedCount === totalCnt;
    const mixed = node.includedCount > 0 && node.includedCount < totalCnt;
    const uniformPrio = node.prioMin === node.prioMax ? node.prioMin : -1;
    const indentPx = Math.min(node.depth, 8) * 18;
    return `
      <div class="tree-folder-row file-folder-row" data-folder-path="${escapeHtml(node.path)}" style="padding-left:${10 + indentPx}px;">
        <div class="tree-folder-main">
          <button class="tree-chevron-btn tree-chevron ${isOpen ? "expanded is-open" : ""}" data-folder-toggle="${escapeHtml(node.path)}" type="button" aria-label="Toggle folder">
            <svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4l4 4-4 4"/></svg>
          </button>
          <input class="storm-checkbox" type="checkbox" data-folder-check="${escapeHtml(node.path)}" ${allChecked ? "checked" : ""} data-indeterminate="${mixed ? "1" : "0"}"/>
          ${renderMonolithIcon("folder", 15, "tree-folder-icon")}
          <span class="tree-folder-name" data-storm-tip="${escapeHtml(node.path)}">${escapeHtml(node.name)}</span>
          <span class="tree-folder-count tree-folder-meta">(${totalCnt} ${escapeHtml(tr("filesCountShort", "файлов"))})</span>
        </div>
        <span class="file-size tabular">${escapeHtml(formatBytes(node.totalSize))}</span>
        <div class="file-progress-wrap">
          <div class="file-progress-track"><div class="file-progress-fill" data-folder-progress-fill style="width:${pct.toFixed(1)}%;"></div></div>
          <span data-folder-progress-text style="min-width:40px;text-align:right;">${pct.toFixed(0)}%</span>
        </div>
        <select class="storm-select file-priority-select tree-folder-prio" data-folder-prio="${escapeHtml(node.path)}">
          ${uniformPrio === -1 ? '<option value="-1" selected>-</option>' : ""}
          <option value="0" ${uniformPrio === 0 ? "selected" : ""}>${escapeHtml(tr("priority_skip"))}</option>
          <option value="1" ${uniformPrio === 1 ? "selected" : ""}>${escapeHtml(tr("priority_low"))}</option>
          <option value="2" ${uniformPrio === 2 ? "selected" : ""}>${escapeHtml(tr("priority_normal"))}</option>
          <option value="3" ${uniformPrio === 3 ? "selected" : ""}>${escapeHtml(tr("priority_high"))}</option>
        </select>
        <div class="file-row-actions">
          <button class="btn-icon-sm tree-rename-btn" data-rename-folder="${escapeHtml(node.path)}" type="button" data-storm-tip="${escapeHtml(tr("renameFolderTitle", "Переименовать папку"))}">
            ${renderMonolithIcon("edit", 13)}
          </button>
        </div>
      </div>`;
  }

  function renderDetailFilesSection(t, files, lang) {
    if (!cachedDetailFilesUi) {
      cachedDetailFilesUi = {
        filesEl: document.getElementById("detailFilesList"),
        btnTree: document.getElementById("btnDetailFilesTree"),
        btnList: document.getElementById("btnDetailFilesList"),
        expBtn: document.getElementById("btnDetailFilesExpandAll"),
        colBtn: document.getElementById("btnDetailFilesCollapseAll")
      };
    }
    const { filesEl, btnTree, btnList, expBtn, colBtn } = cachedDetailFilesUi;
    if (!filesEl) return;

    if (btnTree) {
      btnTree.classList.toggle("active", detailFilesViewMode === "tree");
      btnTree.classList.toggle("is-active", detailFilesViewMode === "tree");
    }
    if (btnList) {
      btnList.classList.toggle("active", detailFilesViewMode === "list");
      btnList.classList.toggle("is-active", detailFilesViewMode === "list");
    }
    if (expBtn) expBtn.classList.toggle("hidden", detailFilesViewMode !== "tree");
    if (colBtn) colBtn.classList.toggle("hidden", detailFilesViewMode !== "tree");

    if (files.length === 0) {
      if (lastDetailFilesStructureKey !== `${t.hash}:empty:${lang}`) {
        lastDetailFilesStructureKey = `${t.hash}:empty:${lang}`;
        lastDetailFilesKey = "";
        setSafeHtml(filesEl, `<div class="card-sub">${escapeHtml(tr("state_metadata"))}...</div>`);
      }
      return;
    }

    const q = detailFileFilterQuery.trim().toLowerCase();
    const treeData = buildDetailFileTree(t.hash, files);
    const expandedSet = getExpandedFolderSet(t.hash, treeData.root, files.length);
    const expKey = detailFilesViewMode === "tree" ? Array.from(expandedSet).sort().join("|") : "";
    const limKey = detailFilesViewMode === "tree"
      ? Array.from(detailFolderLimits.entries()).map(([k, v]) => `${k}=${v}`).join(",")
      : String(detailFlatListLimit);
    const pathsSig = files.length <= 400
      ? files.map((f) => `${f.index}:${f.relative_path}`).join("|")
      : `${files.length}:${files[0].relative_path}:${files[Math.floor(files.length / 2)].relative_path}:${files[files.length - 1].relative_path}`;
    const structureKey = `${t.hash}:${lang}:${detailFilesViewMode}:${q}:${expKey}:${limKey}:${pathsSig}`;
    const filesKey = `${files.length}:${files.reduce((acc, f) => acc + Math.round((f.progress || 0) * 1000) + (f.priority || 0) * 7 + (f.included ? 1 : 0), 0)}`;

    if (structureKey !== lastDetailFilesStructureKey) {
      lastDetailFilesStructureKey = structureKey;
      lastDetailFilesKey = filesKey;
      const chunks = [];
      let renderedRows = 0;

      if (detailFilesViewMode === "list") {
        const filtered = q
          ? files.filter((f) => String(f.relative_path || f.name || "").toLowerCase().includes(q))
          : files;
        const cap = Math.min(filtered.length, detailFlatListLimit);
        for (let i = 0; i < cap; i += 1) {
          const f = filtered[i];
          chunks.push(buildDetailFileRowHtml(f, f.relative_path || f.name || "", 0));
          renderedRows += 1;
        }
        if (filtered.length > cap) {
          const rem = filtered.length - cap;
          chunks.push(`<button class="btn-3d btn-ghost btn-sm tree-show-more-btn" data-show-more-flat="1" type="button">${escapeHtml(tr("filesShowMore", "Показать ещё ({count})").replace("{count}", formatNumber(rem)))}</button>`);
        }
      } else {
        const matchesNode = (node) => {
          if (!q) return true;
          if (node.path.toLowerCase().includes(q)) return true;
          for (let i = 0; i < node.files.length; i += 1) {
            if (node.files[i].normPath.toLowerCase().includes(q)) return true;
          }
          for (const child of node.folders.values()) {
            if (matchesNode(child)) return true;
          }
          return false;
        };

        const emitNode = (node) => {
          const sortedFolders = Array.from(node.folders.values()).sort((a, b) => a.name.localeCompare(b.name));
          for (let i = 0; i < sortedFolders.length; i += 1) {
            const folder = sortedFolders[i];
            if (q && !matchesNode(folder)) continue;
            const isOpen = !!q || expandedSet.has(folder.path);
            chunks.push(buildDetailFolderRowHtml(folder, isOpen));
            renderedRows += 1;
            if (isOpen) emitNode(folder);
          }
          const matchingFiles = q
            ? node.files.filter((entry) => entry.normPath.toLowerCase().includes(q))
            : node.files;
          const limMapKey = `${t.hash}:${node.path}`;
          const cap = Math.min(matchingFiles.length, detailFolderLimits.get(limMapKey) || 300);
          for (let i = 0; i < cap; i += 1) {
            const entry = matchingFiles[i];
            const indentPx = Math.min(entry.depth, 8) * 18;
            chunks.push(buildDetailFileRowHtml(entry.file, entry.baseName, indentPx));
            renderedRows += 1;
          }
          if (matchingFiles.length > cap) {
            const rem = matchingFiles.length - cap;
            chunks.push(`<button class="btn-3d btn-ghost btn-sm tree-show-more-btn" data-show-more-folder="${escapeHtml(node.path)}" type="button">${escapeHtml(tr("filesShowMore", "Показать ещё ({count})").replace("{count}", formatNumber(rem)))}</button>`);
          }
        };
        emitNode(treeData.root);
      }

      setSafeHtml(filesEl, chunks.length > 0
        ? chunks.join("")
        : `<div class="card-sub">${escapeHtml(trEx("no_files_matching"))}</div>`);

      filesEl.querySelectorAll('[data-indeterminate="1"]').forEach((chk) => {
        chk.indeterminate = true;
      });
      pruneDetachedDropdowns();
      const prioSels = filesEl.querySelectorAll(".file-priority-select");
      if (renderedRows <= 120) {
        prioSels.forEach((sel) => upgradeDropdown(sel, { compact: true }));
      } else {
        prioSels.forEach((sel, idx) => {
          if (idx < 60) {
            upgradeDropdown(sel, { compact: true });
          } else {
            sel.classList.add("storm-select-virtual-styled");
            if (window.STORM_PRISM && window.STORM_PRISM.Combobox && typeof window.STORM_PRISM.Combobox.mount === "function" && sel.parentNode && !sel.dataset.prismCombo) {
              sel.dataset.prismCombo = "1";
              sel.addEventListener("focus", function onFocusUpgrade() {
                sel.removeEventListener("focus", onFocusUpgrade);
                const host = document.createElement("div");
                host.className = "storm-prism-inline-combo";
                const opts = Array.from(sel.options).map((o) => ({ value: o.value, label: o.textContent || o.value }));
                sel.parentNode.insertBefore(host, sel);
                sel.style.display = "none";
                window.STORM_PRISM.Combobox.mount(host, {
                  items: opts,
                  value: sel.value,
                  onChange: (val) => {
                    sel.value = val;
                    sel.dispatchEvent(new Event("change", { bubbles: true }));
                  },
                });
              }, { once: true });
            } else {
              sel.addEventListener("focus", function onFocusUpgrade() {
                sel.removeEventListener("focus", onFocusUpgrade);
                upgradeDropdown(sel, { compact: true });
              }, { once: true });
            }
          }
        });
      }
    } else if (filesKey !== lastDetailFilesKey) {
      lastDetailFilesKey = filesKey;
      const byIdx = new Map();
      for (let i = 0; i < files.length; i += 1) byIdx.set(files[i].index, files[i]);

      filesEl.querySelectorAll(".file-row-ext[data-file-idx]").forEach((row) => {
        const idx = parseInt(row.getAttribute("data-file-idx"), 10);
        const f = byIdx.get(idx);
        if (!f) return;
        const pct = Math.min(100, Math.max(0, (f.progress || 0) * 100));
        const fill = row.querySelector("[data-file-progress-fill]");
        const pctWidth = `${pct.toFixed(1)}%`;
        if (fill && fill.style.width !== pctWidth) fill.style.width = pctWidth;
        const txt = row.querySelector("[data-file-progress-text]");
        const pctLabel = `${pct.toFixed(0)}%`;
        if (txt && txt.textContent !== pctLabel) txt.textContent = pctLabel;
        const chk = row.querySelector("[data-file-check]");
        if (chk && document.activeElement !== chk && chk.checked !== !!f.included) {
          chk.checked = !!f.included;
        }
        const sel = row.querySelector("[data-file-prio]");
        if (sel) {
          const dd = dropdownRegistry.get(sel);
          const ddOpen = dd && dd.root && dd.root.classList.contains("open");
          if (!ddOpen && String(sel.value) !== String(f.priority)) {
            sel.value = String(f.priority);
            if (dd) dd.sync();
          }
        }
      });

      filesEl.querySelectorAll(".tree-folder-row[data-folder-path]").forEach((row) => {
        const fpath = row.getAttribute("data-folder-path");
        const node = treeData.folderByPath && treeData.folderByPath.get(fpath);
        if (!node) return;
        const pct = node.totalSize > 0 ? Math.min(100, (node.downloadedSize / node.totalSize) * 100) : 0;
        const fill = row.querySelector("[data-folder-progress-fill]");
        const pctWidth = `${pct.toFixed(1)}%`;
        if (fill && fill.style.width !== pctWidth) fill.style.width = pctWidth;
        const txt = row.querySelector("[data-folder-progress-text]");
        const pctLabel = `${pct.toFixed(0)}%`;
        if (txt && txt.textContent !== pctLabel) txt.textContent = pctLabel;
        const chk = row.querySelector("[data-folder-check]");
        if (chk && document.activeElement !== chk) {
          const totalCnt = node.allIndices.length;
          chk.checked = totalCnt > 0 && node.includedCount === totalCnt;
          chk.indeterminate = node.includedCount > 0 && node.includedCount < totalCnt;
        }
      });
    }
  }

  function renderDetailWebSeeds(detail, lang) {
    const listEl = document.getElementById("detailWebSeedsList");
    const cntEl = document.getElementById("detailWebSeedsCount");
    if (!listEl) return;
    const seeds = (detail && Array.isArray(detail.web_seeds)) ? detail.web_seeds : [];
    if (cntEl) cntEl.textContent = String(seeds.length);
    const key = `${lang}:${JSON.stringify(seeds)}:${JSON.stringify(Array.from(webSeedTestResults.entries()))}`;
    if (key === lastDetailWebSeedsKey) return;
    lastDetailWebSeedsKey = key;

    if (seeds.length === 0) {
      setSafeHtml(listEl, `<div class="card-sub">${escapeHtml(tr("webSeedEmpty", "Веб-сиды не добавлены"))}</div>`);
      return;
    }
    setSafeHtml(listEl, seeds
      .map((ws) => {
        const url = typeof ws === "string" ? ws : String(ws.url || "");
        const res = webSeedTestResults.get(url);
        let stCls = "";
        let stTxt = (ws && ws.status) || "-";
        if (res) {
          if (res.testing) {
            stCls = "checking";
            stTxt = tr("webSeedTesting", "Проверка...");
          } else {
            stCls = res.ok ? "ok" : "err";
            stTxt = res.message || (res.ok ? "OK" : tr("state_error"));
          }
        }
        return `
          <div class="web-seed-row">
            <span class="web-seed-url" data-storm-tip="${escapeHtml(url)}">${escapeHtml(url)}</span>
            <div class="web-seed-actions">
              <span class="web-seed-status ${stCls}">${escapeHtml(stTxt)}</span>
              <button class="btn-3d btn-ghost btn-sm" data-test-web-seed="${escapeHtml(url)}" type="button">${escapeHtml(tr("webSeedTest", "Проверить"))}</button>
              <button class="btn-icon-sm danger" data-remove-web-seed="${escapeHtml(url)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}">
                ${renderMonolithIcon("close", 12)}
              </button>
            </div>
          </div>`;
      })
      .join(""));
  }

  function applyDetailFileFilter() {
    lastDetailFilesStructureKey = "";
    renderDetailsDrawer();
  }

  function getFilteredLogs() {
    const logs = (appState && appState.logs) || [];
    if (activeLogFilter === "all") return logs;
    return logs.filter((entry) => {
      const lvl = String(entry.level || "info").toLowerCase();
      if (activeLogFilter === "warn") return lvl === "warn" || lvl === "warning";
      if (activeLogFilter === "error") return lvl === "error" || lvl === "err";
      return lvl === "info" || lvl === "success" || lvl === "debug";
    });
  }

  function renderLogsTab() {
    const filtered = getFilteredLogs();
    const lastId = filtered.length > 0 ? filtered[filtered.length - 1].id : 0;
    const key = `${activeLogFilter}:${filtered.length}:${lastId}`;
    if (key === lastLogsKey) return;
    const wasFirst = lastLogsKey === "";
    lastLogsKey = key;

    const cntEl = document.getElementById("lblLogCount");
    if (cntEl) cntEl.textContent = String(filtered.length);
    const viewer = document.getElementById("logViewer");
    if (!viewer) return;

    const shouldStick = wasFirst || (viewer.scrollHeight - viewer.scrollTop - viewer.clientHeight <= 40);
    const prevScrollTop = viewer.scrollTop;

    if (filtered.length === 0) {
      setSafeHtml(viewer, `<div class="card-sub">${escapeHtml(tr("log_empty"))}</div>`);
      return;
    }
    setSafeHtml(viewer, filtered
      .slice(-200)
      .map((entry) => {
        const lvl = (entry.level || "info").toLowerCase();
        return `<div class="log-line ${escapeHtml(lvl)}"><span class="log-time">[${escapeHtml(formatTime(entry.timestamp))}]</span><span class="log-msg">${escapeHtml(entry.message)}</span></div>`;
      })
      .join(""));
    if (shouldStick) {
      viewer.scrollTop = viewer.scrollHeight;
    } else {
      viewer.scrollTop = prevScrollTop;
    }
  }

  // =========================================================================
  // Modals: Settings, Add Torrent, Category, Rename, Confirm Delete
  // =========================================================================

  function updateLanSecurityBadge() {
    const badge = document.getElementById("lanSecurityBadge");
    if (!badge) return;
    const s = (appState && appState.settings) || {};
    const allowLanEl = document.getElementById("setWebAllowLan");
    const allowLan = allowLanEl ? allowLanEl.checked : (s.web_allow_lan !== false);
    const passInput = document.getElementById("setWebPass");
    const pinInput = document.getElementById("setWebPin");
    const hasAuth = !!(
      s.web_password_set ||
      s.web_pin_set ||
      (s.web_password && String(s.web_password).length > 0) ||
      (s.web_pin && String(s.web_pin).length > 0) ||
      (passInput && passInput.value.length > 0) ||
      (pinInput && pinInput.value.length > 0)
    );
    if (allowLan && !hasAuth) {
      badge.className = "security-status-badge is-warning";
      badge.textContent = tr("sec_lan_open_warning");
    } else {
      badge.className = "security-status-badge is-safe";
      badge.textContent = tr("sec_lan_protected");
    }
  }

  function updateSettingsLiveIndicators() {
    if (!appState) return;
    const s = appState.settings || {};
    const sys = appState.system || {};

    // Web URLs & QR (read-only outputs only - never touches user-typed password/PIN/port/username)
    const localUrl = `http://127.0.0.1:${s.web_port || 18090}`;
    const lanUrl = appState.web_url || (appState.lan_ip ? `http://${appState.lan_ip}:${s.web_port || 18090}` : localUrl);
    const localEl = document.getElementById("txtLocalWebUrl");
    const lanEl = document.getElementById("txtLanWebUrl");
    if (localEl && localEl.value !== localUrl) localEl.value = localUrl;
    if (lanEl && lanEl.value !== lanUrl) lanEl.value = lanUrl;
    updateLanSecurityBadge();

    const qrSvg = appState.web_qr_svg || "";
    if (qrSvg !== lastQrSvg) {
      lastQrSvg = qrSvg;
      const qrBox = document.getElementById("qrBox");
      if (qrBox) setSafeHtml(qrBox, qrSvg || `<div class="card-sub">-</div>`);
    }

    // MINERVA live badge, meta line & localized error/status box
    const minStatus = appState.minerva || {};
    const connected = !!minStatus.connected;
    const minUrl = minStatus.url || s.minerva_url || "http://127.0.0.1:3800";
    const minBadge = document.getElementById("minervaStatusBadge");
    if (minBadge) minBadge.classList.toggle("offline", !connected);
    const minTxt = document.getElementById("minervaStatusText");
    if (minTxt) {
      minTxt.textContent = connected ? tr("minerva_status_online") : tr("minerva_status_offline");
    }

    const minParts = [minUrl];
    if (minStatus.version) minParts.push(String(minStatus.version));
    if (minStatus.indexed_items) minParts.push(formatNumber(minStatus.indexed_items));
    if (minStatus.last_sync) minParts.push(formatDateTime(minStatus.last_sync));
    const metaEl = document.getElementById("minervaMetaLine");
    if (metaEl) metaEl.textContent = minParts.join(" | ");

    const msgBox = document.getElementById("setMinervaMessage");
    if (msgBox) {
      const errCode = minStatus.error_code || appState.minerva_error_code || (lastMinervaResult && !lastMinervaResult.connected ? lastMinervaResult.error_code : "") || "";
      const statusCode = minStatus.status_code ?? (lastMinervaResult ? lastMinervaResult.status_code : null);
      const rawErr = minStatus.error || (lastMinervaResult && !lastMinervaResult.connected ? (lastMinervaResult.error || lastMinervaResult.message) : "") || "";
      if (connected) {
        const verSuffix = minStatus.version ? ` (${minStatus.version})` : "";
        msgBox.textContent = tr("minervaConnectedTo").replace(/\{url\}/g, minUrl) + verSuffix;
        msgBox.className = "minerva-error-box is-ok";
      } else if (errCode || rawErr) {
        msgBox.textContent = formatMinervaError(errCode, minUrl, statusCode, rawErr);
        msgBox.className = "minerva-error-box is-err";
      } else {
        msgBox.textContent = "";
        msgBox.className = "minerva-error-box hidden";
      }
    }

    // System tab live badges
    const lpBadge = document.getElementById("badgeLongPaths");
    if (lpBadge) {
      lpBadge.textContent = sys.long_paths_enabled ? trEx("status_enabled") : trEx("status_disabled");
      lpBadge.className = `pill-tag ${sys.long_paths_enabled ? "pill-emerald" : "pill-amber"}`;
    }
    const fwBadge = document.getElementById("badgeFirewall");
    if (fwBadge) {
      fwBadge.textContent = sys.firewall_rules_installed ? trEx("status_registered") : trEx("status_not_registered");
      fwBadge.className = `pill-tag ${sys.firewall_rules_installed ? "pill-emerald" : "pill-amber"}`;
    }
    const assocOk = !!(appState.magnet_associated && appState.torrent_associated);
    const assocBadge = document.getElementById("badgeAssoc");
    if (assocBadge) {
      assocBadge.textContent = assocOk ? trEx("status_registered") : trEx("status_not_registered");
      assocBadge.className = `pill-tag ${assocOk ? "pill-emerald" : "pill-amber"}`;
    }

    const ver = String(appState.version || "3.2.8").replace(/^[vV]/, "");
    const verBadge = document.getElementById("badgeSystemVersion");
    if (verBadge) verBadge.textContent = `STORM TORRENT ${ver}`;
    const upd = appState.update_info || {};
    const updTxt = document.getElementById("lblUpdateStatusText");
    if (updTxt) {
      const latestClean = upd.latest_version ? String(upd.latest_version).replace(/^[vV]/, "") : "";
      updTxt.textContent = upd.update_available && latestClean
        ? `${trEx("update_available")}: ${latestClean}`
        : "";
    }

    // Automation live indicators
    const gmBadge = document.getElementById("badgeGameModeLive");
    if (gmBadge) {
      if (appState.game_mode_active) {
        const reason = appState.game_mode_reason ? `: ${appState.game_mode_reason}` : "";
        gmBadge.textContent = `${tr("gameModeActive", "Активен")}${reason}`;
        gmBadge.className = "pill-tag pill-amber";
      } else if (s.game_mode_enabled) {
        gmBadge.textContent = tr("gameModeIdle", "Ожидание");
        gmBadge.className = "pill-tag pill-emerald";
      } else {
        gmBadge.textContent = trEx("status_disabled");
        gmBadge.className = "pill-tag";
      }
    }
    const schedBadge = document.getElementById("badgeScheduleModeLive");
    if (schedBadge) {
      const sm = String(appState.schedule_mode || "normal").toLowerCase();
      const sLbl = sm === "alt"
        ? tr("schedModeAlt", "Тихий лимит")
        : sm === "paused"
          ? tr("schedModePaused", "Пауза")
          : sm === "turbo"
            ? tr("schedModeTurbo", "Турбо")
            : tr("schedModeNormal", "Обычный");
      schedBadge.textContent = sLbl;
      schedBadge.className = `pill-tag ${sm === "paused" ? "pill-rose" : sm === "normal" ? "" : "pill-emerald"}`.trim();
    }
    const dgBadge = document.getElementById("badgeDiskGuardLive");
    if (dgBadge) {
      if (appState.disk_guard_triggered) {
        dgBadge.textContent = tr("diskGuardTriggered", "Сработала защита");
        dgBadge.className = "pill-tag pill-rose";
      } else {
        dgBadge.textContent = s.disk_guard_enabled !== false ? `OK (${formatBytes(sys.disk_free_bytes || 0)})` : trEx("status_disabled");
        dgBadge.className = `pill-tag ${s.disk_guard_enabled !== false ? "pill-emerald" : ""}`.trim();
      }
    }

    // Network VPN / Blocklist / Tracker subscription live indicators
    const vpnBadge = document.getElementById("badgeVpnInterfaceLive");
    if (vpnBadge) {
      if (appState.vpn_kill_switch_active) {
        vpnBadge.textContent = tr("runtimeVpnKillSwitch", "VPN Kill Switch");
        vpnBadge.className = "pill-tag pill-rose";
      } else if (s.bind_interface) {
        const up = appState.vpn_interface_up !== false;
        const ip = appState.vpn_interface_ip ? ` (${appState.vpn_interface_ip})` : "";
        vpnBadge.textContent = `${up ? tr("vpnSafe", "Интерфейс активен") : tr("vpnDown", "Интерфейс недоступен")}${ip}`;
        vpnBadge.className = `pill-tag ${up ? "pill-emerald" : "pill-rose"}`;
      } else {
        vpnBadge.textContent = tr("anyInterface", "Любой сетевой интерфейс");
        vpnBadge.className = "pill-tag";
      }
    }
    const blInfo = document.getElementById("lblBlocklistInfo");
    if (blInfo) {
      if (lastBlocklistInfo && lastBlocklistInfo.entries != null) {
        blInfo.textContent = tr("blocklistEntries", "Записей: {count}").replace("{count}", formatNumber(lastBlocklistInfo.entries));
        blInfo.className = "pill-tag pill-emerald tabular";
      } else {
        blInfo.textContent = s.ip_blocklist_enabled ? trEx("status_enabled") : trEx("status_disabled");
        blInfo.className = "pill-tag tabular";
      }
    }
    const trkStatus = document.getElementById("lblTrackerListStatus");
    if (trkStatus) {
      if (lastTrackerListResult && lastTrackerListResult.message) {
        trkStatus.textContent = lastTrackerListResult.message;
      } else if (s.tracker_list_last_updated) {
        trkStatus.textContent = formatDateTime(s.tracker_list_last_updated);
      } else {
        trkStatus.textContent = "";
      }
    }
    renderPortCheckResult();

    // Floating widget checkbox sync (only when not focused)
    const fwChk = document.getElementById("setFloatingWidgetEnabled");
    if (fwChk && document.activeElement !== fwChk) {
      fwChk.checked = !!appState.floating_widget_visible;
    }
  }

  function renderScheduleGrid(gridMatrix) {
    const tbl = document.getElementById("scheduleGridContainer");
    if (!tbl) return;
    const matrix = Array.isArray(gridMatrix) && gridMatrix.length === 7
      ? gridMatrix
      : Array.from({ length: 7 }, () => new Array(24).fill(0));
    const days = trEx("days") || ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let html = "<thead><tr><th></th>";
    for (let h = 0; h < 24; h += 1) {
      html += `<th class="sched-hour-label">${String(h).padStart(2, "0")}</th>`;
    }
    html += "</tr></thead><tbody>";
    for (let d = 0; d < 7; d += 1) {
      const row = Array.isArray(matrix[d]) ? matrix[d] : [];
      html += `<tr><td class="sched-day-label">${escapeHtml(days[d] || String(d))}</td>`;
      for (let h = 0; h < 24; h += 1) {
        const m = Math.max(0, Math.min(3, Number(row[h]) || 0));
        html += `<td><div class="sched-cell m-${m}" data-day="${d}" data-hour="${h}" data-mode="${m}" data-storm-tip="${escapeHtml(days[d] || "")} ${String(h).padStart(2, "0")}:00"></div></td>`;
      }
      html += "</tr>";
    }
    html += "</tbody>";
    setSafeHtml(tbl, html);
  }

  function renderNetworkInterfacesSelect() {
    const sel = document.getElementById("setBindInterface");
    if (!sel) return;
    const curVal = (appState && appState.settings && appState.settings.bind_interface) || "";
    const opts = [`<option value="">${escapeHtml(tr("bindInterfaceAny", "Любой сетевой интерфейс"))}</option>`];
    let hasCur = !curVal;
    for (let i = 0; i < cachedNetInterfaces.length; i += 1) {
      const iface = cachedNetInterfaces[i];
      const name = String(iface.name || "");
      if (!name) continue;
      if (name === curVal) hasCur = true;
      const vpnTag = iface.is_vpn ? "[VPN] " : "";
      const ipStr = Array.isArray(iface.ipv4) && iface.ipv4.length > 0 ? ` (${iface.ipv4[0]})` : "";
      const stateTag = iface.is_up ? "" : " [DOWN]";
      const label = `${vpnTag}${name}${ipStr}${stateTag}`;
      opts.push(`<option value="${escapeHtml(name)}" ${name === curVal ? "selected" : ""}>${escapeHtml(label)}</option>`);
    }
    if (!hasCur && curVal) {
      opts.push(`<option value="${escapeHtml(curVal)}" selected>${escapeHtml(curVal)}</option>`);
    }
    setSafeHtml(sel, opts.join(""));
    sel.value = curVal;
    const dd = dropdownRegistry.get(sel);
    if (dd) dd.sync();
  }

  function renderPortCheckResult() {
    const box = document.getElementById("portCheckResultBox");
    if (!box) return;
    if (!lastPortCheckResult) {
      box.classList.add("hidden");
      return;
    }
    box.classList.remove("hidden");
    const r = lastPortCheckResult;
    const badge = document.getElementById("portCheckStatusBadge");
    const ipEl = document.getElementById("portCheckExternalIp");
    const msgEl = document.getElementById("portCheckMessage");
    const st = String(r.status || "").toLowerCase();
    let cls = "nat_unknown";
    let lbl = tr("portDiagNat", "NAT / Статус неизвестен");
    if (r.testing) {
      cls = "nat_unknown";
      lbl = tr("portDiagChecking", "Проверка порта...");
    } else if (r.port_open === true || st === "open") {
      cls = "open";
      lbl = tr("portDiagOpen", "Порт открыт");
    } else if (r.port_open === false || st === "firewalled" || st === "closed") {
      cls = "firewalled";
      lbl = tr("portDiagFirewalled", "Заблокирован / За NAT");
    } else if (st === "not_listening") {
      cls = "not_listening";
      lbl = tr("portDiagNotListening", r.status);
    } else if (st === "offline") {
      cls = "offline";
      lbl = tr("portDiagOffline", r.status);
    }
    if (badge) {
      badge.className = `port-diag-badge ${cls}`;
      badge.textContent = lbl;
    }
    if (ipEl) {
      const extIp = r.external_ip || (appState && appState.external_ip) || "-";
      const port = r.listen_port || (appState && appState.listen_port) || "";
      ipEl.textContent = port ? `${extIp}:${port}` : extIp;
    }
    if (msgEl) msgEl.textContent = r.message || "";
  }

  function applyAppearancePreview() {
    const preview = document.getElementById("appearancePreview");
    if (!preview || !appState || !appState.settings) return;
    const s = appState.settings;
    const themeId = normalizeThemeId(previewHover.theme || s.theme || "midnight");
    const themeObj = THEMES.find((t) => t.id === themeId) || THEMES[0];
    if (!themeObj) return;
    const accentHex = String(previewHover.accent || s.accent || "#8B5CF6").toUpperCase();
    const fontId = normalizeFontId(previewHover.font || s.font);
    const fontObj = FONTS.find((f) => f.id === fontId) || FONTS[0];

    preview.setAttribute("data-preview-theme", themeObj.id);
    preview.style.setProperty("--prev-bg", themeObj.bg || "#0d0b18");
    preview.style.setProperty("--prev-bg-2", themeObj.bg2 || "#141026");
    preview.style.setProperty("--prev-surface", themeObj.surface || "#191330");
    preview.style.setProperty("--prev-surface-2", themeObj.surface2 || "rgba(38, 30, 70, 0.78)");
    preview.style.setProperty("--prev-text", themeObj.text || "#f8fafc");
    preview.style.setProperty("--prev-muted", themeObj.muted || "#b5a9d8");
    preview.style.setProperty("--prev-border", themeObj.border || "rgba(139, 92, 246, 0.30)");
    const prevBtnGrad = resolveAccentButtonGradient(accentHex);
    preview.style.setProperty("--prev-accent", accentHex);
    preview.style.setProperty("--prev-accent-rgb", hexToRgbTuple(accentHex));
    preview.style.setProperty("--prev-accent-fg", "#ffffff");
    preview.style.setProperty("--prev-btn-top", prevBtnGrad.top);
    preview.style.setProperty("--prev-btn-bot", prevBtnGrad.bot);
    preview.style.setProperty("--prev-font", FONT_STACKS[fontObj.id] || fontObj.family);

    const fontSample = document.getElementById("previewFontSample");
    if (fontSample) fontSample.textContent = fontObj.name || fontObj.id;

    const badge = document.getElementById("previewStateBadge");
    if (badge) {
      const isHover = !!(previewHover.theme || previewHover.accent || previewHover.font);
      const statePrefix = tr(isHover ? "preview_hover_badge" : "preview_active_badge");
      badge.classList.toggle("is-hovering", isHover);
      badge.textContent = `${statePrefix}: ${themeObj.name} - ${accentHex} - ${fontObj.name || fontObj.id}`;
    }
  }

  function renderAboutAndSystem() {
    if (!appState) return;
    const ver = String(appState.version || "3.2.8").replace(/^[vV]/, "");
    const aboutVer = document.getElementById("aboutVersion");
    if (aboutVer) aboutVer.textContent = ver;
    const badgeVer = document.getElementById("badgeSystemVersion");
    if (badgeVer) badgeVer.textContent = `STORM TORRENT ${ver}`;

    const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
    const dataDir = appState.data_dir || "-";
    const torrentsCount = Array.isArray(appState.torrents) ? appState.torrents.length : 0;

    const sysLine = document.getElementById("sysDataDirLine");
    if (sysLine) {
      setSafeHtml(sysLine, `${escapeHtml(tr("sys_data_dir"))}: <code>${escapeHtml(dataDir)}</code>`);
    }

    const sysCard = document.getElementById("aboutSysCard");
    if (sysCard) {
      renderAboutPrismExtras(ver);
      setSafeHtml(sysCard, `
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(tr("sys_version"))}</span><strong class="about-sys-val tabular">${escapeHtml(ver)}</strong></div>
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(tr("sys_os"))}</span><strong class="about-sys-val">Windows x64</strong></div>
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(tr("sys_engine"))}</span><strong class="about-sys-val">Rust + librqbit</strong></div>
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(tr("sys_mode"))}</span><strong class="about-sys-val">${escapeHtml(modeLabel)}</strong></div>
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(trEx("about_design_system", "Дизайн-система"))}</span><strong class="about-sys-val">STORM PRISM</strong></div>
        <div class="about-sys-tile"><span class="about-sys-lbl">${escapeHtml(tr("sys_torrents_count"))}</span><strong class="about-sys-val tabular">${torrentsCount}</strong></div>`);
    }
  }

  function renderStatusBar() {
    if (!appState) return;
    const ver = String(appState.version || "3.2.8").replace(/^[vV]/, "");
    const sbBrand = document.getElementById("sbBrand");
    if (sbBrand) sbBrand.textContent = "STORM TORRENT";

    const total = Array.isArray(appState.torrents) ? appState.torrents.length : 0;
    const active = Array.isArray(appState.torrents) ? appState.torrents.filter((t) => (t.dl_speed_bps || 0) > 0 || (t.up_speed_bps || 0) > 0).length : 0;
    const sbSummary = document.getElementById("sbSummary");
    if (sbSummary) {
      sbSummary.textContent = `${tr("footer_torrents")}: ${total} (${active}) - DL ${formatSpeed(appState.total_dl_bps || 0)} - UL ${formatSpeed(appState.total_up_bps || 0)}`;
    }

    const sbTel = document.getElementById("sbTelemetry");
    if (sbTel) {
      const sys = appState.system || {};
      const ram = formatBytes(sys.process_memory_bytes || 0);
      const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
      setSafeHtml(sbTel, `${escapeHtml(tr("footer_ram"))}: <strong>${escapeHtml(ram)}</strong> <span class="sb-sep">|</span> DHT: <strong>${appState.dht_nodes || 0}</strong> <span class="sb-sep">|</span> ${escapeHtml(modeLabel)}`);
    }
  }

  function buildStormLivePreviewState() {
    const s = (appState && appState.settings) || {};
    const accHex = String(s.accent || "#8B5CF6").trim().toLowerCase();
    const accNameMap = {
      "#8b5cf6": "violet", "#06b6d4": "cyan", "#3b82f6": "blue", "#6366f1": "indigo",
      "#14b8a6": "teal", "#10b981": "emerald", "#84cc16": "lime", "#f59e0b": "amber",
      "#f97316": "orange", "#ef4444": "crimson", "#f43f5e": "rose", "#ec4899": "pink",
      "#e2e8f0": "platinum"
    };
    const scaleRaw = s.ui_scale || "auto";
    const scaleVal = String(scaleRaw) === "auto" ? "auto" : String((parseFloat(scaleRaw) || 100) / 100);
    const fontId = normalizeFontId(s.font);
    const fontObj = FONTS.find((f) => f.id === fontId);
    return {
      theme: normalizeThemeId(s.theme || "midnight"),
      accent: accNameMap[accHex] || "default",
      font: fontObj ? fontObj.name : "Century Gothic",
      scale: scaleVal,
      structId: normalizeNavStructure(s.nav_structure || "s1"),
      viewMode: normalizeLayoutView(s.layout_view || "flagship"),
      iconPack: normalizeIconPack(s.icon_pack || "sculpted_toy_hd"),
      lang: currentLang()
    };
  }

  function renderStormLivePreview(overrideKind, overrideVal) {
    const host = document.getElementById("stormLivePreviewHost");
    if (!host || !window.StormLivePreview) return;
    const st = buildStormLivePreviewState();
    if (overrideKind && overrideVal !== undefined && overrideVal !== null && overrideVal !== "") {
      window.StormLivePreview.renderFocusedPreview(host, overrideKind, overrideVal, st);
    } else {
      window.StormLivePreview.renderStage(host, st, { isPreview: false });
    }
  }

  function bindStormLivePreviewHover() {
    const map = [
      ["themeChips", "[data-set-theme]", "theme", (el) => el.getAttribute("data-set-theme")],
      ["accentDots", "[data-set-accent]", "accent", (el) => {
        const h = String(el.getAttribute("data-set-accent") || "").trim().toLowerCase();
        const names = { "#8b5cf6":"violet","#06b6d4":"cyan","#3b82f6":"blue","#6366f1":"indigo","#14b8a6":"teal","#10b981":"emerald","#84cc16":"lime","#f59e0b":"amber","#f97316":"orange","#ef4444":"crimson","#f43f5e":"rose","#ec4899":"pink","#e2e8f0":"platinum" };
        return names[h] || "default";
      }],
      ["fontPills", "[data-set-font]", "font", (el) => {
        const id = el.getAttribute("data-set-font");
        const f = FONTS.find((x) => x.id === id);
        return f ? f.name : id;
      }],
      ["navStructureGrid", "[data-set-nav-struct]", "struct", (el) => el.getAttribute("data-set-nav-struct")],
      ["iconPackGrid", "[data-set-icon-pack]", "icon-pack", (el) => el.getAttribute("data-set-icon-pack")],
      ["layoutViewGrid", "[data-set-layout-view]", "view", (el) => el.getAttribute("data-set-layout-view")]
    ];
    map.forEach(([containerId, sel, kind, getter]) => {
      const box = document.getElementById(containerId);
      if (!box || box.__stormLivePreviewBound) return;
      box.__stormLivePreviewBound = true;
      const onPreview = (ev) => {
        const btn = ev.target && ev.target.closest ? ev.target.closest(sel) : null;
        if (!btn) return;
        const val = getter(btn);
        if (val) renderStormLivePreview(kind, val);
      };
      const onReset = () => renderStormLivePreview();
      box.addEventListener("pointerover", onPreview);
      box.addEventListener("focusin", onPreview);
      box.addEventListener("pointerleave", onReset);
      box.addEventListener("focusout", onReset);
    });
    const scSel = document.getElementById("setScale");
    if (scSel && !scSel.__stormLivePreviewBound) {
      scSel.__stormLivePreviewBound = true;
      scSel.addEventListener("focusin", () => renderStormLivePreview("scale", scSel.value === "auto" ? "auto" : String((parseFloat(scSel.value) || 100) / 100)));
      scSel.addEventListener("change", () => renderStormLivePreview("scale", scSel.value === "auto" ? "auto" : String((parseFloat(scSel.value) || 100) / 100)));
      scSel.addEventListener("focusout", () => renderStormLivePreview());
    }
    const lSel = document.getElementById("setLang");
    if (lSel && !lSel.__stormLivePreviewBound) {
      lSel.__stormLivePreviewBound = true;
      lSel.addEventListener("focusin", () => renderStormLivePreview("lang", lSel.value === "auto" ? detectOsLangFromState() : lSel.value));
      lSel.addEventListener("change", () => renderStormLivePreview("lang", lSel.value === "auto" ? detectOsLangFromState() : lSel.value));
      lSel.addEventListener("focusout", () => renderStormLivePreview());
    }
  }

  function renderSettingsModal() {
    if (!appState) return;
    const s = appState.settings || {};

    // Language select (auto OS default + 16 canonical endonyms)
    const langSel = document.getElementById("setLang");
    const autoBase = tr("lang_auto_os");
    const osCode = detectOsLangFromState();
    const osPack = LANGS.find((l) => l.code === osCode);
    const autoLabel = osPack ? `${autoBase} - ${osPack.nativeName}` : autoBase;
    setSafeHtml(langSel, [`<option value="auto">${escapeHtml(autoLabel)}</option>`]
      .concat(LANGS.map((l) => `<option value="${escapeHtml(l.code)}">${escapeHtml(l.nativeName)}</option>`))
      .join(""));
    langSel.value = s.language || "auto";
    document.getElementById("setScale").value = s.ui_scale || "auto";
    document.getElementById("setViewMode").value = s.view_mode || "cards";
    document.getElementById("setUiDensity").value = s.ui_density || "comfortable";
    document.getElementById("setAlwaysOnTop").checked = !!s.always_on_top;

    const setEcoEl = document.getElementById("setEcosystemSync");
    if (setEcoEl) setEcoEl.checked = s.ecosystem_profile_sync !== false;

    const rawGb = Number(s.glass_blur);
    const gbVal = Math.max(0, Math.min(28, Number.isFinite(rawGb) ? Math.round(rawGb) : 18));
    const gbRange = document.getElementById("setGlassBlur");
    if (gbRange) {
      gbRange.value = String(gbVal);
      syncRangeFill(gbRange);
    }
    const gbLbl = document.getElementById("lblGlassBlurVal");
    if (gbLbl) gbLbl.textContent = `${gbVal} px`;
    const glassSw = document.getElementById("setGlassEnabled");
    if (glassSw) glassSw.checked = s.glass_enabled !== false;
    const dotSw = document.getElementById("setDotGridEnabled");
    if (dotSw) dotSw.checked = s.dot_grid_enabled !== false;

    // 13 Canonical STORM PRISM Themes (equal-column grid)
    const curTheme = normalizeThemeId(s.theme || "midnight");
    const tcEl = document.getElementById("themeChips");
    setSafeHtml(tcEl, THEMES.map((t) => {
      const act = curTheme === t.id;
      return `<button class="theme-chip ${act ? "active" : ""}" data-set-theme="${escapeHtml(t.id)}" type="button"><span class="theme-swatch" style="background:${escapeHtml(t.swatch)};"></span><span>${escapeHtml(t.name)}</span></button>`;
    }).join(""));

    // 5 Navigation Structures, 5 Icon Packs, 4 Layout Views & Hyperion Switches
    const curStruct = normalizeNavStructure(s.nav_structure || "s1");
    const nsEl = document.getElementById("navStructureGrid");
    if (nsEl) {
      setSafeHtml(nsEl, NAV_STRUCTURES.map((st) => {
        const act = curStruct === st.id;
        return `<button class="hyp-opt-btn ${act ? "active" : ""}" data-set-nav-struct="${escapeHtml(st.id)}" type="button">${escapeHtml(trEx(st.key, st.id.toUpperCase()))}</button>`;
      }).join(""));
    }
    const curPack = normalizeIconPack(s.icon_pack || "sculpted_toy_hd");
    const ipEl = document.getElementById("iconPackGrid");
    if (ipEl) {
      setSafeHtml(ipEl, ICON_PACKS.map((pk) => {
        const act = curPack === pk.id;
        return `<button class="hyp-opt-btn storm-ico-tile ${act ? "active" : ""}" data-set-icon-pack="${escapeHtml(pk.id)}" type="button">${renderPrismIcon("torrent", 24, pk.id)}<span>${escapeHtml(trEx(pk.key, pk.id))}</span></button>`;
      }).join(""));
      if (window.StormUniformIconGrid && typeof window.StormUniformIconGrid.sync === "function") {
        window.StormUniformIconGrid.sync(ipEl, { tileSelector: ".storm-ico-tile", labelSelector: "span" });
        if (typeof window.StormUniformIconGrid.observe === "function" && !ipEl.__stormGridObserved) {
          ipEl.__stormGridObserved = true;
          window.StormUniformIconGrid.observe(ipEl, { tileSelector: ".storm-ico-tile", labelSelector: "span" });
        }
      }
    }
    const curView = normalizeLayoutView(s.layout_view || "flagship");
    const lvEl = document.getElementById("layoutViewGrid");
    if (lvEl) {
      setSafeHtml(lvEl, LAYOUT_VIEWS.map((vw) => {
        const act = curView === vw.id;
        return `<button class="hyp-opt-btn ${act ? "active" : ""}" data-set-layout-view="${escapeHtml(vw.id)}" type="button">${escapeHtml(trEx(vw.key, vw.id))}</button>`;
      }).join(""));
    }
    const setIconOnlyEl = document.getElementById("setIconOnlyNav");
    if (setIconOnlyEl) setIconOnlyEl.checked = !!s.icon_only_nav;
    const setReducedEl = document.getElementById("setReducedMotion");
    if (setReducedEl) setReducedEl.checked = !!s.reduced_motion;

    // 13 Accents
    const curAcc = String(s.accent || "#8B5CF6").toUpperCase();
    setSafeHtml(document.getElementById("accentDots"), ACCENTS.map((a) => {
      const act = curAcc === a.hex.toUpperCase();
      return `<button class="accent-dot ${act ? "active" : ""}" data-set-accent="${escapeHtml(a.hex)}" type="button" style="background:${escapeHtml(a.hex)};" data-storm-tip="${escapeHtml(a.name)}"></button>`;
    }).join(""));

    // 11 Fonts (Century Gothic default)
    const activeFontId = normalizeFontId(s.font);
    setSafeHtml(document.getElementById("fontPills"), FONTS.map((f) => {
      const act = activeFontId === f.id;
      const fam = FONT_STACKS[f.id] || f.family;
      return `<button class="font-pill ${act ? "active" : ""}" data-set-font="${escapeHtml(f.id)}" type="button" style="font-family:${escapeHtml(fam)};">${escapeHtml(f.name)}</button>`;
    }).join(""));

    applyAppearancePreview();
    renderStormLivePreview();
    bindStormLivePreviewHover();
    renderAboutAndSystem();

    // Downloads tab
    document.getElementById("setDownloadDir").value = s.download_dir || "";
    const setUseTempEl = document.getElementById("setUseTempDir");
    if (setUseTempEl) setUseTempEl.checked = !!s.use_temp_dir;
    const setTempDirEl = document.getElementById("setTempDir");
    if (setTempDirEl) setTempDirEl.value = s.temp_dir || "";
    const setPreallocEl = document.getElementById("setPreallocate");
    if (setPreallocEl) setPreallocEl.checked = !!s.preallocate;
    document.getElementById("setWatchDir").value = s.watch_dir || "";
    document.getElementById("setWatchEnabled").checked = !!s.watch_enabled;
    document.getElementById("setWatchDelete").checked = !!s.watch_delete_torrent;
    document.getElementById("setMgmtMode").value = s.torrent_management_mode || "manual";
    document.getElementById("setDefaultStopCondition").value = s.default_stop_condition || "none";
    document.getElementById("setDefaultContentLayout").value = s.default_content_layout || "subfolder";
    populateSettingsDefaultCategorySelect(s.default_category || "");
    if (setDefaultTagPicker) {
      setDefaultTagPicker.setTags(Array.isArray(s.default_tags) ? s.default_tags : []);
    }
    document.getElementById("setAutoStart").checked = s.auto_start_torrents !== false;
    document.getElementById("setDefaultAddTopQueue").checked = !!s.default_add_to_top_of_queue;
    document.getElementById("setFastresume").checked = s.fastresume !== false;
    document.getElementById("setSeqDefault").checked = !!s.sequential_default;
    document.getElementById("setFirstLastDefault").checked = s.first_last_piece_default !== false;
    document.getElementById("setDefaultSkipChecking").checked = !!s.default_skip_checking;
    document.getElementById("setRememberLastPath").checked = s.remember_last_save_path !== false;
    document.getElementById("setRomDefaultMode").value = s.default_rom_filter_mode || "off";
    document.getElementById("setRomDefaultPreset").value = s.default_rom_region_preset || "ru-eu-us-w-jp";
    document.getElementById("setRomExclBeta").checked = s.default_rom_exclude_beta !== false;
    document.getElementById("setRomExclProto").checked = s.default_rom_exclude_proto !== false;
    document.getElementById("setRomExclDemo").checked = s.default_rom_exclude_demo !== false;
    document.getElementById("setRomExclSample").checked = s.default_rom_exclude_sample !== false;
    document.getElementById("setRomExclUnl").checked = s.default_rom_exclude_unl !== false;
    document.getElementById("setRomExclPirate").checked = s.default_rom_exclude_pirate !== false;
    document.getElementById("setRomExclBios").checked = s.default_rom_exclude_bios !== false;
    renderSettings1garRegionChips(s.default_rom_1gar_regions);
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
    setSafeHtml(document.getElementById("scheduleDaysPills"), dayNames
      .map((label, idx) => `<button class="day-pill ${activeDays.has(idx) ? "active" : ""}" data-sched-day="${idx}" type="button">${escapeHtml(label)}</button>`)
      .join(""));

    document.getElementById("setQueueEnabled").checked = !!s.queueing_enabled;
    document.getElementById("setMaxActiveDl").value = String(s.max_active_downloads || 5);
    document.getElementById("setMaxActiveUl").value = String(s.max_active_uploads || 5);
    document.getElementById("setMaxActiveTotal").value = String(s.max_active_torrents || 8);
    document.getElementById("setSeedRatioEnabled").checked = !!s.seed_ratio_limit_enabled;
    document.getElementById("setSeedRatioVal").value = String(s.seed_ratio_limit ?? 2.0);
    document.getElementById("setSeedTimeEnabled").checked = !!s.seed_time_limit_enabled;
    document.getElementById("setSeedTimeVal").value = String(s.seed_time_limit_mins ?? 1440);

    // Automation tab
    document.getElementById("setGameModeEnabled").checked = !!s.game_mode_enabled;
    document.getElementById("setGameModeFullscreen").checked = s.game_mode_detect_fullscreen !== false;
    document.getElementById("setGameModeAction").value = s.game_mode_action || "limit";
    document.getElementById("setGameModeDlLimit").value = String(s.game_mode_dl_limit_kbps ?? 512);
    document.getElementById("setGameModeUlLimit").value = String(s.game_mode_ul_limit_kbps ?? 128);
    document.getElementById("setGameModeProcesses").value = Array.isArray(s.game_mode_processes)
      ? s.game_mode_processes.join(", ")
      : "";
    document.getElementById("setScheduleGridEnabled").checked = !!s.schedule_grid_enabled;
    renderScheduleGrid(s.schedule_grid);
    document.getElementById("setAutoMoveCompleted").checked = !!s.auto_move_completed;
    document.getElementById("setAutoExtractArchives").checked = !!s.auto_extract_archives;
    document.getElementById("setPostCmdEnabled").checked = !!s.post_download_cmd_enabled;
    document.getElementById("setPostCmd").value = s.post_download_cmd || "";
    document.getElementById("setDiskGuardEnabled").checked = s.disk_guard_enabled !== false;
    document.getElementById("setDiskGuardMinGb").value = String(s.disk_guard_min_gb ?? 5);
    // 3.2.8 Reseed & SMTP settings
    const elRsAutoSig = document.getElementById("setReseedAutoSignal");
    if (elRsAutoSig) elRsAutoSig.checked = s.reseed_auto_signal !== false;
    const elRsAutoEmail = document.getElementById("setReseedAutoEmail");
    if (elRsAutoEmail) elRsAutoEmail.checked = !!s.reseed_auto_email;
    const elRsStall = document.getElementById("setReseedStallMins");
    if (elRsStall) elRsStall.value = String(s.reseed_stall_minutes ?? 30);
    const elRsCd = document.getElementById("setReseedCooldownHours");
    if (elRsCd) elRsCd.value = String(s.reseed_cooldown_hours ?? 24);
    const elRsDefEmail = document.getElementById("setReseedDefaultEmail");
    if (elRsDefEmail && document.activeElement !== elRsDefEmail) elRsDefEmail.value = s.reseed_default_email || "";
    const elSmtpHost = document.getElementById("setSmtpHost");
    if (elSmtpHost && document.activeElement !== elSmtpHost) elSmtpHost.value = s.smtp_host || "";
    const elSmtpPort = document.getElementById("setSmtpPort");
    if (elSmtpPort && document.activeElement !== elSmtpPort) elSmtpPort.value = String(s.smtp_port || 587);
    const elSmtpTls = document.getElementById("setSmtpTlsMode");
    if (elSmtpTls) elSmtpTls.value = s.smtp_tls_mode || "starttls";
    const elSmtpFrom = document.getElementById("setSmtpFrom");
    if (elSmtpFrom && document.activeElement !== elSmtpFrom) elSmtpFrom.value = s.smtp_from || "";
    const elSmtpUser = document.getElementById("setSmtpUser");
    if (elSmtpUser && document.activeElement !== elSmtpUser) elSmtpUser.value = s.smtp_username || "";
    const elSmtpPass = document.getElementById("setSmtpPass");
    if (elSmtpPass && document.activeElement !== elSmtpPass) {
      elSmtpPass.value = "";
      elSmtpPass.placeholder = s.smtp_password_set ? "••••••••" : "";
    }
    const smtpBadge = document.getElementById("badgeReseedSmtpStatus");
    if (smtpBadge) {
      const ok = !!(s.smtp_host && String(s.smtp_host).trim() && ((s.smtp_from && String(s.smtp_from).trim()) || (s.smtp_username && String(s.smtp_username).trim())));
      smtpBadge.textContent = ok ? tr("reseed_smtp_ok", "Настроен") : tr("reseed_smtp_off", "Не настроен");
      smtpBadge.classList.toggle("is-ok", ok);
    }

    // Network tab
    document.getElementById("setListenPort").value = String(s.listen_port || 51413);
    document.getElementById("setMaxPeers").value = String(s.max_peers_per_torrent || 256);
    const reqWinSel = document.getElementById("setMaxRequestWindow");
    if (reqWinSel) reqWinSel.value = String(s.max_request_window || 512);
    const wCacheSel = document.getElementById("setWriteCacheMib");
    if (wCacheSel) wCacheSel.value = String(s.write_cache_mib ?? 64);
    const encSel = document.getElementById("setEncryptionMode");
    if (encSel) encSel.value = s.encryption_mode || "prefer";
    document.getElementById("setDht").checked = s.enable_dht !== false;
    document.getElementById("setPex").checked = s.enable_pex !== false;
    document.getElementById("setLsd").checked = s.enable_lsd !== false;
    document.getElementById("setUpnp").checked = s.enable_upnp !== false;
    document.getElementById("setUtp").checked = s.enable_utp !== false;
    document.getElementById("setIpv4Only").checked = !!s.ipv4_only;
    document.getElementById("setDisableUpload").checked = !!s.disable_upload;
    renderNetworkInterfacesSelect();
    document.getElementById("setVpnKillSwitch").checked = !!s.vpn_kill_switch;
    document.getElementById("setVpnAutoResume").checked = s.vpn_auto_resume !== false;
    document.getElementById("setProxyEnabled").checked = !!s.proxy_enabled;
    document.getElementById("setProxyType").value = s.proxy_type || "socks5";
    document.getElementById("setProxyHost").value = s.proxy_host || "";
    document.getElementById("setProxyPort").value = String(s.proxy_port || 1080);
    document.getElementById("setProxyUser").value = s.proxy_username || "";
    const proxyPassInp = document.getElementById("setProxyPass");
    if (proxyPassInp && document.activeElement !== proxyPassInp) {
      proxyPassInp.value = "";
      proxyPassInp.placeholder = s.proxy_password_set ? "••••••••" : "";
    }
    document.getElementById("setIpBlocklistEnabled").checked = !!s.ip_blocklist_enabled;
    document.getElementById("setIpBlocklistUrl").value = s.ip_blocklist_url || "";
    document.getElementById("setTrackerListUrl").value = s.tracker_list_url || "";
    document.getElementById("setTrackerListAutoUpdate").checked = !!s.tracker_list_auto_update;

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
    pinInput.type = "password";
    pinInput.value = "";
    pinInput.placeholder = s.web_pin_set ? "••••" : "";

    // MINERVA tab inputs
    document.getElementById("setMinervaUrl").value = s.minerva_url || "http://127.0.0.1:3800";
    document.getElementById("setMinervaAutoSync").checked = !!s.minerva_auto_sync;

    // System tab toggles
    document.getElementById("setStartWithWin").checked = !!s.start_with_windows;
    document.getElementById("setStartMinimized").checked = !!s.start_minimized;
    document.getElementById("setCloseToTray").checked = s.close_to_tray !== false;
    document.getElementById("setConfirmDelete").checked = s.confirm_delete !== false;
    document.getElementById("setNotifyComplete").checked = s.notify_on_complete !== false;
    document.getElementById("setCheckUpdates").checked = s.check_updates !== false;
    document.getElementById("setWindowsToasts").checked = s.windows_toast_notifications !== false;
    document.getElementById("setFloatingWidgetEnabled").checked = !!s.floating_widget_enabled;
    const opVal = Math.max(45, Math.min(100, Number(s.floating_widget_opacity) || 92));
    const opRange = document.getElementById("setFloatingWidgetOpacity");
    opRange.value = String(opVal);
    syncRangeFill(opRange);
    document.getElementById("lblFloatingWidgetOpacityVal").textContent = `${opVal}%`;
    const fwSizeSel = document.getElementById("setFloatingWidgetSize");
    if (fwSizeSel) fwSizeSel.value = s.floating_widget_size || "standard";
    const fwTop = document.getElementById("setFloatingWidgetAlwaysOnTop");
    if (fwTop) fwTop.checked = s.floating_widget_always_on_top !== false;
    const fwGraph = document.getElementById("setFloatingWidgetShowGraph");
    if (fwGraph) fwGraph.checked = s.floating_widget_show_graph !== false;
    const fwTopT = document.getElementById("setFloatingWidgetShowTopTorrent");
    if (fwTopT) fwTopT.checked = s.floating_widget_show_top_torrent !== false;

    const autoSnapEn = document.getElementById("setAutoSnapEnabled");
    if (autoSnapEn) autoSnapEn.checked = !!s.auto_task_snapshot_enabled;
    const autoSnapOnExit = document.getElementById("setAutoSnapOnExit");
    if (autoSnapOnExit) autoSnapOnExit.checked = s.auto_task_snapshot_on_exit !== false;
    const autoSnapDir = document.getElementById("setAutoSnapDir");
    if (autoSnapDir) autoSnapDir.value = s.auto_task_snapshot_dir || "";
    const autoSnapHours = document.getElementById("setAutoSnapIntervalHours");
    if (autoSnapHours) autoSnapHours.value = String(s.auto_task_snapshot_interval_hours ?? 24);
    const autoSnapKeep = document.getElementById("setAutoSnapKeep");
    if (autoSnapKeep) autoSnapKeep.value = String(s.auto_task_snapshot_keep ?? 5);

    updateSettingsLiveIndicators();
    syncAllDropdowns();
  }

  function openSettingsModal(tabName) {
    const modal = document.getElementById("settingsModal");
    const wasHidden = modal.classList.contains("hidden");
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
      automation: "stabAutomation",
      network: "stabNetwork",
      mobile: "stabMobile",
      minerva: "stabMinerva",
      system: "stabSystem",
      about: "spAbout"
    };
    document.querySelectorAll(".settings-panel").forEach((p) => {
      p.classList.toggle("active", p.id === tabIdMap[activeSettingsTab]);
    });
    const scroller = modal.querySelector(".settings-panels-scroll");
    if (scroller) scroller.scrollTop = 0;

    if (activeSettingsTab === "network" || wasHidden) {
      sendIpc("list_network_interfaces", {});
    }

    if (wasHidden) {
      renderSettingsModal();
      openModal("settingsModal");
    } else {
      updateSettingsLiveIndicators();
    }
  }

  function populateAddCategorySelect(selectedVal) {
    const sel = document.getElementById("addCategory");
    const prev = selectedVal !== undefined ? selectedVal : sel.value;
    const cats = getMergedCategories();
    setSafeHtml(sel, `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
      cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""));
    if (prev && cats.some((c) => c.name === prev)) {
      sel.value = prev;
    } else {
      sel.value = "";
    }
    const dd = dropdownRegistry.get(sel);
    if (dd) dd.sync();
  }

  function populateSettingsDefaultCategorySelect(selectedVal) {
    const sel = document.getElementById("setDefaultCategory");
    if (!sel) return;
    const prev = selectedVal !== undefined ? selectedVal : sel.value;
    const cats = getMergedCategories();
    setSafeHtml(sel, `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
      cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""));
    sel.value = (prev && cats.some((c) => c.name === prev)) ? prev : "";
    const dd = dropdownRegistry.get(sel);
    if (dd) dd.sync();
  }

  function normalizeRom1garRegions(arr) {
    if (Array.isArray(arr) && arr.length > 0) {
      return Array.from(new Set(arr.map((x) => String(x || "").trim().toLowerCase()).filter(Boolean)));
    }
    return DEFAULT_1GAR_REGIONS.slice();
  }

  function renderSettings1garRegionChips(regionsList) {
    const wrap = document.getElementById("setRom1garRegionChips");
    if (!wrap) return;
    const regions = (window.Storm1G1R && window.Storm1G1R.ALL_SELECTABLE_REGIONS) || [];
    const activeSet = new Set(normalizeRom1garRegions(regionsList));
    setSafeHtml(wrap, regions
      .map((r) => `<button class="region-chip one-gar-region-chip ${activeSet.has(r.key) ? "active" : ""}" data-set-rom-region="${escapeHtml(r.key)}" type="button">${escapeHtml(r.label)}</button>`)
      .join(""));
  }

  function stripSingleFileExtension(name) {
    const trimmed = String(name || "").trim();
    if (!trimmed) return "";
    const lower = trimmed.toLowerCase();
    const multiExts = [".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst"];
    for (let i = 0; i < multiExts.length; i += 1) {
      const ext = multiExts[i];
      if (lower.endsWith(ext)) {
        const stem = trimmed.slice(0, trimmed.length - ext.length);
        return stem.trim() ? stem : trimmed;
      }
    }
    if (lower.endsWith(".rar")) {
      const beforeRar = trimmed.slice(0, trimmed.length - 4);
      const dot = beforeRar.lastIndexOf(".");
      if (dot >= 0) {
        const stem = beforeRar.slice(0, dot);
        const partSeg = beforeRar.slice(dot + 1).toLowerCase();
        if (/^part[0-9]+$/.test(partSeg) && stem.trim()) {
          return stem;
        }
      }
    }
    const lastDot = trimmed.lastIndexOf(".");
    if (lastDot > 0) {
      const stem = trimmed.slice(0, lastDot);
      const ext = trimmed.slice(lastDot + 1);
      if (stem.trim() && /^[A-Za-z0-9]{1,8}$/.test(ext) && /[A-Za-z]/.test(ext)) {
        return stem;
      }
    }
    return trimmed;
  }

  function getDefaultAddFolderName(preview) {
    if (!preview || !preview.name) return "";
    const raw = String(preview.name).trim();
    if (!raw) return "";
    if (Array.isArray(preview.files) && preview.files.length === 1) {
      return stripSingleFileExtension(raw);
    }
    return raw;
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
    if (document.getElementById("setDefaultCategory")) {
      populateSettingsDefaultCategorySelect((appState && appState.settings && appState.settings.default_category) || "");
    }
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
    const baseTitle = activeAddTab === "magnet"
      ? tr("addMagnetDialogTitle", "Добавить Magnet-ссылку")
      : tr("addTorrentDialogTitle", "Добавить торрент");
    const customEl = document.getElementById("addCustomName");
    const custom = customEl ? customEl.value.trim() : "";
    const name = custom || getDefaultAddFolderName(pendingInspectPreview) || "";
    el.textContent = name ? `${baseTitle} - ${name}` : baseTitle;
  }

  function updateAddMagnetCountPill() {
    const pill = document.getElementById("addMagnetCountPill");
    const inp = document.getElementById("addMagnetInput");
    if (!pill || !inp) return;
    const lines = String(inp.value || "").split(/\r?\n/).map((s) => s.trim()).filter((s) => /^magnet:\?/i.test(s));
    if (lines.length > 1) {
      pill.textContent = tr("addMagnetCountFmt", "Ссылок: {count}").replace("{count}", String(lines.length));
      pill.classList.remove("hidden");
    } else {
      pill.classList.add("hidden");
      pill.textContent = "";
    }
  }

  function updateAddFinalPathPreview() {
    const el = document.getElementById("addFinalPathPreview");
    if (!el) return;
    const saveEl = document.getElementById("addSavePath");
    const layoutEl = document.getElementById("addContentLayout");
    const customEl = document.getElementById("addCustomName");
    const base = saveEl ? saveEl.value.trim() : "";
    const layout = layoutEl ? layoutEl.value : "subfolder";
    const folderName = (customEl && customEl.value.trim()) || getDefaultAddFolderName(pendingInspectPreview) || "";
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
      txt.textContent = tr("metadata_loaded");
    } else if (status === "loading") {
      pill.classList.add("loading");
      txt.textContent = tr("metadata_loading");
    } else if (status === "waiting") {
      txt.textContent = tr("addMagnetWaiting", "Вставьте Magnet-ссылку для загрузки метаданных");
    } else {
      txt.textContent = "-";
    }
  }

  function render1GARRegionChips() {
    const wrap = document.getElementById("addRomRegionChips");
    if (!wrap) return;
    const regions = (window.Storm1G1R && window.Storm1G1R.ALL_SELECTABLE_REGIONS) || [];
    const activeSet = new Set(selected1garRegions);
    setSafeHtml(wrap, regions
      .map((r) => `<button class="region-chip one-gar-region-chip ${activeSet.has(r.key) ? "active" : ""}" data-rom-region="${escapeHtml(r.key)}" type="button">${escapeHtml(r.label)}</button>`)
      .join(""));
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

    const presetId = (document.getElementById("addRomPreset") && document.getElementById("addRomPreset").value) || "ru-eu-us-w-jp";
    const flags = getExcludeFlagValues();
    const items = addFilesState.map((f) => ({ id: f.index, name: f.origPath, size: f.size_bytes }));

    const res = is1gar
      ? window.Storm1G1R.compute1GAR(items, Object.assign({ presetId, allowedRegions: selected1garRegions }, flags))
      : window.Storm1G1R.compute1G1R(items, Object.assign({ presetId }, flags));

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
      rootNameEl.textContent = custom || getDefaultAddFolderName(pendingInspectPreview) || tr("add_files_preview");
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

  const VFILE_SVG_CHEVRON = `<svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4l4 4-4 4"/></svg>`;
  function getVFileFolderSvg() { return renderMonolithIcon("folder", 14, "vfile-folder-icon"); }
  function getVFileFileSvg() { return renderMonolithIcon("file_doc", 13); }
  function getVFilePencilSvg() { return renderMonolithIcon("edit", 13); }
  function getVFileAddFolderSvg() { return renderMonolithIcon("folder_plus", 13); }
  function getVFileTrashSvg() { return renderMonolithIcon("trash", 13); }

  function normalizeRelPath(raw) {
    return String(raw || "")
      .replace(/\\/g, "/")
      .split("/")
      .map((seg) => seg.trim())
      .filter((seg) => seg && seg !== "." && seg !== "..")
      .join("/");
  }

  function sanitizeTreeSegment(seg) {
    return String(seg || "").replace(/[<>:"|?*\x00-\x1f]/g, "").trim();
  }

  function splitRelDirAndName(relPath) {
    const norm = normalizeRelPath(relPath);
    const idx = norm.lastIndexOf("/");
    if (idx < 0) return { dir: "", base: norm };
    return { dir: norm.slice(0, idx), base: norm.slice(idx + 1) };
  }

  function joinRelPath(dir, name) {
    const d = normalizeRelPath(dir);
    const n = normalizeRelPath(name);
    if (!d) return n;
    if (!n) return d;
    return `${d}/${n}`;
  }

  function isFolderOrDescendant(candidate, base) {
    const c = normalizeRelPath(candidate);
    const b = normalizeRelPath(base);
    if (!b) return true;
    return c === b || c.startsWith(`${b}/`);
  }

  function getAncestorFolderPaths(folderPath) {
    const norm = normalizeRelPath(folderPath);
    if (!norm) return [];
    const parts = norm.split("/");
    const out = [];
    let cur = "";
    for (let i = 0; i < parts.length; i += 1) {
      cur = cur ? `${cur}/${parts[i]}` : parts[i];
      out.push(cur);
    }
    return out;
  }

  function naturalCompareTree(a, b) {
    return String(a).localeCompare(String(b), undefined, { numeric: true, sensitivity: "base" });
  }

  function setFileCustomPath(f, newRelPath) {
    const cleanNew = normalizeRelPath(newRelPath);
    const cleanOrig = normalizeRelPath(f.origPath);
    if (cleanNew && cleanNew !== cleanOrig) {
      f.customName = cleanNew;
      renamedFilesMap.set(f.index, cleanNew);
    } else {
      f.customName = null;
      renamedFilesMap.delete(f.index);
    }
  }

  function collectAllExistingFolders() {
    const folders = new Set();
    addVirtualFolders.forEach((vp) => {
      const ancs = getAncestorFolderPaths(vp);
      for (let i = 0; i < ancs.length; i += 1) folders.add(ancs[i]);
    });
    for (let i = 0; i < addFilesState.length; i += 1) {
      const dir = splitRelDirAndName(addFilesState[i].customName || addFilesState[i].origPath).dir;
      if (dir) {
        const ancs = getAncestorFolderPaths(dir);
        for (let j = 0; j < ancs.length; j += 1) folders.add(ancs[j]);
      }
    }
    return folders;
  }

  function getUniqueFolderName(parentDir, baseLabel, excludePath) {
    const pNorm = normalizeRelPath(parentDir);
    const baseClean = sanitizeTreeSegment(baseLabel) || "Новая папка";
    const exclLower = excludePath ? normalizeRelPath(excludePath).toLowerCase() : "";
    const existingLower = new Set();
    collectAllExistingFolders().forEach((fp) => {
      const fpLower = fp.toLowerCase();
      if (exclLower && fpLower === exclLower) return;
      const { dir, base } = splitRelDirAndName(fp);
      if (dir.toLowerCase() === pNorm.toLowerCase()) {
        existingLower.add(base.toLowerCase());
      }
    });
    if (!existingLower.has(baseClean.toLowerCase())) return baseClean;
    let n = 2;
    while (existingLower.has(`${baseClean} ${n}`.toLowerCase())) {
      n += 1;
    }
    return `${baseClean} ${n}`;
  }

  function splitNameAndExtForCollision(fileName) {
    const trimmed = String(fileName || "").trim();
    const stem = stripSingleFileExtension(trimmed);
    if (stem && stem !== trimmed && trimmed.startsWith(stem)) {
      return { stem, ext: trimmed.slice(stem.length) };
    }
    return { stem: trimmed, ext: "" };
  }

  function resolveFileCollisionInFolder(targetDir, fileName, usedNamesLower) {
    const cleanName = sanitizeTreeSegment(fileName) || fileName;
    if (!usedNamesLower.has(cleanName.toLowerCase())) {
      usedNamesLower.add(cleanName.toLowerCase());
      return cleanName;
    }
    const { stem, ext } = splitNameAndExtForCollision(cleanName);
    let n = 2;
    while (true) {
      const candidate = `${stem} (${n})${ext}`;
      if (!usedNamesLower.has(candidate.toLowerCase())) {
        usedNamesLower.add(candidate.toLowerCase());
        return candidate;
      }
      n += 1;
    }
  }

  function resetAddTreeState() {
    addVirtualFolders.clear();
    addCollapsedFolders.clear();
    addSelectedRowIndices.clear();
    lastSelectedFileIdx = null;
    editingFileIndex = null;
    editingFolderPath = null;
    inlineRenameNeedsFocus = false;
    addVisibleTreeRows = [];
    addDragPayload = null;
    closeRootRename(false);
    clearAllDropHighlights();
    const ghost = document.getElementById("addDragGhost");
    if (ghost) ghost.classList.add("hidden");
    updateAddMultiSelBar();
  }

  function clearAllDropHighlights() {
    const rootEl = document.getElementById("vfileRootRow");
    if (rootEl) rootEl.classList.remove("is-drop-target");
    const vp = document.getElementById("vfileViewport");
    if (vp) vp.classList.remove("is-drop-root");
    const canvas = document.getElementById("vfileCanvas");
    if (canvas) {
      canvas.querySelectorAll(".is-drop-target, .is-dragging").forEach((el) => {
        el.classList.remove("is-drop-target");
      });
    }
  }

  function updateAddMultiSelBar() {
    const bar = document.getElementById("addMultiSelBar");
    const txt = document.getElementById("addMultiSelText");
    if (!bar || !txt) return;
    const count = addSelectedRowIndices.size;
    if (count >= 2) {
      txt.textContent = tr("addMultiSelectedHint", "Выбрано файлов: {count} (перетащите в папку)")
        .replace("{count}", formatNumber(count));
      bar.classList.remove("hidden");
    } else {
      bar.classList.add("hidden");
      txt.textContent = "";
    }
  }

  function updateRowSelectionClassesInPlace() {
    const canvas = document.getElementById("vfileCanvas");
    if (!canvas) return;
    canvas.querySelectorAll(".vfile-row").forEach((el) => {
      const idx = parseInt(el.getAttribute("data-vfile-idx"), 10);
      el.classList.toggle("is-row-selected", addSelectedRowIndices.has(idx));
    });
  }

  function rebuildAddVisibleTreeRows() {
    const q = addFileFilterQuery.trim().toLowerCase();
    const hasFilter = q.length > 0;
    const nodes = new Map();

    const makeNode = (path, name, parent, depth) => ({
      path,
      name,
      parent,
      depth,
      childFolders: [],
      childFolderSet: new Set(),
      childFiles: [],
      descFileIndices: [],
      selectedCount: 0,
      totalCount: 0,
      selectedBytes: 0,
      uniformPrio: null,
      hasPrioConflict: false
    });

    nodes.set("", makeNode("", "", null, -1));

    const ensureFolder = (folderPath) => {
      const norm = normalizeRelPath(folderPath);
      if (!norm) return nodes.get("");
      const existing = nodes.get(norm);
      if (existing) return existing;
      const parts = norm.split("/");
      let cur = "";
      let parentNode = nodes.get("");
      for (let i = 0; i < parts.length; i += 1) {
        cur = cur ? `${cur}/${parts[i]}` : parts[i];
        let node = nodes.get(cur);
        if (!node) {
          node = makeNode(cur, parts[i], parentNode.path, i);
          nodes.set(cur, node);
          if (!parentNode.childFolderSet.has(cur)) {
            parentNode.childFolderSet.add(cur);
            parentNode.childFolders.push(cur);
          }
        }
        parentNode = node;
      }
      return parentNode;
    };

    const matchedFiles = [];
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      const rel = normalizeRelPath(f.customName || f.origPath || "");
      const { dir, base } = splitRelDirAndName(rel);
      if (hasFilter && !rel.toLowerCase().includes(q) && !base.toLowerCase().includes(q)) {
        continue;
      }
      matchedFiles.push(f);
      const pNode = ensureFolder(dir);
      pNode.childFiles.push({ file: f, baseName: base, dir });
    }

    addVirtualFolders.forEach((vp) => {
      const norm = normalizeRelPath(vp);
      if (!norm) return;
      if (hasFilter && !norm.toLowerCase().includes(q)) return;
      ensureFolder(norm);
    });

    addFilteredFiles = matchedFiles;

    // Iterative post-order aggregation (safe for arbitrary nesting depth)
    const order = [];
    const stack = [""];
    while (stack.length > 0) {
      const p = stack.pop();
      order.push(p);
      const node = nodes.get(p);
      for (let i = 0; i < node.childFolders.length; i += 1) {
        stack.push(node.childFolders[i]);
      }
    }

    for (let i = order.length - 1; i >= 0; i -= 1) {
      const node = nodes.get(order[i]);
      let selCount = 0;
      let totCount = 0;
      let selBytes = 0;
      let uPrio = null;
      let conflict = false;
      const descIndices = [];

      for (let j = 0; j < node.childFiles.length; j += 1) {
        const f = node.childFiles[j].file;
        descIndices.push(f.index);
        totCount += 1;
        if (f.checked && f.priority > 0) {
          selCount += 1;
          selBytes += f.size_bytes;
        }
        if (uPrio === null) uPrio = f.priority;
        else if (uPrio !== f.priority) conflict = true;
      }

      for (let j = 0; j < node.childFolders.length; j += 1) {
        const ch = nodes.get(node.childFolders[j]);
        for (let k = 0; k < ch.descFileIndices.length; k += 1) {
          descIndices.push(ch.descFileIndices[k]);
        }
        totCount += ch.totalCount;
        selCount += ch.selectedCount;
        selBytes += ch.selectedBytes;
        if (ch.totalCount > 0) {
          if (ch.hasPrioConflict) {
            conflict = true;
          } else if (uPrio === null) {
            uPrio = ch.uniformPrio;
          } else if (uPrio !== ch.uniformPrio) {
            conflict = true;
          }
        }
      }

      node.descFileIndices = descIndices;
      node.selectedCount = selCount;
      node.totalCount = totCount;
      node.selectedBytes = selBytes;
      node.uniformPrio = conflict ? null : uPrio;
      node.hasPrioConflict = conflict;
    }

    const rows = [];
    const emitNode = (nodePath) => {
      const node = nodes.get(nodePath);
      if (node.childFolders.length > 1) {
        node.childFolders.sort((a, b) => naturalCompareTree(nodes.get(a).name, nodes.get(b).name));
      }
      for (let i = 0; i < node.childFolders.length; i += 1) {
        const cp = node.childFolders[i];
        const ch = nodes.get(cp);
        const isExpanded = hasFilter || !addCollapsedFolders.has(cp);
        rows.push({
          kind: "folder",
          path: ch.path,
          name: ch.name,
          depth: ch.depth,
          isExpanded,
          isEmpty: ch.totalCount === 0,
          fileIndices: ch.descFileIndices,
          selectedCount: ch.selectedCount,
          totalCount: ch.totalCount,
          selectedBytes: ch.selectedBytes,
          uniformPrio: ch.uniformPrio,
          hasPrioConflict: ch.hasPrioConflict
        });
        if (isExpanded) {
          emitNode(cp);
        }
      }
      // Sort files lazily only for expanded folders (keeps 11,170-file packs instantaneous)
      if (node.childFiles.length > 1) {
        node.childFiles.sort((a, b) => naturalCompareTree(a.baseName, b.baseName));
      }
      const fileDepth = node.depth + 1;
      for (let i = 0; i < node.childFiles.length; i += 1) {
        const item = node.childFiles[i];
        addVisibleFileRowPosByIdx.set(item.file.index, rows.length);
        rows.push({
          kind: "file",
          file: item.file,
          index: item.file.index,
          baseName: item.baseName,
          dir: item.dir,
          depth: fileDepth
        });
      }
    };

    addVisibleFileRowPosByIdx.clear();
    emitNode("");
    addVisibleTreeRows = rows;
  }

  function renderVirtualFiles() {
    const viewport = document.getElementById("vfileViewport");
    const canvas = document.getElementById("vfileCanvas");
    if (!viewport || !canvas) return;

    const total = addVisibleTreeRows.length;
    if (total === 0) {
      canvas.style.height = "140px";
      const emptyMsg = (addFilesState.length === 0 && addVirtualFolders.size === 0)
        ? trEx("no_files_loaded")
        : trEx("no_files_matching");
      setSafeHtml(canvas, `<div class="empty-inline" style="padding:28px 16px;text-align:center;">${escapeHtml(emptyMsg)}</div>`);
      return;
    }

    canvas.style.height = `${total * VFILE_ROW_HEIGHT}px`;
    const scrollTop = viewport.scrollTop || 0;
    const viewH = viewport.clientHeight || 340;
    const startIdx = Math.max(0, Math.floor(scrollTop / VFILE_ROW_HEIGHT) - 4);
    const endIdx = Math.min(total, Math.ceil((scrollTop + viewH) / VFILE_ROW_HEIGHT) + 6);

    const renFileTip = escapeHtml(tr("addRenameFileTip", "Переименовать файл"));
    const renFolderTip = escapeHtml(tr("addRenameFolderTip", "Переименовать папку"));
    const subFolderTip = escapeHtml(tr("addSubfolderTip", "Создать подпапку"));
    const delFolderTip = escapeHtml(tr("addDeleteEmptyFolderTip", "Удалить пустую папку"));

    const draggingFiles = addDragPayload && addDragPayload.kind === "files" ? new Set(addDragPayload.indices) : null;
    const draggingFolder = addDragPayload && addDragPayload.kind === "folder" ? addDragPayload.path : null;

    const chunks = [];
    const indeterminatePaths = [];

    for (let i = startIdx; i < endIdx; i += 1) {
      const row = addVisibleTreeRows[i];
      if (row.kind === "folder") {
        const isEditing = editingFolderPath === row.path;
        const isDragging = draggingFolder === row.path;
        const pathEsc = escapeHtml(row.path);
        const chkAttr = row.isEmpty
          ? "disabled"
          : (row.selectedCount === row.totalCount ? "checked" : "");
        if (!row.isEmpty && row.selectedCount > 0 && row.selectedCount < row.totalCount) {
          indeterminatePaths.push(row.path);
        }
        const nameHtml = isEditing
          ? `<input class="vfile-rename-input" type="text" data-vfolder-rename-input="${pathEsc}" value="${escapeHtml(row.name)}"/>`
          : `<span class="vfile-folder-name" data-storm-tip="${pathEsc}">${escapeHtml(row.name)}</span>`;
        const metaText = row.isEmpty
          ? "0"
          : `${formatNumber(row.selectedCount)}/${formatNumber(row.totalCount)}`;
        const pm = row.isEmpty
          ? null
          : (row.hasPrioConflict ? { cls: "", label: tr("prio_normal") } : getPriorityMeta(row.uniformPrio ?? 1));
        const prioHtml = row.isEmpty
          ? ""
          : `<button class="vfile-prio-btn vfile-folder-prio-btn ${pm.cls}" type="button" data-vfolder-prio="${pathEsc}">${escapeHtml(pm.label)}</button>`;
        const delBtnHtml = row.isEmpty
          ? `<button class="vfile-folder-del-btn" type="button" data-vfolder-del="${pathEsc}" data-storm-tip="${delFolderTip}">${getVFileTrashSvg()}</button>`
          : "";

        chunks.push(`
          <div class="vfile-folder-row${isDragging ? " is-dragging" : ""}" style="top:${i * VFILE_ROW_HEIGHT}px;--depth:${row.depth};" data-vfolder-path="${pathEsc}" draggable="${isEditing ? "false" : "true"}">
            <div class="vfile-folder-main">
              <button class="vfile-chevron${row.isExpanded ? " is-open" : ""}" type="button" data-vfolder-toggle="${pathEsc}" aria-label="Toggle folder">${VFILE_SVG_CHEVRON}</button>
              <input class="storm-checkbox" type="checkbox" data-vfolder-chk="${pathEsc}" ${chkAttr}/>
              ${getVFileFolderSvg()}
              ${nameHtml}
              <span class="vfile-folder-meta">${escapeHtml(metaText)}</span>
              <div class="vfile-folder-actions">
                <button class="vfile-folder-rename-btn" type="button" data-vfolder-rename="${pathEsc}" data-storm-tip="${renFolderTip}">${getVFilePencilSvg()}</button>
                <button class="vfile-folder-add-btn" type="button" data-vfolder-add="${pathEsc}" data-storm-tip="${subFolderTip}">${getVFileAddFolderSvg()}</button>
                ${delBtnHtml}
              </div>
            </div>
            <span class="vfile-size">${escapeHtml(row.isEmpty ? "-" : formatBytes(row.selectedBytes))}</span>
            <span class="vfile-prio-cell">${prioHtml}</span>
          </div>`);
      } else {
        const f = row.file;
        const fullPath = normalizeRelPath(f.customName || f.origPath || "");
        const pm = getPriorityMeta(f.priority);
        const isEditing = editingFileIndex === f.index;
        const isSelected = addSelectedRowIndices.has(f.index);
        const isDragging = draggingFiles ? draggingFiles.has(f.index) : false;
        const clsList = ["vfile-row"];
        if (!(f.checked && f.priority > 0)) clsList.push("unchecked");
        if (isSelected) clsList.push("is-row-selected");
        if (isDragging) clsList.push("is-dragging");
        const nameHtml = isEditing
          ? `<input class="vfile-rename-input" type="text" data-vfile-rename-input="${f.index}" value="${escapeHtml(row.baseName)}"/>`
          : `<span class="vfile-name" data-storm-tip="${escapeHtml(fullPath)}">${escapeHtml(row.baseName)}</span>`;

        chunks.push(`
          <div class="${clsList.join(" ")}" style="top:${i * VFILE_ROW_HEIGHT}px;--depth:${row.depth};" data-vfile-idx="${f.index}" draggable="${isEditing ? "false" : "true"}">
            <div class="vfile-main">
              <input class="storm-checkbox" type="checkbox" data-vfile-chk="${f.index}" ${f.checked && f.priority > 0 ? "checked" : ""}/>
              <button class="vfile-rename-btn" type="button" data-vfile-rename="${f.index}" data-storm-tip="${renFileTip}">${getVFilePencilSvg()}</button>
              ${getVFileFileSvg()}
              ${nameHtml}
            </div>
            <span class="vfile-size">${escapeHtml(formatBytes(f.size_bytes))}</span>
            <span class="vfile-prio-cell">
              <button class="vfile-prio-btn ${pm.cls}" type="button" data-vfile-prio="${f.index}">${escapeHtml(pm.label)}</button>
            </span>
          </div>`);
      }
    }

    setSafeHtml(canvas, chunks.join(""));

    if (indeterminatePaths.length > 0) {
      const indSet = new Set(indeterminatePaths);
      canvas.querySelectorAll("[data-vfolder-chk]").forEach((chk) => {
        if (indSet.has(chk.getAttribute("data-vfolder-chk"))) {
          chk.indeterminate = true;
        }
      });
    }

    if (inlineRenameNeedsFocus) {
      let targetInp = null;
      if (editingFileIndex !== null) {
        targetInp = canvas.querySelector(`[data-vfile-rename-input="${editingFileIndex}"]`);
      } else if (editingFolderPath !== null && editingFolderPath !== "__ROOT__") {
        const inputs = canvas.querySelectorAll("[data-vfolder-rename-input]");
        for (let i = 0; i < inputs.length; i += 1) {
          if (inputs[i].getAttribute("data-vfolder-rename-input") === editingFolderPath) {
            targetInp = inputs[i];
            break;
          }
        }
      }
      if (targetInp) {
        inlineRenameNeedsFocus = false;
        targetInp.focus();
        const val = targetInp.value || "";
        if (editingFileIndex !== null) {
          const stem = stripSingleFileExtension(val);
          if (stem && stem !== val && val.startsWith(stem)) {
            targetInp.setSelectionRange(0, stem.length);
          } else {
            targetInp.select();
          }
        } else {
          targetInp.select();
        }
      }
    }
  }

  function applyAddFileFilter() {
    rebuildAddVisibleTreeRows();
    const viewport = document.getElementById("vfileViewport");
    if (viewport && viewport.scrollTop > Math.max(0, addVisibleTreeRows.length * VFILE_ROW_HEIGHT - (viewport.clientHeight || 340))) {
      viewport.scrollTop = 0;
    }
    renderVirtualFiles();
  }

  function refreshAddFilesUi() {
    applyAddFileFilter();
    updateAddMultiSelBar();
    updateAddSelectedStats();
  }

  function openInlineFileRename(fileIdx) {
    closeRootRename(false);
    editingFolderPath = null;
    editingFileIndex = fileIdx;
    inlineRenameNeedsFocus = true;
    renderVirtualFiles();
  }

  function openInlineFolderRename(folderPath) {
    const norm = normalizeRelPath(folderPath);
    if (!norm) {
      openRootRename();
      return;
    }
    closeRootRename(false);
    editingFileIndex = null;
    editingFolderPath = norm;
    inlineRenameNeedsFocus = true;
    renderVirtualFiles();
  }

  function openRootRename() {
    const nameEl = document.getElementById("vfileRootName");
    const inp = document.getElementById("vfileRootRenameInput");
    const customEl = document.getElementById("addCustomName");
    if (!nameEl || !inp || !customEl) return;
    editingFileIndex = null;
    editingFolderPath = "__ROOT__";
    rootRenameOriginalVal = customEl.value;
    const prefill = customEl.value.trim() || getDefaultAddFolderName(pendingInspectPreview) || "";
    inp.value = prefill;
    nameEl.classList.add("hidden");
    inp.classList.remove("hidden");
    inp.focus();
    inp.select();
  }

  function closeRootRename(commit) {
    const nameEl = document.getElementById("vfileRootName");
    const inp = document.getElementById("vfileRootRenameInput");
    const customEl = document.getElementById("addCustomName");
    if (editingFolderPath === "__ROOT__") {
      editingFolderPath = null;
    }
    if (!nameEl || !inp || !customEl) return;
    if (!inp.classList.contains("hidden")) {
      if (commit) {
        const cleaned = sanitizeTreeSegment(inp.value);
        const defName = getDefaultAddFolderName(pendingInspectPreview);
        customEl.value = (cleaned && cleaned !== defName) ? cleaned : "";
      } else {
        customEl.value = rootRenameOriginalVal;
      }
      inp.classList.add("hidden");
      nameEl.classList.remove("hidden");
      updateAddModalTitle();
      updateAddFinalPathPreview();
      updateAddSelectedStats();
    }
  }

  function commitInlineFileRename(fileIdx, newVal) {
    const f = addFilesByIndex.get(fileIdx);
    editingFileIndex = null;
    inlineRenameNeedsFocus = false;
    if (f) {
      const raw = String(newVal || "").trim();
      if (raw) {
        let nextRel;
        if (raw.includes("/") || raw.includes("\\")) {
          nextRel = normalizeRelPath(raw);
        } else {
          const curDir = splitRelDirAndName(f.customName || f.origPath).dir;
          const cleanBase = sanitizeTreeSegment(raw);
          nextRel = cleanBase ? joinRelPath(curDir, cleanBase) : "";
        }
        if (nextRel) {
          setFileCustomPath(f, nextRel);
        }
      }
    }
    refreshAddFilesUi();
  }

  function renameFolderSubtree(oldPath, newPath) {
    const oldNorm = normalizeRelPath(oldPath);
    const newNorm = normalizeRelPath(newPath);
    if (!oldNorm || !newNorm || oldNorm === newNorm) return 0;
    if (isFolderOrDescendant(newNorm, oldNorm) && newNorm !== oldNorm) return 0;

    let movedFiles = 0;
    for (let i = 0; i < addFilesState.length; i += 1) {
      const f = addFilesState[i];
      const curRel = normalizeRelPath(f.customName || f.origPath);
      const { dir, base } = splitRelDirAndName(curRel);
      if (dir === oldNorm || dir.startsWith(`${oldNorm}/`)) {
        const suffix = dir.slice(oldNorm.length);
        const nextDir = `${newNorm}${suffix}`;
        setFileCustomPath(f, joinRelPath(nextDir, base));
        movedFiles += 1;
      }
    }

    const nextVirtual = new Set();
    addVirtualFolders.forEach((vp) => {
      const norm = normalizeRelPath(vp);
      if (norm === oldNorm || norm.startsWith(`${oldNorm}/`)) {
        nextVirtual.add(`${newNorm}${norm.slice(oldNorm.length)}`);
      } else {
        nextVirtual.add(norm);
      }
    });
    addVirtualFolders = nextVirtual;

    const nextCollapsed = new Set();
    addCollapsedFolders.forEach((cp) => {
      const norm = normalizeRelPath(cp);
      if (norm === oldNorm || norm.startsWith(`${oldNorm}/`)) {
        nextCollapsed.add(`${newNorm}${norm.slice(oldNorm.length)}`);
      } else {
        nextCollapsed.add(norm);
      }
    });
    addCollapsedFolders = nextCollapsed;
    return movedFiles;
  }

  function commitInlineFolderRename(oldPath, newVal) {
    const oldNorm = normalizeRelPath(oldPath);
    editingFolderPath = null;
    inlineRenameNeedsFocus = false;
    const raw = String(newVal || "").trim();
    if (!oldNorm || !raw) {
      refreshAddFilesUi();
      return;
    }
    let nextNorm;
    if (raw.includes("/") || raw.includes("\\")) {
      nextNorm = normalizeRelPath(raw);
    } else {
      const parentDir = splitRelDirAndName(oldNorm).dir;
      const cleanSeg = sanitizeTreeSegment(raw);
      nextNorm = cleanSeg ? joinRelPath(parentDir, cleanSeg) : "";
    }
    if (nextNorm && nextNorm !== oldNorm && !(isFolderOrDescendant(nextNorm, oldNorm) && nextNorm !== oldNorm)) {
      renameFolderSubtree(oldNorm, nextNorm);
    }
    refreshAddFilesUi();
  }

  function createNewVirtualFolder(parentDir) {
    const pNorm = normalizeRelPath(parentDir);
    const defaultBase = tr("addFolderDefaultName", "Новая папка");
    const uniqueName = getUniqueFolderName(pNorm, defaultBase);
    const fullPath = joinRelPath(pNorm, uniqueName);
    addVirtualFolders.add(fullPath);

    // Expand parent and ancestors so new folder is immediately visible
    getAncestorFolderPaths(pNorm).forEach((anc) => addCollapsedFolders.delete(anc));
    addCollapsedFolders.delete(fullPath);

    if (addFileFilterQuery.trim().length > 0 && !fullPath.toLowerCase().includes(addFileFilterQuery.trim().toLowerCase())) {
      addFileFilterQuery = "";
      const filterEl = document.getElementById("addFileFilterInput");
      if (filterEl) filterEl.value = "";
    }

    closeRootRename(false);
    editingFileIndex = null;
    editingFolderPath = fullPath;
    inlineRenameNeedsFocus = true;
    rebuildAddVisibleTreeRows();

    const rowPos = addVisibleTreeRows.findIndex((r) => r.kind === "folder" && r.path === fullPath);
    const viewport = document.getElementById("vfileViewport");
    if (viewport && rowPos >= 0) {
      const top = rowPos * VFILE_ROW_HEIGHT;
      const viewH = viewport.clientHeight || 340;
      if (top < viewport.scrollTop || top + VFILE_ROW_HEIGHT > viewport.scrollTop + viewH) {
        viewport.scrollTop = Math.max(0, top - Math.floor(viewH / 2) + VFILE_ROW_HEIGHT);
      }
    }
    renderVirtualFiles();
  }

  function performAddTreeMove(payload, targetDir) {
    if (!payload) return;
    const dest = normalizeRelPath(targetDir);
    let movedCount = 0;

    if (payload.kind === "files") {
      const indices = Array.isArray(payload.indices) ? payload.indices : [];
      if (indices.length === 0) return;
      const movingSet = new Set(indices);
      const usedLower = new Set();

      for (let i = 0; i < addFilesState.length; i += 1) {
        const f = addFilesState[i];
        if (movingSet.has(f.index)) continue;
        const { dir, base } = splitRelDirAndName(f.customName || f.origPath);
        if (dir.toLowerCase() === dest.toLowerCase()) {
          usedLower.add(base.toLowerCase());
        }
      }

      for (let i = 0; i < indices.length; i += 1) {
        const f = addFilesByIndex.get(indices[i]);
        if (!f) continue;
        const { dir, base } = splitRelDirAndName(f.customName || f.origPath);
        if (dir.toLowerCase() === dest.toLowerCase()) continue;
        const uniqueBase = resolveFileCollisionInFolder(dest, base, usedLower);
        setFileCustomPath(f, joinRelPath(dest, uniqueBase));
        movedCount += 1;
      }
      if (movedCount > 0) {
        getAncestorFolderPaths(dest).forEach((anc) => addCollapsedFolders.delete(anc));
      }
    } else if (payload.kind === "folder") {
      const src = normalizeRelPath(payload.path);
      if (!src || isFolderOrDescendant(dest, src)) return;
      const srcName = splitRelDirAndName(src).base;
      const uniqueName = getUniqueFolderName(dest, srcName, src);
      const newPath = joinRelPath(dest, uniqueName);
      if (newPath === src) return;
      movedCount = renameFolderSubtree(src, newPath);
      if (movedCount === 0 && addVirtualFolders.has(newPath)) {
        movedCount = 1;
      }
      getAncestorFolderPaths(dest).forEach((anc) => addCollapsedFolders.delete(anc));
      addCollapsedFolders.delete(newPath);
    }

    if (movedCount > 0 && typeof window.__stormToast === "function") {
      window.__stormToast("success", tr("addMovedFilesToast", "Перемещено файлов: {count}").replace("{count}", formatNumber(movedCount)));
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
      tags: Array.isArray(s.default_tags) ? s.default_tags : [],
      only_files: null,
      sequential: !!s.sequential_default,
      first_last_piece: s.first_last_piece_default !== false,
      skip_checking: !!s.default_skip_checking,
      content_layout: s.default_content_layout || "subfolder",
      stop_condition: s.default_stop_condition || "none",
      add_to_top_of_queue: !!s.default_add_to_top_of_queue,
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
      setSafeHtml(row, "");
      return;
    }
    row.classList.remove("hidden");
    setSafeHtml(row, `<span class="form-label" style="margin-right:2px;">${escapeHtml(tr("recent_folders_label"))}:</span>` +
      recent.slice(0, 6).map((p) => {
        const active = cur && cur === String(p).trim().toLowerCase();
        const parts = String(p).split(/[\\/]+/).filter(Boolean);
        const label = parts.length > 1 ? `...\\${parts.slice(-2).join("\\")}` : p;
        return `<button class="recent-path-chip ${active ? "active" : ""}" data-recent-path="${escapeHtml(p)}" type="button" data-storm-tip="${escapeHtml(p)}">${escapeHtml(label)}</button>`;
      }).join(""));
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
    addFilesByIndex.clear();
    addFilteredFiles = [];
    renamedFilesMap.clear();
    resetAddTreeState();
    lastRomFilterStats = null;
    lastInspectedMagnet = "";
    clearTimeout(magnetInspectTimer);
    closeModalAnimated(modal);
  }

  function openAddModal(tab, prefillUrl, sourcePath, dedicated) {
    activeAddTab = tab || "magnet";
    addModalDedicatedMode = dedicated !== false;
    pendingInspectPreview = null;
    pendingTorrentBase64 = null;
    addModalSourcePath = sourcePath || "";
    addFileFilterQuery = "";
    addFilesState = [];
    addFilesByIndex.clear();
    addFilteredFiles = [];
    renamedFilesMap.clear();
    resetAddTreeState();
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

    const s = (appState && appState.settings) || {};
    const romMode = String(s.default_rom_filter_mode || "off").toLowerCase();
    document.getElementById("chkRom1G1R").checked = romMode === "1g1r";
    document.getElementById("chkRom1GAR").checked = romMode === "1gar";
    document.getElementById("addRomPreset").value = s.default_rom_region_preset || "ru-eu-us-w-jp";
    document.getElementById("addRomRegionsRow").classList.toggle("hidden", romMode !== "1gar");
    document.getElementById("addRomSavingsBadge").classList.add("hidden");
    document.getElementById("chkRomHideBeta").checked = s.default_rom_exclude_beta !== false;
    document.getElementById("chkRomHideProto").checked = s.default_rom_exclude_proto !== false;
    document.getElementById("chkRomHideDemo").checked = s.default_rom_exclude_demo !== false;
    document.getElementById("chkRomHideSample").checked = s.default_rom_exclude_sample !== false;
    document.getElementById("chkRomHideUnl").checked = s.default_rom_exclude_unl !== false;
    document.getElementById("chkRomHidePirate").checked = s.default_rom_exclude_pirate !== false;
    document.getElementById("chkRomHideBios").checked = s.default_rom_exclude_bios !== false;
    selected1garRegions = normalizeRom1garRegions(s.default_rom_1gar_regions);

    if (addTagPicker) {
      addTagPicker.setTags(Array.isArray(s.default_tags) ? s.default_tags : []);
    }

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
    document.getElementById("addTopOfQueue").checked = !!s.default_add_to_top_of_queue;
    document.getElementById("addSequential").checked = !!s.sequential_default;
    document.getElementById("addFirstLast").checked = s.first_last_piece_default !== false;
    document.getElementById("addSkipChecking").checked = !!s.default_skip_checking;
    document.getElementById("addStopCondition").value = s.default_stop_condition || "none";
    document.getElementById("addContentLayout").value = s.default_content_layout || "subfolder";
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
    openModal("addModal");

    updateAddMagnetCountPill();
    if (activeAddTab === "magnet") {
      const magEl = document.getElementById("addMagnetInput");
      magEl.focus();
      const firstLine = String(prefillUrl || "").split(/\r?\n/).map((s) => s.trim()).find((s) => /^magnet:\?/i.test(s));
      if (firstLine) {
        inspectMagnetUrl(firstLine, true);
      } else {
        updateAddMetaStatus("waiting");
        sendIpc("read_clipboard", {});
      }
    }
  }

  function switchAddModalTab(tab) {
    activeAddTab = tab;
    const modal = document.getElementById("addModal");
    if (modal) {
      modal.classList.toggle("add-mode-file", tab === "file");
      modal.classList.toggle("add-mode-magnet", tab === "magnet");
    }
    const switcher = document.getElementById("addSourceSwitcher");
    if (switcher) switcher.classList.toggle("hidden", addModalDedicatedMode);
    document.querySelectorAll("[data-add-tab]").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-add-tab") === tab);
    });
    document.getElementById("addTabMagnet").classList.toggle("hidden", tab !== "magnet");
    document.getElementById("addTabFile").classList.toggle("hidden", tab !== "file");
    updateAddModalTitle();
  }

  function renderAddPreview(preview) {
    pendingInspectPreview = preview;
    if (preview && preview.source_path && !addModalSourcePath) {
      addModalSourcePath = preview.source_path;
      updateAddDeleteSourceUi();
    }
    renamedFilesMap.clear();
    resetAddTreeState();
    const files = (preview && Array.isArray(preview.files)) ? preview.files : [];
    addFilesByIndex.clear();
    addFilesState = files.map((f, idx) => {
      const origPath = f.relative_path || f.name || `file_${idx}`;
      const entry = {
        index: typeof f.index === "number" ? f.index : idx,
        origPath,
        name: f.name || origPath,
        size_bytes: Number(f.size_bytes || 0),
        checked: true,
        priority: 1,
        customName: null
      };
      addFilesByIndex.set(entry.index, entry);
      return entry;
    });

    // Auto-collapse folders for large packs (> 200 files) so 11,170-file collections stay 60 FPS
    if (addFilesState.length > 200) {
      collectAllExistingFolders().forEach((fp) => addCollapsedFolders.add(fp));
    }

    updateAddModalTitle();
    updateAddFinalPathPreview();
    updateAddInfoGrid(preview);
    updateAddMetaStatus(preview ? "loaded" : "idle");

    if (addFilesState.length > 1 && (document.getElementById("chkRom1G1R").checked || document.getElementById("chkRom1GAR").checked)) {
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
    openModal("confirmDeleteModal");
  }

  function openActionModal(mode, hash, extra) {
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (!t) return;
    document.getElementById("renameMode").value = mode;
    document.getElementById("renameHash").value = hash;
    document.getElementById("renameOldVal").value = (extra && (extra.oldPath || extra.oldUrl)) || "";
    document.getElementById("renameFileIdx").value = (extra && extra.fileIdx != null) ? String(extra.fileIdx) : "";
    const textGrp = document.getElementById("renameTextGroup");
    const selGrp = document.getElementById("renameSelectGroup");
    const tagGrp = document.getElementById("renameTagGroup");
    const trkGrp = document.getElementById("renameTrackersGroup");
    const input = document.getElementById("renameInput");
    const trkArea = document.getElementById("renameTrackersTextarea");

    textGrp.classList.add("hidden");
    selGrp.classList.add("hidden");
    tagGrp.classList.add("hidden");
    if (trkGrp) trkGrp.classList.add("hidden");

    if (mode === "set_category") {
      document.getElementById("renameModalTitle").textContent = trEx("set_category");
      selGrp.classList.remove("hidden");
      const cats = (appState && appState.categories) || [];
      const sel = document.getElementById("renameCategorySelect");
      setSafeHtml(sel, `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
        cats.map((c) => `<option value="${escapeHtml(c.name)}" ${t.category === c.name ? "selected" : ""}>${escapeHtml(c.name)}</option>`).join(""));
      const dd = dropdownRegistry.get(sel);
      if (dd) dd.sync();
    } else if (mode === "add_tag") {
      document.getElementById("renameModalTitle").textContent = trEx("edit_tags");
      tagGrp.classList.remove("hidden");
      editTagInitialTags = (t.tags || []).slice();
      if (editTagPicker) editTagPicker.setTags(editTagInitialTags);
    } else if (mode === "add_trackers") {
      document.getElementById("renameModalTitle").textContent = trEx("add_trackers_title");
      if (trkGrp) trkGrp.classList.remove("hidden");
      if (trkArea) trkArea.value = "";
    } else if (mode === "rename_file") {
      document.getElementById("renameModalTitle").textContent = tr("renameFileTitle", "Переименовать файл");
      document.getElementById("renameFieldLabel").textContent = tr("renamePathLabel", "Относительный путь");
      textGrp.classList.remove("hidden");
      input.value = (extra && extra.oldPath) || "";
    } else if (mode === "rename_folder") {
      document.getElementById("renameModalTitle").textContent = tr("renameFolderTitle", "Переименовать папку");
      document.getElementById("renameFieldLabel").textContent = tr("renamePathLabel", "Относительный путь");
      textGrp.classList.remove("hidden");
      input.value = (extra && extra.oldPath) || "";
    } else if (mode === "edit_tracker") {
      document.getElementById("renameModalTitle").textContent = tr("editTrackerTitle", "Изменить URL трекера");
      document.getElementById("renameFieldLabel").textContent = tr("trackerUrlLabel", "URL трекера");
      textGrp.classList.remove("hidden");
      input.value = (extra && extra.oldUrl) || "";
    } else {
      document.getElementById("renameModalTitle").textContent = trEx("rename");
      document.getElementById("renameFieldLabel").textContent = tr("col_name");
      textGrp.classList.remove("hidden");
      input.value = t.name || "";
    }
    openModal("renameModal");
    if (!textGrp.classList.contains("hidden")) {
      input.focus();
      input.select();
    } else if (mode === "add_trackers" && trkArea) {
      trkArea.focus();
    }
  }

  // =========================================================================
  // New 2.0.0 Modals: Torrent Creator, RSS Feeds & Rules, Lifetime Stats
  // =========================================================================

  function populateSelectCategories(selectId, currentVal) {
    const sel = document.getElementById(selectId);
    if (!sel) return;
    const prev = currentVal !== undefined ? currentVal : sel.value;
    const cats = getMergedCategories();
    setSafeHtml(sel, `<option value="">${escapeHtml(tr("cat_none"))}</option>` +
      cats.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""));
    sel.value = prev && cats.some((c) => c.name === prev) ? prev : "";
    const dd = dropdownRegistry.get(sel);
    if (dd) dd.sync();
  }

  function openCreateTorrentModal() {
    populateSelectCategories("createCategory");
    const trkEl = document.getElementById("createTrackers");
    if (trkEl && !trkEl.value.trim() && appState && appState.settings && Array.isArray(appState.settings.extra_trackers)) {
      trkEl.value = appState.settings.extra_trackers.join("\n");
    }
    renderCreateTorrentProgress();
    openModal("createTorrentModal");
  }

  function renderCreateTorrentProgress() {
    const p = (appState && appState.create_torrent_progress) || null;
    const wrap = document.getElementById("createProgressWrap");
    const startBtn = document.getElementById("btnStartCreateTorrent");
    if (!wrap) return;
    if (!p || (!p.active && !p.done && !p.error)) {
      wrap.classList.add("hidden");
      if (startBtn) startBtn.disabled = false;
      return;
    }
    wrap.classList.remove("hidden");
    const pct = Math.min(100, Math.max(0, (Number(p.progress) || 0) * 100));
    const fill = document.getElementById("createProgressFill");
    const txt = document.getElementById("createProgressText");
    const st = document.getElementById("createProgressStatus");
    const meta = document.getElementById("createProgressMeta");
    if (fill) fill.style.width = `${pct.toFixed(1)}%`;
    if (txt) txt.textContent = `${pct.toFixed(1)}%`;
    if (startBtn) startBtn.disabled = !!p.active;
    if (p.error) {
      if (st) st.textContent = tr("state_error");
      if (meta) meta.textContent = p.error;
    } else if (p.done) {
      if (st) st.textContent = tr("createDone", "Торрент-файл создан");
      const parts = [];
      if (p.output_path) parts.push(p.output_path);
      if (p.info_hash) parts.push(`Hash: ${p.info_hash}`);
      if (meta) meta.textContent = parts.join(" | ");
    } else {
      if (st) st.textContent = tr("createHashing", "Хеширование фрагментов...");
      if (meta) {
        meta.textContent = p.total_pieces > 0
          ? `${formatNumber(p.pieces_hashed || 0)} / ${formatNumber(p.total_pieces)}`
          : "";
      }
    }
    const spEl = document.getElementById("createLiveSpeed");
    const etaEl = document.getElementById("createLiveEta");
    const pcEl = document.getElementById("createLivePieceInfo");
    if (spEl) spEl.textContent = `${tr("creatorSpeed", "Скорость")}: ${p.speed_bps ? formatSpeed(p.speed_bps) : "-"}`;
    if (etaEl) etaEl.textContent = `${tr("creatorEta", "Осталось")}: ${p.eta_secs != null ? formatEta(p.eta_secs) : "-"}`;
    if (pcEl) {
      const bits = [];
      if (p.piece_length > 0) bits.push(formatBytes(p.piece_length));
      if (p.files_count > 0) bits.push(`${formatNumber(p.files_count)} ${tr("creatorFilesCount", "Файлов")}`);
      if (p.source_bytes > 0) bits.push(formatBytes(p.source_bytes));
      pcEl.textContent = bits.length > 0 ? bits.join(" | ") : "-";
    }
  }

  function renderCreateSourceInfo(info) {
    const box = document.getElementById("createSourceSummary");
    if (!box) return;
    if (!info || (!info.total_bytes && !info.files_count)) {
      box.classList.add("hidden");
      return;
    }
    box.classList.remove("hidden");
    const szEl = document.getElementById("createSrcTotalSize");
    const cntEl = document.getElementById("createSrcFilesCount");
    const recEl = document.getElementById("createSrcRecPiece");
    if (szEl) szEl.textContent = formatBytes(info.total_bytes || 0);
    if (cntEl) cntEl.textContent = formatNumber(info.files_count || 0);
    if (recEl) recEl.textContent = info.recommended_piece_length ? formatBytes(info.recommended_piece_length) : "-";
    const outEl = document.getElementById("createOutputPath");
    if (outEl && info.default_output_path && !outEl.value.trim()) {
      outEl.value = info.default_output_path;
    }
  }

  function openRssModal() {
    populateSelectCategories("rssRuleCategory");
    renderRssModal();
    openModal("rssModal");
    sendIpc("get_rss", {});
    sendIpc("get_rss_recommendations", {});
  }

  function renderRssRecommendations() {
    const listEl = document.getElementById("rssRecsList");
    if (!listEl) return;
    const feeds = (rssStore && Array.isArray(rssStore.feeds)) ? rssStore.feeds : [];
    const existingUrls = new Set(feeds.map((f) => String(f.url || "").trim().toLowerCase()));
    if (!Array.isArray(rssRecommendations) || rssRecommendations.length === 0) {
      setSafeHtml(listEl, `<div class="card-sub">${escapeHtml(tr("rssRecEmpty", "Загрузка списка рекомендуемых RSS-лент..."))}</div>`);
      return;
    }
    setSafeHtml(listEl, rssRecommendations
      .map((rec) => {
        const url = String(rec.url || "").trim();
        const subscribed = existingUrls.has(url.toLowerCase());
        return `
          <div class="rss-rec-card">
            <div class="rss-rec-meta">
              <div class="rss-rec-name">${escapeHtml(rec.name || url)}</div>
              <div class="rss-rec-desc">${escapeHtml(rec.description || "")}</div>
              <div class="rss-rec-tags">
                ${rec.category ? `<span class="mini-chip">${escapeHtml(rec.category)}</span>` : ""}
                ${rec.lang ? `<span class="mini-chip">${escapeHtml(rec.lang)}</span>` : ""}
              </div>
            </div>
            <button class="btn-3d ${subscribed ? "btn-ghost" : "btn-primary"} btn-sm" type="button"
              data-rss-subscribe-url="${escapeHtml(url)}"
              data-rss-subscribe-name="${escapeHtml(rec.name || url)}"
              ${subscribed ? "disabled" : ""}>
              ${escapeHtml(subscribed ? tr("rssRecSubscribed", "Подписано") : tr("rssRecSubscribe", "Подписаться"))}
            </button>
          </div>`;
      })
      .join(""));
  }

  function resetRssRuleForm(rule) {
    document.getElementById("rssRuleId").value = (rule && rule.id) || "";
    document.getElementById("rssRuleName").value = (rule && rule.name) || "";
    document.getElementById("rssRuleEnabled").checked = rule ? rule.enabled !== false : true;
    document.getElementById("rssRuleMustContain").value = (rule && rule.must_contain) || "";
    document.getElementById("rssRuleMustNotContain").value = (rule && rule.must_not_contain) || "";
    document.getElementById("rssRuleUseRegex").checked = !!(rule && rule.use_regex);
    populateSelectCategories("rssRuleCategory", (rule && rule.category) || "");
    document.getElementById("rssRuleTags").value = (rule && Array.isArray(rule.tags)) ? rule.tags.join(", ") : "";
    document.getElementById("rssRuleSavePath").value = (rule && rule.save_path) || "";
    document.getElementById("rssRuleApply1g1r").checked = !!(rule && rule.apply_1g1r);
    const romSel = document.getElementById("rssRuleRomMode");
    if (romSel) {
      romSel.value = (rule && rule.rom_mode) || "1g1r";
      const dd = dropdownRegistry.get(romSel);
      if (dd) dd.sync();
    }
    document.getElementById("rssRulePaused").checked = !!(rule && rule.paused);
    const selectedFeeds = new Set((rule && Array.isArray(rule.feed_ids)) ? rule.feed_ids : []);
    const wrap = document.getElementById("rssRuleFeedsWrap");
    if (wrap) {
      const feeds = (rssStore && rssStore.feeds) || [];
      if (feeds.length === 0) {
        setSafeHtml(wrap, `<span class="card-sub">${escapeHtml(tr("rssNoFeeds", "Нет добавленных RSS-лент"))}</span>`);
      } else {
        setSafeHtml(wrap, feeds
          .map((f) => `<label class="toggle-label" style="font-size:11.5px;"><input type="checkbox" class="rss-rule-feed-cb" value="${escapeHtml(f.id)}" ${selectedFeeds.has(f.id) ? "checked" : ""}/><span>${escapeHtml(f.name || f.url)}</span></label>`)
          .join(""));
      }
    }
  }

  function renderRssModal() {
    const feeds = (rssStore && Array.isArray(rssStore.feeds)) ? rssStore.feeds : [];
    const rules = (rssStore && Array.isArray(rssStore.rules)) ? rssStore.rules : [];

    // Left feeds list
    const feedsEl = document.getElementById("rssFeedsList");
    if (feedsEl) {
      const totalItems = feeds.reduce((acc, f) => acc + ((f.items && f.items.length) || 0), 0);
      let html = `
        <div class="rss-feed-card ${!rssSelectedFeedId ? "active" : ""}" data-rss-select-feed="">
          <div class="rss-feed-top">
            <span class="rss-feed-name">${escapeHtml(tr("rssRuleFeedsAll", "Все ленты"))}</span>
            <span class="nav-badge">${totalItems}</span>
          </div>
        </div>`;
      if (feeds.length === 0) {
        html += `<div class="card-sub" style="padding:6px;">${escapeHtml(tr("rssNoFeeds", "Нет добавленных RSS-лент"))}</div>`;
      } else {
        html += feeds
          .map((f) => {
            const act = rssSelectedFeedId === f.id;
            const errTxt = f.last_error ? `<span style="color:var(--rose);" data-storm-tip="${escapeHtml(f.last_error)}">${escapeHtml(tr("state_error"))}</span>` : "";
            const chkTime = f.last_checked ? formatTime(f.last_checked) : "-";
            return `
              <div class="rss-feed-card ${act ? "active" : ""}" data-rss-select-feed="${escapeHtml(f.id)}">
                <div class="rss-feed-top">
                  <label class="toggle-label rss-feed-toggle-label" style="min-width:0;flex:1;">
                    <input type="checkbox" data-rss-toggle-feed="${escapeHtml(f.id)}" ${f.enabled !== false ? "checked" : ""}/>
                    <span class="rss-feed-name" data-storm-tip="${escapeHtml(f.url)}">${escapeHtml(f.name || f.url)}</span>
                  </label>
                  <div class="toolbar-group" style="gap:3px;">
                    <button class="btn-icon-sm" data-rss-refresh-feed="${escapeHtml(f.id)}" type="button" data-storm-tip="${escapeHtml(tr("refreshBtn", "Обновить"))}">
                      ${renderMonolithIcon("sync", 13)}
                    </button>
                    <button class="btn-icon-sm danger" data-rss-remove-feed="${escapeHtml(f.id)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}">
                      ${renderMonolithIcon("close", 12)}
                    </button>
                  </div>
                </div>
                <div class="rss-feed-meta">
                  <span>${(f.items && f.items.length) || 0} | ${f.poll_interval_mins || 15}m | ${escapeHtml(chkTime)}</span>
                  ${errTxt}
                </div>
              </div>`;
          })
          .join("");
      }
      setSafeHtml(feedsEl, html);
    }

    // Tabs visibility
    document.getElementById("btnRssTabItems").classList.toggle("active", rssActiveTab === "items");
    document.getElementById("btnRssTabRules").classList.toggle("active", rssActiveTab === "rules");
    const recTab = document.getElementById("btnRssTabRecs");
    if (recTab) recTab.classList.toggle("active", rssActiveTab === "recommendations");
    document.getElementById("rssPaneItems").classList.toggle("hidden", rssActiveTab !== "items");
    document.getElementById("rssPaneRules").classList.toggle("hidden", rssActiveTab !== "rules");
    const recPane = document.getElementById("rssPaneRecs");
    if (recPane) recPane.classList.toggle("hidden", rssActiveTab !== "recommendations");
    renderRssRecommendations();

    // Items list
    const itemsEl = document.getElementById("rssItemsList");
    if (itemsEl) {
      const q = rssItemSearch.trim().toLowerCase();
      const targetFeeds = rssSelectedFeedId ? feeds.filter((f) => f.id === rssSelectedFeedId) : feeds;
      const merged = [];
      for (let i = 0; i < targetFeeds.length; i += 1) {
        const f = targetFeeds[i];
        const arr = Array.isArray(f.items) ? f.items : [];
        for (let j = 0; j < arr.length; j += 1) {
          const it = arr[j];
          if (q && !String(it.title || "").toLowerCase().includes(q)) continue;
          merged.push({ feedId: f.id, feedName: f.name || f.url, item: it });
        }
      }
      if (merged.length === 0) {
        setSafeHtml(itemsEl, `<div class="card-sub" style="padding:8px;">${escapeHtml(tr("rssNoItems", "Нет выпусков для отображения"))}</div>`);
      } else {
        setSafeHtml(itemsEl, merged
          .slice(0, 250)
          .map(({ feedId, feedName, item }) => {
            const metaParts = [feedName];
            if (item.size_bytes > 0) metaParts.push(formatBytes(item.size_bytes));
            if (item.published) metaParts.push(item.published);
            const badgeHtml = item.downloaded
              ? `<span class="rss-badge-dl pill-tag pill-emerald">${escapeHtml(tr("rssDownloadedBadge", "Загружено"))}</span>`
              : "";
            return `
              <div class="rss-item-row">
                <div class="rss-item-info">
                  <div class="rss-item-title" data-storm-tip="${escapeHtml(item.title)}">${escapeHtml(item.title)}</div>
                  <div class="rss-item-meta">${metaParts.map((p) => `<span>${escapeHtml(p)}</span>`).join("<span>|</span>")}${badgeHtml}</div>
                </div>
                <button class="btn-3d btn-primary btn-sm" data-rss-download-feed="${escapeHtml(feedId)}" data-rss-download-guid="${escapeHtml(item.guid)}" type="button">${escapeHtml(tr("rssDownloadItem", "Скачать"))}</button>
              </div>`;
          })
          .join(""));
      }
    }

    // Rules list
    const rulesEl = document.getElementById("rssRulesList");
    if (rulesEl) {
      if (rules.length === 0) {
        setSafeHtml(rulesEl, `<div class="card-sub">${escapeHtml(tr("rssNoRules", "Правила автозагрузки не настроены"))}</div>`);
      } else {
        setSafeHtml(rulesEl, rules
          .map((r) => {
            const cond = [r.must_contain ? `+${r.must_contain}` : "", r.must_not_contain ? `-${r.must_not_contain}` : ""].filter(Boolean).join(" | ");
            return `
              <div class="rss-rule-card">
                <div class="rss-item-info">
                  <div class="rss-item-title">${escapeHtml(r.name)} ${r.enabled === false ? `(${escapeHtml(trEx("status_disabled"))})` : ""}</div>
                  <div class="rss-item-meta">
                    <span>${escapeHtml(cond || "*")}</span>
                    <span>${escapeHtml(tr("rssMatches", "Совпадений"))}: ${formatNumber(r.matched_count || 0)}</span>
                    ${r.category ? `<span class="mini-chip">${escapeHtml(r.category)}</span>` : ""}
                  </div>
                </div>
                <div class="toolbar-group" style="gap:5px;">
                  <button class="btn-3d btn-ghost btn-sm" data-rss-edit-rule="${escapeHtml(r.id)}" type="button">${escapeHtml(tr("editBtn", "Изменить"))}</button>
                  <button class="btn-icon-sm danger" data-rss-remove-rule="${escapeHtml(r.id)}" type="button" data-storm-tip="${escapeHtml(tr("btn_delete"))}">
                    ${renderMonolithIcon("close", 12)}
                  </button>
                </div>
              </div>`;
          })
          .join(""));
      }
    }

    // Refresh feed checkboxes in editor if empty
    const wrap = document.getElementById("rssRuleFeedsWrap");
    if (wrap && wrap.querySelectorAll(".rss-rule-feed-cb").length !== feeds.length) {
      const editingId = document.getElementById("rssRuleId").value;
      const curRule = rules.find((x) => x.id === editingId) || null;
      resetRssRuleForm(curRule);
    }
  }

  function openStatsModal() {
    document.getElementById("statsResetConfirmRow").classList.add("hidden");
    renderStatsModal();
    openModal("statsModal");
    requestAnimationFrame(() => drawStatsDailyChart());
  }

  function renderStatsModal() {
    const st = (appState && appState.lifetime_stats) || {};
    const dl = Number(st.total_downloaded_bytes) || 0;
    const ul = Number(st.total_uploaded_bytes) || 0;
    const ratio = dl > 0 ? (ul / dl).toFixed(2) : "0.00";

    const setT = (id, val) => {
      const el = document.getElementById(id);
      if (el && el.textContent !== val) el.textContent = val;
    };
    setT("statTotalDl", formatBytes(dl));
    setT("statTotalUl", formatBytes(ul));
    setT("statOverallRatio", ratio);
    setT("statPeakDl", formatSpeed(st.peak_dl_bps || 0));
    setT("statPeakUl", formatSpeed(st.peak_ul_bps || 0));
    setT("statCompletedActive", formatNumber(st.total_completed || 0));
    setT("statActiveTimeSub", formatDuration(st.total_active_secs || 0));

    // Period buttons active state
    document.querySelectorAll("#statsPeriodBar [data-stats-period]").forEach((btn) => {
      const p = parseInt(btn.getAttribute("data-stats-period"), 10) || 30;
      btn.classList.toggle("active", p === statsPeriodDays);
    });
    const dailyTitle = document.getElementById("lblStatsDailyTitle");
    if (dailyTitle) {
      dailyTitle.textContent = `${tr("statsDailyChart", "Трафик за последние")} (${statsPeriodDays})`;
    }

    // Today / Week / Month / All-Time summary strip
    const rawDaily = Array.isArray(st.daily) ? st.daily : [];
    const dailyByDate = new Map();
    for (let i = 0; i < rawDaily.length; i += 1) {
      dailyByDate.set(rawDaily[i].date, rawDaily[i]);
    }
    const sumRecentDays = (daysCount) => {
      let sDl = 0;
      let sUl = 0;
      const now = new Date();
      for (let i = 0; i < daysCount; i += 1) {
        const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i);
        const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
        const row = dailyByDate.get(iso);
        if (row) {
          sDl += Number(row.downloaded_bytes) || 0;
          sUl += Number(row.uploaded_bytes) || 0;
        }
      }
      return { dl: sDl, ul: sUl };
    };
    const tSum = sumRecentDays(1);
    const wSum = sumRecentDays(7);
    const mSum = sumRecentDays(30);
    setT("statSumTodayDl", formatBytes(tSum.dl));
    setT("statSumTodayUl", formatBytes(tSum.ul));
    setT("statSumWeekDl", formatBytes(wSum.dl));
    setT("statSumWeekUl", formatBytes(wSum.ul));
    setT("statSumMonthDl", formatBytes(mSum.dl));
    setT("statSumMonthUl", formatBytes(mSum.ul));
    setT("statSumAllDl", formatBytes(dl));
    setT("statSumAllUl", formatBytes(ul));

    const torrents = (appState && Array.isArray(appState.torrents)) ? appState.torrents : [];

    // Status Distribution bar & legend
    const sBar = document.getElementById("statsStatusBar");
    const sLeg = document.getElementById("statsStatusLegend");
    if (sBar && sLeg) {
      const buckets = [
        { key: "downloading", label: tr("nav_downloading", "Загружаются"), color: "#38bdf8", count: 0 },
        { key: "seeding", label: tr("nav_seeding", "Раздаются"), color: "#10b981", count: 0 },
        { key: "completed", label: tr("nav_completed", "Завершённые"), color: "#8b5cf6", count: 0 },
        { key: "paused", label: tr("nav_paused", "На паузе"), color: "#64748b", count: 0 },
        { key: "error", label: tr("nav_errors", "С ошибками"), color: "#f43f5e", count: 0 }
      ];
      for (let i = 0; i < torrents.length; i += 1) {
        const t = torrents[i];
        if (matchesFilter(t, "error")) buckets[4].count += 1;
        else if (matchesFilter(t, "paused")) buckets[3].count += 1;
        else if (matchesFilter(t, "seeding")) buckets[1].count += 1;
        else if (matchesFilter(t, "downloading")) buckets[0].count += 1;
        else buckets[2].count += 1;
      }
      const totalB = Math.max(1, buckets.reduce((a, b) => a + b.count, 0));
      if (torrents.length === 0) {
        setSafeHtml(sBar, "");
        setSafeHtml(sLeg, `<div class="card-sub">${escapeHtml(tr("statsNoTopData", "Нет активных данных"))}</div>`);
      } else {
        setSafeHtml(sBar, buckets
          .filter((b) => b.count > 0)
          .map((b) => `<div class="stats-status-seg" style="width:${((b.count / totalB) * 100).toFixed(2)}%;background:${b.color};" data-storm-tip="${escapeHtml(b.label)}: ${b.count}"></div>`)
          .join(""));
        setSafeHtml(sLeg, buckets
          .map((b) => `<span class="legend-item"><span class="legend-dot" style="background:${b.color};"></span><span>${escapeHtml(b.label)}: <strong class="tabular">${b.count}</strong></span></span>`)
          .join(""));
      }
    }

    // Top 5 Largest & Top 5 Uploaded
    const renderTopList = (elId, sorted, valFn) => {
      const el = document.getElementById(elId);
      if (!el) return;
      if (sorted.length === 0) {
        setSafeHtml(el, `<div class="card-sub">${escapeHtml(tr("statsNoTopData", "Нет данных"))}</div>`);
        return;
      }
      setSafeHtml(el, sorted
        .map((t, idx) => `
          <div class="stats-top-row">
            <span class="stats-top-rank">${idx + 1}.</span>
            <span class="stats-top-name" data-storm-tip="${escapeHtml(t.name)}">${escapeHtml(t.name)}</span>
            <strong class="tabular stats-top-val">${escapeHtml(valFn(t))}</strong>
          </div>`)
        .join(""));
    };
    renderTopList(
      "statsTopLargest",
      torrents.slice().sort((a, b) => (Number(b.size_bytes) || 0) - (Number(a.size_bytes) || 0)).slice(0, 5),
      (t) => formatBytes(t.size_bytes || 0)
    );
    renderTopList(
      "statsTopUploaded",
      torrents.slice().sort((a, b) => (Number(b.uploaded_bytes) || 0) - (Number(a.uploaded_bytes) || 0)).slice(0, 5),
      (t) => formatBytes(t.uploaded_bytes || 0)
    );

    // Category breakdown (with live fallback from torrents if backend by_category is empty)
    const catList = document.getElementById("statsCategoryList");
    if (catList) {
      let cats = Array.isArray(st.by_category) && st.by_category.length > 0 ? st.by_category : [];
      if (cats.length === 0 && torrents.length > 0) {
        const cMap = new Map();
        for (let i = 0; i < torrents.length; i += 1) {
          const t = torrents[i];
          const k = t.category || "";
          const prev = cMap.get(k) || { category: k, count: 0, total_bytes: 0, downloaded_bytes: 0 };
          prev.count += 1;
          prev.total_bytes += Number(t.size_bytes) || 0;
          prev.downloaded_bytes += Number(t.downloaded_bytes) || 0;
          cMap.set(k, prev);
        }
        cats = Array.from(cMap.values()).sort((a, b) => b.total_bytes - a.total_bytes);
      }
      if (cats.length === 0) {
        setSafeHtml(catList, `<div class="card-sub">${escapeHtml(tr("statsNoCategories", "Нет данных по категориям"))}</div>`);
      } else {
        const maxBytes = Math.max(1, ...cats.map((c) => Number(c.total_bytes) || Number(c.downloaded_bytes) || 0));
        setSafeHtml(catList, cats
          .map((c) => {
            const label = c.category || tr("noCategory", "Без категории");
            const sz = Number(c.total_bytes) || 0;
            const got = Number(c.downloaded_bytes) || 0;
            const wPct = Math.min(100, Math.max(2, (sz / maxBytes) * 100));
            return `
              <div class="stats-cat-row">
                <div class="stats-cat-meta">
                  <strong>${escapeHtml(label)} (${formatNumber(c.count || 0)})</strong>
                  <span class="tabular">${escapeHtml(formatBytes(got))} / ${escapeHtml(formatBytes(sz))}</span>
                </div>
                <div class="stats-cat-track stats-cat-bar-track">
                  <div class="stats-cat-fill stats-cat-bar-fill" style="width:${wPct.toFixed(1)}%;"></div>
                </div>
              </div>`;
          })
          .join(""));
      }
    }

    // Drive breakdown
    const driveList = document.getElementById("statsDriveList");
    if (driveList) {
      const dMap = new Map();
      for (let i = 0; i < torrents.length; i += 1) {
        const t = torrents[i];
        const sp = String(t.save_path || "").trim();
        const m = sp.match(/^([A-Za-z]:\\|\\\\[^\\]+\\[^\\]+)/);
        const drv = m ? m[1].toUpperCase() : (sp.startsWith("/") ? "/" : "-");
        const prev = dMap.get(drv) || { drive: drv, count: 0, total_bytes: 0, downloaded_bytes: 0 };
        prev.count += 1;
        prev.total_bytes += Number(t.size_bytes) || 0;
        prev.downloaded_bytes += Number(t.downloaded_bytes) || 0;
        dMap.set(drv, prev);
      }
      const drives = Array.from(dMap.values()).sort((a, b) => b.total_bytes - a.total_bytes);
      if (drives.length === 0) {
        setSafeHtml(driveList, `<div class="card-sub">${escapeHtml(tr("statsNoDriveData", "Нет данных по дискам"))}</div>`);
      } else {
        const maxDrv = Math.max(1, ...drives.map((d) => d.total_bytes || d.downloaded_bytes || 0));
        setSafeHtml(driveList, drives
          .map((d) => {
            const wPct = Math.min(100, Math.max(2, (d.total_bytes / maxDrv) * 100));
            return `
              <div class="stats-cat-row">
                <div class="stats-cat-meta">
                  <strong class="mono">${escapeHtml(d.drive)} (${formatNumber(d.count)})</strong>
                  <span class="tabular">${escapeHtml(formatBytes(d.downloaded_bytes))} / ${escapeHtml(formatBytes(d.total_bytes))}</span>
                </div>
                <div class="stats-cat-track stats-cat-bar-track">
                  <div class="stats-cat-fill stats-cat-bar-fill" style="width:${wPct.toFixed(1)}%;"></div>
                </div>
              </div>`;
          })
          .join(""));
      }
    }

    drawStatsDailyChart();
  }

  function drawStatsDailyChart(hoverIdxOverride) {
    const canvas = document.getElementById("statsDailyChart");
    if (!canvas || !appState) return;
    const rect = getCanvasCssSize(canvas);
    if (rect.width < 20 || rect.height < 20) return;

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

    const rawDaily = (appState.lifetime_stats && Array.isArray(appState.lifetime_stats.daily))
      ? appState.lifetime_stats.daily
      : [];
    const byDate = new Map();
    for (let i = 0; i < rawDaily.length; i += 1) {
      byDate.set(rawDaily[i].date, rawDaily[i]);
    }
    const daysCount = Math.max(1, statsPeriodDays || 30);
    const days30 = [];
    const today = new Date();
    for (let i = daysCount - 1; i >= 0; i -= 1) {
      const d = new Date(today.getFullYear(), today.getMonth(), today.getDate() - i);
      const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
      const existing = byDate.get(iso);
      days30.push({
        date: iso,
        shortDate: `${String(d.getDate()).padStart(2, "0")}.${String(d.getMonth() + 1).padStart(2, "0")}`,
        dl: existing ? Number(existing.downloaded_bytes) || 0 : 0,
        ul: existing ? Number(existing.uploaded_bytes) || 0 : 0
      });
    }

    const padL = 58;
    const padR = 10;
    const padT = 12;
    const padB = 24;
    const plotW = Math.max(10, cw - padL - padR);
    const plotH = Math.max(10, ch - padT - padB);
    let maxVal = 1024;
    for (let i = 0; i < days30.length; i += 1) {
      if (days30[i].dl > maxVal) maxVal = days30[i].dl;
      if (days30[i].ul > maxVal) maxVal = days30[i].ul;
    }
    maxVal *= 1.15;

    const isLight = document.body.classList.contains("theme-day");
    const gridColor = isLight ? "rgba(15, 23, 42, 0.1)" : "rgba(148, 163, 184, 0.14)";
    const lblColor = isLight ? "#475569" : "#94a3b8";

    const statsChartFont = getComputedStyle(document.documentElement).getPropertyValue("--font-family").trim() || "Segoe UI, sans-serif";
    ctx.font = `600 10px ${statsChartFont}`;
    ctx.strokeStyle = gridColor;
    ctx.fillStyle = lblColor;
    ctx.lineWidth = 1;
    for (let g = 0; g <= 3; g += 1) {
      const frac = g / 3;
      const y = padT + plotH * (1 - frac);
      ctx.beginPath();
      ctx.moveTo(padL, y);
      ctx.lineTo(cw - padR, y);
      ctx.stroke();
      ctx.textAlign = "right";
      ctx.textBaseline = "middle";
      ctx.fillText(formatBytes(maxVal * frac), padL - 6, y);
    }

    const hoverIdx = hoverIdxOverride !== undefined ? hoverIdxOverride : statsDailyHoverIdx;
    const groupW = plotW / days30.length;
    const barW = Math.max(2, Math.min(10, (groupW - 4) / 2));
    statsChartBarsMeta = [];

    for (let i = 0; i < days30.length; i += 1) {
      const item = days30[i];
      const gx = padL + i * groupW;
      statsChartBarsMeta.push({ x0: gx, x1: gx + groupW, item });

      if (i === hoverIdx) {
        ctx.fillStyle = isLight ? "rgba(139, 92, 246, 0.1)" : "rgba(255, 255, 255, 0.06)";
        ctx.fillRect(gx, padT, groupW, plotH);
      }

      const dlH = (item.dl / maxVal) * plotH;
      const ulH = (item.ul / maxVal) * plotH;
      const cx = gx + groupW / 2;

      ctx.fillStyle = "#38bdf8";
      if (dlH > 0.5) {
        ctx.fillRect(cx - barW - 0.5, padT + plotH - dlH, barW, dlH);
      }
      ctx.fillStyle = "#10b981";
      if (ulH > 0.5) {
        ctx.fillRect(cx + 0.5, padT + plotH - ulH, barW, ulH);
      }

      const labelStep = days30.length <= 7 ? 1 : (days30.length <= 14 ? 2 : 5);
      if (i % labelStep === 0 || i === days30.length - 1) {
        ctx.fillStyle = lblColor;
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        ctx.fillText(item.shortDate, cx, padT + plotH + 6);
      }
    }

    ctx.restore();
  }

  function syncRangeFill(el) {
    if (!el || el.type !== "range") return;
    const min = el.min !== "" ? Number(el.min) : 0;
    const max = el.max !== "" ? Number(el.max) : 100;
    const val = el.value !== "" ? Number(el.value) : min;
    const pct = max > min ? Math.max(0, Math.min(100, ((val - min) / (max - min)) * 100)) : 0;
    const pctStr = `${pct.toFixed(2)}%`;
    el.style.setProperty("--range-pct", pctStr);
    el.style.setProperty("--slider-pct", pctStr);
    el.style.setProperty("--st-pct", pctStr);
  }

  let lastSpeedLedLit = -1;
  function updateSpeedLedMeter(dlBps, upBps) {
    const meter = document.getElementById("speedLedMeter");
    if (!meter) return;
    const total = Math.max(0, Number(dlBps || 0) + Number(upBps || 0));
    const maxLog = Math.log10(1 + (100 * 1024 * 1024) / 65536);
    const ratio = total <= 0 ? 0 : Math.max(0, Math.min(1, Math.log10(1 + total / 65536) / maxLog));
    const lit = total <= 0 ? 0 : Math.max(1, Math.min(12, Math.round(ratio * 12)));
    if (lit === lastSpeedLedLit) return;
    lastSpeedLedLit = lit;
    meter.setAttribute("aria-valuenow", String(Math.round(ratio * 100)));
    const segs = meter.querySelectorAll(".st-meter-seg");
    segs.forEach((seg, idx) => {
      seg.classList.toggle("is-on", idx < lit);
    });
  }

  function syncAllRangeFills(root) {
    (root || document).querySelectorAll('input[type="range"]').forEach((el) => {
      syncRangeFill(el);
      if (!el.dataset.rangeFillBound) {
        el.dataset.rangeFillBound = "1";
        el.addEventListener("input", () => syncRangeFill(el));
      }
    });
  }

  function selectLocalizedReleaseNotes(notes, lang) {
    const raw = String(notes || "").trim();
    if (!raw) return "";
    const norm = normalizeLang(lang || "en");
    const langMeta = LANGS.find((l) => l.code === norm);
    const enMeta = LANGS.find((l) => l.code === "en");
    const candidates = [
      langMeta ? langMeta.nativeName : "",
      langMeta ? langMeta.name : "",
      norm,
      norm.toLowerCase(),
      norm.split("-")[0]
    ].filter(Boolean);
    const fallbackCandidates = [enMeta ? enMeta.nativeName : "English", "English", "en"];

    const matchDetails = (targets) => {
      const re = /<details[^>]*>\s*<summary[^>]*>([\s\S]*?)<\/summary>([\s\S]*?)<\/details>/gi;
      let m;
      while ((m = re.exec(raw)) !== null) {
        const sum = m[1].replace(/<[^>]+>/g, "").trim().toLowerCase();
        for (let i = 0; i < targets.length; i += 1) {
          const t = targets[i].toLowerCase();
          if (sum === t || sum.includes(t)) return m[2].trim();
        }
      }
      return "";
    };

    const hit = matchDetails(candidates);
    if (hit) return hit;

    const escaped = norm.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const markerRe = new RegExp(`<!--\\s*lang:${escaped}\\s*-->([\\s\\S]*?)(?=<!--\\s*lang:|$)`, "i");
    const mm = raw.match(markerRe);
    if (mm && mm[1].trim()) return mm[1].trim();

    // Legacy ## Language section headings
    const secRe = /(?:^|\n)##\s+([^\n]+)\n([\s\S]*?)(?=\n##\s+|$)/g;
    const sections = [];
    let sm;
    while ((sm = secRe.exec(raw)) !== null) {
      sections.push({ head: sm[1].trim().toLowerCase(), body: sm[2].trim() });
    }
    if (sections.length > 1) {
      for (let i = 0; i < candidates.length; i += 1) {
        const cand = candidates[i].toLowerCase();
        const found = sections.find((sec) => sec.head === cand || sec.head.includes(cand));
        if (found && found.body) return found.body;
      }
      for (let i = 0; i < fallbackCandidates.length; i += 1) {
        const cand = fallbackCandidates[i].toLowerCase();
        const found = sections.find((sec) => sec.head === cand || sec.head.includes(cand));
        if (found && found.body) return found.body;
      }
    }

    const fb = matchDetails(fallbackCandidates);
    if (fb) return fb;
    return raw;
  }

  function renderReleaseMd(md, esc) {
    const lines = String(md || "").replace(/\r\n/g, "\n").split("\n");
    const out = [];
    let inList = false;
    const inline = (txt) => {
      let outTxt = esc(txt);
      outTxt = outTxt.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
      outTxt = outTxt.replace(/`([^`]+)`/g, "<code>$1</code>");
      return outTxt;
    };
    const closeList = () => {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
    };
    for (let i = 0; i < lines.length; i += 1) {
      const line = lines[i].trim();
      if (!line) {
        closeList();
        continue;
      }
      if (/^#{1,4}\s+/.test(line)) {
        closeList();
        out.push(`<h4>${inline(line.replace(/^#{1,4}\s+/, ""))}</h4>`);
      } else if (/^[-*]\s+/.test(line)) {
        if (!inList) {
          out.push("<ul>");
          inList = true;
        }
        out.push(`<li>${inline(line.replace(/^[-*]\s+/, ""))}</li>`);
      } else {
        closeList();
        out.push(`<p style="margin:4px 0">${inline(line)}</p>`);
      }
    }
    closeList();
    return out.join("");
  }

  function openUpdateModal(info) {
    if (!info) return;
    const card = document.getElementById("updateModalCard");
    if (!card) return;
    const lang = currentLang();
    const locNotes = selectLocalizedReleaseNotes(info.notes || info.changelog || "", lang);
    const mdHtml = renderReleaseMd(locNotes, escapeHtml);
    const curVer = String((appState && appState.version) || "3.2.8").replace(/^[vV]/, "");
    const newVer = String(info.latest_version || info.version || "").replace(/^[vV]/, "");

    const sgwUrl = info.sgw_download_url || (info.source === "stormgamesworld" ? info.download_url : "");
    const sgwName = info.sgw_asset_name || (info.source === "stormgamesworld" ? info.asset_name : "");
    const sgwSize = Number(info.sgw_asset_size || (info.source === "stormgamesworld" ? info.asset_size : 0) || 0);
    const sgwPage = info.sgw_release_url || "https://stormgamesworld.ru/programs?repo=STORM_TORRENT";

    const ghUrl = info.github_download_url || (info.source === "github" ? info.download_url : "");
    const ghName = info.github_asset_name || (info.source === "github" ? info.asset_name : "");
    const ghSize = Number(info.github_asset_size || (info.source === "github" ? info.asset_size : 0) || 0);
    const ghPage = info.github_release_url || (newVer ? `https://github.com/ReiKatari/STORM_TORRENT/releases/tag/${newVer}` : "https://github.com/ReiKatari/STORM_TORRENT/releases");

    const hasSgw = Boolean(sgwUrl) || info.source === "stormgamesworld";
    const hasGh = Boolean(ghUrl) || info.source === "github" || Boolean(info.release_url);
    let selected = info.source === "github" && hasGh ? "github" : (hasSgw ? "storm" : "github");

    let dateStr = "";
    if (info.published_at) {
      try {
        const d = new Date(info.published_at);
        if (!Number.isNaN(d.getTime())) {
          dateStr = formatDateTime(Math.floor(d.getTime() / 1000)).split(" ")[0] || formatDateTime(Math.floor(d.getTime() / 1000));
        }
      } catch (err) { console.debug("[STORM]", err); }
    }

    const activeMeta = () => {
      if (selected === "github") {
        return {
          label: "GitHub",
          url: ghUrl || info.download_url || "",
          name: ghName || info.asset_name || "",
          size: ghSize || Number(info.asset_size || 0),
          page: ghPage || info.release_url || ""
        };
      }
      return {
        label: "STORM GAMES WORLD",
        url: sgwUrl || info.download_url || "",
        name: sgwName || info.asset_name || "",
        size: sgwSize || Number(info.asset_size || 0),
        page: sgwPage || info.release_url || ""
      };
    };

    const renderInner = () => {
      const m = activeMeta();
      const sizeStr = m.size > 0 ? formatBytes(m.size) : "";
      return `
        <div class="storm-upd-head">
          <div class="storm-upd-icon-box">
            ${renderMonolithIcon("cloud", 22)}
          </div>
          <div class="storm-upd-title-col">
            <h3>${escapeHtml(trEx("update_available", "Update Available"))}</h3>
            <span class="storm-upd-sub">STORM TORRENT</span>
          </div>
        </div>
        <div class="modal-body storm-upd-body">
          <div class="storm-upd-ver-card">
            <div class="storm-upd-ver-col">
              <span class="storm-upd-kicker">${escapeHtml(trEx("update_current_label", "CURRENT"))}</span>
              <strong class="storm-upd-ver tabular">${escapeHtml(curVer)}</strong>
            </div>
            <div class="storm-upd-arrow">
              ${renderMonolithIcon("arrow_top", 16)}
            </div>
            <div class="storm-upd-ver-col right">
              <span class="storm-upd-kicker">${escapeHtml(trEx("update_new_label", "NEW"))}</span>
              <strong class="storm-upd-ver accent tabular">${escapeHtml(newVer || "-")}</strong>
            </div>
          </div>

          <div class="upd-meta-chips">
            <span class="storm-upd-chip active">${renderMonolithIcon("globe", 14)}${escapeHtml(m.label)}</span>
            ${sizeStr ? `<span class="storm-upd-chip">${renderMonolithIcon("database", 14)}<span class="tabular">${escapeHtml(sizeStr)}</span></span>` : ""}
            ${dateStr ? `<span class="storm-upd-chip">${renderMonolithIcon("info", 14)}${escapeHtml(dateStr)}</span>` : ""}
          </div>

          <div class="storm-upd-kicker" style="margin-top:2px;">${escapeHtml(trEx("update_whats_new", "What's New"))}</div>
          <div class="upd-md">${mdHtml || "-"}</div>

          <div class="storm-upd-kicker">${escapeHtml(trEx("update_source_label", "Download Mirror"))}</div>
          <div class="storm-upd-mirrors">
            <button class="storm-upd-mirror ${selected === "github" ? "active" : ""}" data-umir="github" type="button" ${!hasGh ? "disabled" : ""}>GitHub</button>
            <button class="storm-upd-mirror ${selected === "storm" ? "active" : ""}" data-umir="storm" type="button" ${!hasSgw ? "disabled" : ""}>STORM GAMES WORLD</button>
          </div>

          <div id="updProgWrap" class="hidden storm-upd-prog">
            <div class="progress-track"><div class="progress-fill" id="updProgBar" style="width:0%"></div></div>
            <div id="updProgTxt" class="tabular" style="font-size:11.8px;margin-top:5px;color:var(--muted)"></div>
          </div>

          <button class="btn-3d btn-primary full-width storm-upd-cta" id="mUpdateNow" type="button">
            ${renderMonolithIcon("download", 16, "", true)}
            <span>${escapeHtml(trEx("update_now", "Update"))}</span>
          </button>

          <div class="storm-upd-secondary">
            <button class="btn-3d btn-ghost" id="mLater" type="button">${escapeHtml(trEx("update_later", "Later"))}</button>
            <button class="btn-3d btn-ghost" id="mSkipVer" type="button">${escapeHtml(trEx("update_skip", "Skip"))}</button>
          </div>

          <button class="storm-upd-link-btn" id="mOpenRelPage" type="button">
            ${renderMonolithIcon("external", 15)}
            <span>${escapeHtml(trEx("update_open_page", "Open Release Page"))}</span>
          </button>
        </div>`;
    };

    const wire = () => {
      card.querySelectorAll("[data-umir]").forEach((b) => {
        b.onclick = () => {
          if (b.disabled) return;
          selected = b.dataset.umir;
          setSafeHtml(card, renderInner());
          wire();
        };
      });
      const laterBtn = document.getElementById("mLater");
      if (laterBtn) laterBtn.onclick = () => closeModalAnimated("updateModal");
      const skipBtn = document.getElementById("mSkipVer");
      if (skipBtn) skipBtn.onclick = () => {
        try { localStorage.setItem("storm_skipped_ver", newVer); } catch (err) { console.debug("[STORM]", err); }
        updateSettingsPatch({ skipped_update_version: newVer });
        closeModalAnimated("updateModal");
      };
      const relBtn = document.getElementById("mOpenRelPage");
      if (relBtn) relBtn.onclick = () => sendIpc("open_url", { url: activeMeta().page });
      const nowBtn = document.getElementById("mUpdateNow");
      if (nowBtn) nowBtn.onclick = () => {
        const m = activeMeta();
        if (!m.url) {
          sendIpc("open_url", { url: m.page });
          return;
        }
        const wrap = document.getElementById("updProgWrap");
        if (wrap) wrap.classList.remove("hidden");
        nowBtn.disabled = true;
        sendIpc("download_update", { url: m.url, asset_name: m.name });
      };
    };

    setSafeHtml(card, renderInner());
    ensureModalResizeHandles(card, "updateModal");
    openModal("updateModal");
    wire();
  }

  function openUpdateInfoModal(mode, message) {
    if (mode !== "error") return;
    const card = document.getElementById("updateModalCard");
    if (!card) return;
    const bodyText = message ? String(message) : trEx("update_error_default", "Failed to check for updates.");
    setSafeHtml(card, `
      <div class="storm-upd-head">
        <div class="storm-upd-icon-box err">
          ${renderMonolithIcon("bell", 22)}
        </div>
        <div class="storm-upd-title-col">
          <h3>${escapeHtml(trEx("update_error_title", "Update Error"))}</h3>
          <span class="storm-upd-sub">STORM TORRENT</span>
        </div>
      </div>
      <div class="modal-body storm-upd-body">
        <p class="modal-text" style="text-align:center;">${escapeHtml(bodyText)}</p>
      </div>
      <div class="modal-actions modal-foot">
        <button class="btn-3d btn-ghost" id="mUpdErrClose" type="button" data-i18n="close_btn">${escapeHtml(trEx("close_btn", "Close"))}</button>
        <button class="btn-3d btn-primary" id="mUpdErrRetry" type="button">${escapeHtml(trEx("update_retry", "Retry"))}</button>
      </div>`);
    ensureModalResizeHandles(card, "updateModal");
    openModal("updateModal");
    const closeBtn = document.getElementById("mUpdErrClose");
    if (closeBtn) closeBtn.onclick = () => closeModalAnimated("updateModal");
    const retryBtn = document.getElementById("mUpdErrRetry");
    if (retryBtn) retryBtn.onclick = () => {
      closeModalAnimated("updateModal");
      manualUpdateCheck = true;
      sendIpc("check_updates", {});
    };
  }

  function openExitConfirmModal() {
    openModal("exitConfirmModal");
  }

  function renderGuideModalBody() {
    const body = document.getElementById("guideModalBody");
    if (!body || !window.STORM_GUIDE) return;
    window.STORM_GUIDE.render(body, {
      tr: trEx,
      esc: escapeHtml,
      jump: (target) => {
        closeModalAnimated("guideModal");
        if (target === "add") {
          openAddModal("magnet");
        } else if (target === "stats") {
          openStatsModal();
        } else if (target === "settings") {
          openSettingsModal("appearance");
        }
      }
    });
  }

  function openGuideModal() {
    renderGuideModalBody();
    openModal("guideModal");
  }

  function closeContextMenu() {
    const menu = document.getElementById("contextMenu");
    if (menu) {
      closeCenteredPopupElement(menu);
      menu.classList.add("hidden");
    }
    contextTargetHash = null;
  }

  function closeAllModals() {
    closeContextMenu();
    closeAllCustomPopups();
    closeColumnPickerPopover();
    closeInlineCategoryPopover();
    document.getElementById("dropOverlay").classList.add("hidden");
    closeAddModal(false);
    document.querySelectorAll(".modal-backdrop").forEach((m) => {
      if (m.id !== "addModal") closeModalAnimated(m);
    });
  }

  function renderAll() {
    if (!appState) return;
    try { applyAppearance(appState.settings); } catch (err) { console.error("[STORM UI] applyAppearance:", err); }
    try { translateStaticUi(false); } catch (err) { console.error("[STORM UI] translateStaticUi:", err); }
    try { renderHeaderAndKpis(); } catch (err) { console.error("[STORM UI] renderHeaderAndKpis:", err); }
    try { renderStatusBar(); } catch (err) { console.error("[STORM UI] renderStatusBar:", err); }
    try { renderSidebar(); } catch (err) { console.error("[STORM UI] renderSidebar:", err); }
    try { renderToolbarState(); } catch (err) { console.error("[STORM UI] renderToolbarState:", err); }
    try { renderTorrentsList(); } catch (err) { console.error("[STORM UI] renderTorrentsList:", err); }
    try { renderDetailsDrawer(); } catch (err) { console.error("[STORM UI] renderDetailsDrawer:", err); }
    try {
      const settingsModal = document.getElementById("settingsModal");
      if (settingsModal && !settingsModal.classList.contains("hidden")) {
        updateSettingsLiveIndicators();
      }
    } catch (err) {
      console.error("[STORM UI] updateSettingsLiveIndicators:", err);
    }
    try {
      const creatorModal = document.getElementById("createTorrentModal");
      if (creatorModal && !creatorModal.classList.contains("hidden")) {
        renderCreateTorrentProgress();
      }
    } catch (err) {
      console.error("[STORM UI] renderCreateTorrentProgress:", err);
    }
    try {
      const statsModal = document.getElementById("statsModal");
      if (statsModal && !statsModal.classList.contains("hidden")) {
        renderStatsModal();
      }
    } catch (err) {
      console.error("[STORM UI] renderStatsModal:", err);
    }
  }

  // =========================================================================
  // Global Callbacks Pushed from Rust (rAF-Coalesced State Rendering)
  // =========================================================================

  function flushPendingState() {
    stateRafId = null;
    const state = latestPendingState;
    if (!state) return;
    latestPendingState = null;

    const isFirstState = !hasReceivedInitialState;
    hasReceivedInitialState = true;
    appState = state;

    // Track per-torrent speed samples for selected torrent graph fallback & O(1) lookup map
    const torrents = (state && state.torrents) || [];
    const nowSec = Math.floor(Date.now() / 1000);
    torrentByHash.clear();
    let allForced = torrents.length > 0;
    for (let i = 0; i < torrents.length; i += 1) {
      const t = torrents[i];
      torrentByHash.set(t.hash, t);
      if (allForced && !t.force_start) allForced = false;
      let arr = torrentSpeedHistory.get(t.hash);
      if (!arr) {
        arr = [];
        torrentSpeedHistory.set(t.hash, arr);
      }
      arr.push({ timestamp: nowSec, dl_bps: t.dl_speed_bps || 0, up_bps: t.up_speed_bps || 0 });
      if (arr.length > 90) arr.shift();
    }
    cachedAllForceStart = allForced;

    // Never hide torrents behind a stale filter on first startup push
    if (isFirstState && torrents.length > 0 && getFilteredTorrents().length === 0) {
      activeFilter = "all";
      activeCategory = "";
      activeTag = "";
    }

    // Prune deleted selections and speed history
    for (const h of Array.from(selectedHashes)) {
      if (!torrentByHash.has(h)) selectedHashes.delete(h);
    }
    for (const h of torrentSpeedHistory.keys()) {
      if (!torrentByHash.has(h)) torrentSpeedHistory.delete(h);
    }
    if (selectedHash && !torrentByHash.has(selectedHash)) {
      const nextHash = selectedHashes.size > 0 ? (selectedHashes.values().next().value || null) : null;
      selectTorrentHash(nextHash);
      if (!nextHash) {
        const drawer = document.getElementById("detailsDrawer");
        if (drawer) drawer.classList.add("collapsed");
      }
    } else if (isFirstState && selectedHash && torrentByHash.has(selectedHash) && selectedHashes.size <= 1) {
      sendIpc("set_selected_torrent", { hash: selectedHash });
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
      sendIpc("ui_ready", {});
    }
  }

  window.__stormReceiveState = function (state) {
    latestPendingState = state;
    if (!hasReceivedInitialState) {
      flushPendingState();
      return;
    }
    if (!stateRafId) {
      stateRafId = requestAnimationFrame(flushPendingState);
    }
  };

  window.__stormWebSeedTestResult = function (res) {
    if (!res || !res.url) return;
    webSeedTestResults.set(String(res.url), {
      ok: !!res.ok,
      status_code: res.status_code ?? null,
      message: res.message || (res.ok ? "OK" : "Error"),
      testing: false
    });
    lastDetailWebSeedsKey = "";
    renderDetailsDrawer();
  };

  window.__stormTrackerListResult = function (res) {
    if (!res) return;
    lastTrackerListResult = res;
    updateSettingsLiveIndicators();
  };

  window.__stormReceiveRss = function (store) {
    if (!store) return;
    rssStore = store;
    if (rssRefreshing) {
      rssRefreshing = false;
      const stPill = document.getElementById("rssRefreshStatus");
      if (stPill) stPill.classList.add("hidden");
      const refBtn = document.getElementById("btnRssRefreshAll");
      if (refBtn) refBtn.disabled = false;
    }
    const modal = document.getElementById("rssModal");
    if (modal && !modal.classList.contains("hidden")) {
      renderRssModal();
    }
  };

  window.__stormRssRecommendations = function (list) {
    rssRecommendations = Array.isArray(list) ? list : [];
    const modal = document.getElementById("rssModal");
    if (modal && !modal.classList.contains("hidden")) {
      renderRssRecommendations();
    }
  };

  window.__stormCreateSourceInfo = function (info) {
    renderCreateSourceInfo(info);
  };

  window.__stormNetworkInterfaces = function (ifaces) {
    cachedNetInterfaces = Array.isArray(ifaces) ? ifaces : [];
    renderNetworkInterfacesSelect();
  };

  window.__stormPortCheckResult = function (res) {
    if (!res) return;
    lastPortCheckResult = res;
    renderPortCheckResult();
  };

  window.__stormBlocklistInfo = function (data) {
    if (!data) return;
    lastBlocklistInfo = data;
    updateSettingsLiveIndicators();
  };

  function renderSnapshotExportSummary() {
    const grid = document.getElementById("snapExportSummary");
    if (!grid) return;
    const allCount = ((appState && appState.torrents) || []).length;
    const selCount = selectedHashes.size;
    const catsCount = ((appState && appState.categories) || []).length;
    const onlySelChk = document.getElementById("snapExportOnlySelected");
    if (onlySelChk) {
      if (selCount === 0) {
        onlySelChk.checked = false;
        onlySelChk.disabled = true;
      } else {
        onlySelChk.disabled = false;
      }
    }
    const willExportCount = onlySelChk && onlySelChk.checked && selCount > 0 ? selCount : allCount;
    setSafeHtml(grid, [
      [tr("snap_export_all"), formatNumber(allCount)],
      [tr("snap_only_selected"), formatNumber(selCount)],
      [tr("snap_export_btn"), formatNumber(willExportCount)],
      [tr("snap_include_cat_tags"), formatNumber(catsCount)]
    ]
      .map(([lbl, val]) => `<div class="snapshot-summary-card"><span class="snapshot-summary-label">${escapeHtml(lbl)}</span><span class="snapshot-summary-value">${escapeHtml(val)}</span></div>`)
      .join(""));
  }

  function setSnapshotTab(tab) {
    activeSnapTab = tab === "restore" ? "restore" : "export";
    const btnExp = document.getElementById("btnSnapTabExport");
    const btnRes = document.getElementById("btnSnapTabRestore");
    const paneExp = document.getElementById("snapPaneExport");
    const paneRes = document.getElementById("snapPaneRestore");
    if (btnExp) btnExp.classList.toggle("active", activeSnapTab === "export");
    if (btnRes) btnRes.classList.toggle("active", activeSnapTab === "restore");
    if (paneExp) paneExp.classList.toggle("hidden", activeSnapTab !== "export");
    if (paneRes) paneRes.classList.toggle("hidden", activeSnapTab !== "restore");
  }

  function openTaskSnapshotModal(tab) {
    setSnapshotTab(tab || "export");
    const expRes = document.getElementById("snapExportResult");
    if (expRes) expRes.textContent = "";
    const resRes = document.getElementById("snapRestoreResult");
    if (resRes) resRes.textContent = "";
    renderSnapshotExportSummary();
    if (currentSnapPreview) {
      renderSnapshotPreview(currentSnapPreview);
    }
    openModal("taskSnapshotModal");
    syncAllDropdowns();
  }

  function renderSnapshotRoots() {
    const sec = document.getElementById("snapRootsSection");
    const box = document.getElementById("snapRootsContainer");
    if (!sec || !box) return;
    if (!Array.isArray(snapPathRemaps) || snapPathRemaps.length === 0) {
      sec.classList.add("hidden");
      setSafeHtml(box, "");
      return;
    }
    sec.classList.remove("hidden");
    setSafeHtml(box, snapPathRemaps
      .map((r, idx) => {
        const badgeCls = r.exists_on_disk ? "is-found" : "is-missing";
        const badgeTxt = r.exists_on_disk ? tr("snap_root_found") : tr("snap_root_missing");
        return `
          <div class="snapshot-root-row">
            <span class="mono" data-storm-tip="${escapeHtml(r.from_prefix)}" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${escapeHtml(r.from_prefix)} (${escapeHtml(formatNumber(r.task_count || 0))})</span>
            <span class="snapshot-root-badge ${badgeCls}">${escapeHtml(badgeTxt)}</span>
            <input class="snapshot-remap-input" type="text" data-remap-idx="${idx}" value="${escapeHtml(r.to_prefix)}" placeholder="${escapeHtml(tr("snap_remap_to"))}"/>
            <button class="btn-3d btn-ghost btn-sm" type="button" data-remap-browse="${idx}">${escapeHtml(tr("snap_browse_btn"))}</button>
          </div>`;
      })
      .join(""));
  }

  function renderSnapshotTaskList() {
    const listEl = document.getElementById("snapTaskList");
    if (!listEl) return;
    const tasks = (currentSnapPreview && Array.isArray(currentSnapPreview.tasks)) ? currentSnapPreview.tasks : [];
    const q = snapTaskFilter.trim().toLowerCase();
    const filtered = q
      ? tasks.filter((t) => {
          const hay = `${t.custom_name || ""} ${t.name || ""} ${t.save_path || ""} ${t.category || ""} ${(t.tags || []).join(" ")}`.toLowerCase();
          return hay.includes(q);
        })
      : tasks;
    if (filtered.length === 0) {
      setSafeHtml(listEl, `<div class="card-sub">${escapeHtml(tr("empty_filter_title"))}</div>`);
      return;
    }
    setSafeHtml(listEl, filtered
      .map((t) => {
        const displayName = t.custom_name || t.name || t.hash;
        const checked = snapSelectedHashes.has(t.hash) ? "checked" : "";
        const pills = [];
        if (t.already_exists) {
          pills.push(`<span class="snapshot-pill is-duplicate">${escapeHtml(tr("snap_badge_exists"))}</span>`);
        } else {
          pills.push(`<span class="snapshot-pill is-new">${escapeHtml(tr("snap_badge_new"))}</span>`);
        }
        if (t.has_bitv) {
          pills.push(`<span class="snapshot-pill is-bitv">${escapeHtml(tr("snap_badge_bitv"))}</span>`);
        }
        if (!t.has_torrent_file) {
          pills.push(`<span class="snapshot-pill is-magnet">${escapeHtml(tr("snap_badge_magnet"))}</span>`);
        }
        return `
          <label class="snapshot-task-item">
            <input class="snapshot-task-check" type="checkbox" data-snap-hash="${escapeHtml(t.hash)}" ${checked}/>
            <div class="snapshot-task-info">
              <span class="snapshot-task-name" data-storm-tip="${escapeHtml(displayName)}">${escapeHtml(displayName)}</span>
              <span class="snapshot-task-path" data-storm-tip="${escapeHtml(t.save_path || "-")}">${escapeHtml(t.save_path || "-")}</span>
            </div>
            <span class="snapshot-task-size">${escapeHtml(formatBytes(t.total_size_bytes || 0))}</span>
            <div class="snapshot-task-pills">${pills.join("")}</div>
          </label>`;
      })
      .join(""));
  }

  function renderSnapshotPreview(preview) {
    if (!preview) return;
    const sumEl = document.getElementById("snapRestoreSummary");
    const optSec = document.getElementById("snapRestoreOptionsSection");
    const pathEl = document.getElementById("snapPickedFilePath");
    if (pathEl) pathEl.textContent = preview.source_path || "";
    if (sumEl) {
      sumEl.classList.remove("hidden");
      const cards = [
        [tr("snap_file_summary"), formatNumber(preview.task_count || 0)],
        [tr("snap_include_bitv"), formatNumber(preview.bitv_files_count || 0)],
        [tr("snap_include_cat_tags"), `${formatNumber(preview.categories_count || 0)} / ${formatNumber(preview.tags_count || 0)}`],
        [tr("snap_modal_title"), preview.created_at_iso ? String(preview.created_at_iso).slice(0, 19).replace("T", " ") : "-"]
      ];
      setSafeHtml(sumEl, cards
        .map(([lbl, val]) => `<div class="snapshot-summary-card"><span class="snapshot-summary-label">${escapeHtml(lbl)}</span><span class="snapshot-summary-value">${escapeHtml(val)}</span></div>`)
        .join(""));
    }
    if (optSec) optSec.classList.remove("hidden");
    renderSnapshotRoots();
    renderSnapshotTaskList();
  }

  window.__stormTaskSnapshotExportResult = function (res) {
    const btn = document.getElementById("btnSnapDoExport");
    if (btn) btn.disabled = false;
    const out = document.getElementById("snapExportResult");
    if (!res || res.cancelled) return;
    if (res.error || res.ok === false) {
      const msg = res.error ? `${tr("snap_export_err")}: ${res.error}` : tr("snap_export_err");
      if (out) out.textContent = msg;
      window.__stormToast("error", tr("snap_export_err"));
      return;
    }
    const okMsg = `${tr("snap_export_ok")}: ${res.path || ""} (${formatNumber(res.task_count || 0)}, ${formatBytes(res.bytes_written || 0)})`;
    if (out) out.textContent = okMsg;
    window.__stormToast("success", tr("snap_export_ok"));
  };

  window.__stormTaskSnapshotPreview = function (preview) {
    const out = document.getElementById("snapRestoreResult");
    if (out) out.textContent = "";
    if (!preview || preview.cancelled) return;
    if (preview.error || preview.ok === false) {
      const msg = preview.error ? `${tr("snap_restore_err")}: ${preview.error}` : tr("snap_restore_err");
      if (out) out.textContent = msg;
      window.__stormToast("error", tr("snap_restore_err"));
      return;
    }
    currentSnapPreview = preview;
    snapSelectedHashes = new Set((preview.tasks || []).map((t) => t.hash).filter(Boolean));
    snapPathRemaps = (preview.detected_roots || []).map((r) => ({
      from_prefix: r.path || "",
      to_prefix: r.path || "",
      task_count: r.task_count || 0,
      exists_on_disk: !!r.exists_on_disk
    }));
    snapTaskFilter = "";
    const filterInp = document.getElementById("snapTaskSearch");
    if (filterInp) filterInp.value = "";
    setSnapshotTab("restore");
    renderSnapshotPreview(preview);
    const modal = document.getElementById("taskSnapshotModal");
    if (modal && modal.classList.contains("hidden")) {
      openModal("taskSnapshotModal");
      syncAllDropdowns();
    }
  };

  window.__stormTaskSnapshotRestoreResult = function (res) {
    const btn = document.getElementById("btnSnapDoRestore");
    if (btn) btn.disabled = false;
    const out = document.getElementById("snapRestoreResult");
    if (!res) return;
    if (res.error || res.ok === false) {
      const msg = res.error ? `${tr("snap_restore_err")}: ${res.error}` : tr("snap_restore_err");
      if (out) out.textContent = msg;
      window.__stormToast("error", tr("snap_restore_err"));
      return;
    }
    const parts = [
      `${tr("snap_restore_ok")}`,
      `+${formatNumber(res.restored_count || 0)}`,
      res.merged_count ? `~${formatNumber(res.merged_count)}` : "",
      res.skipped_count ? `=${formatNumber(res.skipped_count)}` : "",
      res.fastresume_applied ? `BitV:${formatNumber(res.fastresume_applied)}` : "",
      res.failed_count ? `!${formatNumber(res.failed_count)}` : ""
    ].filter(Boolean);
    if (out) out.textContent = parts.join(" | ");
    window.__stormToast(res.failed_count && !res.restored_count ? "error" : "success", tr("snap_restore_ok"));
    sendIpc("get_state", {});
  };

  window.__stormSnapshotDirPicked = function (path) {
    if (!path) return;
    const dirInp = document.getElementById("setAutoSnapDir");
    if (dirInp) dirInp.value = path;
    updateSettingsPatch({ auto_task_snapshot_dir: path });
  };

  window.__stormRemapFolderPicked = function (res) {
    if (!res || res.path == null) return;
    const idx = parseInt(res.index, 10);
    if (!Number.isFinite(idx) || !snapPathRemaps[idx]) return;
    snapPathRemaps[idx].to_prefix = String(res.path);
    const inp = document.querySelector(`[data-remap-idx="${idx}"]`);
    if (inp) inp.value = String(res.path);
  };

  window.__stormBackupResult = function (res) {
    if (!res) return;
    lastBackupResult = res;
    const lbl = document.getElementById("lblBackupResult");
    if (lbl && res.summary) {
      const cnt = res.summary.files_count ?? 0;
      const actionTxt = res.action === "import" ? tr("importBackupBtn", "Импорт бэкапа") : tr("exportBackupBtn", "Экспорт бэкапа");
      lbl.textContent = `${actionTxt}: ${res.path || ""} (${cnt})`;
    }
  };

  window.__stormReceiveDetail = function (detail) {
    if (
      detail &&
      detail.files_omitted &&
      currentDetail &&
      currentDetail.torrent &&
      detail.torrent &&
      currentDetail.torrent.hash === detail.torrent.hash &&
      Array.isArray(currentDetail.files) &&
      currentDetail.files.length > 0
    ) {
      detail.files = currentDetail.files;
      detail.files_omitted = false;
    }
    currentDetail = detail;
    if (detail && detail.torrent && detail.torrent.hash === selectedHash) {
      try {
        renderDetailsDrawer();
      } catch (err) {
        console.error("[STORM UI] __stormReceiveDetail:", err);
      }
    }
  };

  window.__stormMinervaResult = function (res) {
    if (!res) return;
    lastMinervaResult = res;
    const connected = !!(res.ok || res.connected);
    const url = res.minerva_url || res.url || (appState && appState.settings && appState.settings.minerva_url) || "http://127.0.0.1:3800";

    if (appState) {
      appState.minerva = Object.assign({}, appState.minerva || {}, {
        connected,
        url,
        version: res.version ?? (appState.minerva && appState.minerva.version),
        indexed_items: res.indexed_items ?? (appState.minerva && appState.minerva.indexed_items) ?? 0,
        last_sync: res.last_sync ?? (appState.minerva && appState.minerva.last_sync),
        error: connected ? null : (res.error || res.message || null),
        error_code: connected ? "" : (res.error_code || ""),
        status_code: res.status_code ?? null
      });
      appState.minerva_error_code = connected ? "" : (res.error_code || "");
    }

    const msgText = connected
      ? tr("minervaConnectedTo").replace(/\{url\}/g, url) + (res.version ? ` (${res.version})` : "")
      : formatMinervaError(res.error_code, url, res.status_code, res.error || res.message);

    const msgBox = document.getElementById("setMinervaMessage");
    if (msgBox) {
      msgBox.textContent = msgText;
      msgBox.className = `minerva-error-box ${connected ? "is-ok" : "is-err"}`;
    }

    try { renderSidebar(); } catch (err) { console.debug("[STORM]", err); }
    try { updateSettingsLiveIndicators(); } catch (err) { console.debug("[STORM]", err); }

    lastMinervaToastAt = Date.now();
    window.__stormToast(connected ? "success" : "error", msgText, true);
  };

  window.__stormToast = function (kind, msg, fromLocalizedMinerva, opts) {
    let text = String(msg || "");
    if (!fromLocalizedMinerva) {
      const lower = text.toLowerCase();
      const isRawMinervaMsg =
        lower.includes("error sending request") ||
        lower.includes("minerva") ||
        lower.includes("connection refused") ||
        lower.includes("10061");
      if (isRawMinervaMsg && Date.now() - lastMinervaToastAt < 600) {
        return;
      }
      if (lower.includes("error sending request for url")) {
        text = formatMinervaError("", "", null, text);
      }
    }
    if (opts && typeof opts.onUndo === "function" && window.STORM_PRISM && window.STORM_PRISM.Toast && typeof window.STORM_PRISM.Toast.show === "function") {
      window.STORM_PRISM.Toast.show(text, {
        onUndo: opts.onUndo,
        undoLabel: opts.undoLabel || trEx("toast_undo", "Отмена"),
        durationMs: opts.durationMs || 4200,
      });
      return;
    }
    const stack = document.getElementById("toastStack");
    if (!stack) return;
    const el = document.createElement("div");
    el.className = `toast ${kind || "info"}`;
    el.textContent = text;
    stack.appendChild(el);
    setTimeout(() => {
      const prefersReduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      if (prefersReduced) {
        el.remove();
        return;
      }
      el.classList.add("is-closing");
      let removed = false;
      const done = () => {
        if (removed) return;
        removed = true;
        el.remove();
      };
      el.addEventListener("transitionend", done, { once: true });
      setTimeout(done, 180);
    }, 4040);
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
    } else if (target === "set_temp_dir") {
      const tempInp = document.getElementById("setTempDir");
      if (tempInp) tempInp.value = path;
      updateSettingsPatch({ temp_dir: path });
    } else if (target === "auto_task_snapshot_dir" || target === "snapshot_dir") {
      window.__stormSnapshotDirPicked(path);
    } else if (target === "cat_save_path") {
      document.getElementById("catPathInput").value = path;
    } else if (target === "move_location" && selectedHashes.size > 0) {
      sendIpc("set_location", { hashes: Array.from(selectedHashes), location: path });
    } else if (target === "create_source_path") {
      const srcEl = document.getElementById("createSourcePath");
      if (srcEl) srcEl.value = path;
      const outEl = document.getElementById("createOutputPath");
      if (outEl && !outEl.value.trim()) {
        const trimmed = path.replace(/[\\/]+$/, "");
        outEl.value = `${trimmed}.torrent`;
      }
      sendIpc("inspect_create_source", { path });
    } else if (target === "create_output_path") {
      const outEl = document.getElementById("createOutputPath");
      if (outEl) outEl.value = path;
    } else if (target === "ip_blocklist_url") {
      const blEl = document.getElementById("setIpBlocklistUrl");
      if (blEl) blEl.value = path;
      updateSettingsPatch({ ip_blocklist_url: path });
    } else if (target === "rss_rule_save_path") {
      const rEl = document.getElementById("rssRuleSavePath");
      if (rEl) rEl.value = path;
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

  function hasAnyOpenOverlay() {
    if (activeCenteredPopup) return true;
    if (stormUniversalCtx && stormUniversalCtx.isOpen()) return true;
    if (document.querySelector(".modal-backdrop:not(.hidden)")) return true;
    const popBd = document.querySelector(".storm-popup-backdrop:not(.hidden)");
    if (popBd) return true;
    const dropEl = document.getElementById("dropOverlay");
    if (dropEl && !dropEl.classList.contains("hidden")) return true;
    return false;
  }

  function syncWinMaxSnapRect(force) {
    const btn = document.getElementById("btnWinMax");
    if (!btn) return;
    const modalOpen = hasAnyOpenOverlay();
    document.body.setAttribute("data-modal-open", modalOpen ? "1" : "0");
    const tb = document.getElementById("titlebar");
    const tbRect = tb ? tb.getBoundingClientRect() : null;
    const ratio = tbRect && tbRect.width > 0 ? (window.innerWidth / tbRect.width) : 1;
    const effZoom = Math.abs(ratio - 1) > 0.015 ? ratio : 1;
    const dpr = window.devicePixelRatio || 1;
    const k = effZoom * dpr;
    const r = btn.getBoundingClientRect();
    const visible = !modalOpen && r.width > 4 && r.height > 4 && getComputedStyle(btn).visibility !== "hidden";
    const payload = {
      visible,
      x: Math.round(r.left * k),
      y: Math.round(r.top * k),
      w: Math.round(r.width * k),
      h: Math.round(r.height * k)
    };
    const fp = `${payload.visible ? 1 : 0}|${payload.x},${payload.y},${payload.w},${payload.h}`;
    if (!force && fp === lastMaxBtnRectFp) return;
    lastMaxBtnRectFp = fp;
    sendIpc("set_max_btn_rect", payload);
  }

  window.__stormSnapMaxState = function (state) {
    const btn = document.getElementById("btnWinMax");
    if (!btn) return;
    btn.classList.toggle("snap-hover", state === "hover" || state === "active");
    btn.classList.toggle("snap-active", state === "active");
  };

  window.__stormWindowState = function (payload) {
    const isMax = !!(payload && (typeof payload === "object" ? payload.maximized : payload));
    document.body.classList.toggle("is-maximized", isMax);
    const maxBtn = document.getElementById("btnWinMax");
    if (maxBtn) {
      const tipKey = isMax ? "tip_restore" : "tip_max";
      const tipTxt = trEx(tipKey, isMax ? "Restore" : "Maximize");
      maxBtn.setAttribute("data-storm-tip", tipTxt);
      maxBtn.setAttribute("aria-label", tipTxt);
      setSafeHtml(maxBtn, isMax
        ? '<svg id="winMaxSvg" data-ico-exempt="true" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><rect x="2.75" y="5.5" width="7.5" height="7.5" rx="1.4"/><path d="M5.25 5.5V4.1A1.1 1.1 0 0 1 6.35 3h5.8a1.1 1.1 0 0 1 1.1 1.1v5.8a1.1 1.1 0 0 1-1.1 1.1h-1.9"/></svg>'
        : '<svg id="winMaxSvg" data-ico-exempt="true" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="3.5" y="3.5" width="9" height="9" rx="1.6"/></svg>');
    }
    requestAnimationFrame(() => syncWinMaxSnapRect(true));
  };

  window.__stormSetMaximized = function (flag) {
    window.__stormWindowState({ maximized: !!flag });
  };

  window.__stormOpenExitConfirm = function () {
    openExitConfirmModal();
  };

  window.__stormOnUpdateChecked = function (info) {
    const isManual = manualUpdateCheck;
    manualUpdateCheck = false;
    if (info && (info.update_available || info.has_update)) {
      if (appState) appState.update_info = info;
      renderHeaderAndKpis();
      openUpdateModal(info);
    } else if (isManual && info && info.error) {
      openUpdateInfoModal("error", info.error);
    }
  };

  window.__stormUpdateDownload = function (downloaded, total, pct, status) {
    const wrap = document.getElementById("updProgWrap");
    if (wrap) wrap.classList.remove("hidden");
    const bar = document.getElementById("updProgBar");
    const txt = document.getElementById("updProgTxt");
    const pNum = Math.max(0, Math.min(100, Number(pct) || 0));
    if (bar) bar.style.width = `${pNum}%`;
    if (txt) {
      const label = status || trEx("update_downloading", "Downloading update...");
      txt.textContent = `${pNum}% (${label})`;
    }
  };

  window.__stormOnUpdateError = function (errMsg) {
    manualUpdateCheck = false;
    openUpdateInfoModal("error", errMsg);
  };

  window.__stormDragOverlay = function (show) {
    const overlay = document.getElementById("dropOverlay");
    if (overlay) overlay.classList.toggle("hidden", !show);
    syncWinMaxSnapRect(true);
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
      } catch (err) { console.debug("[STORM]", err); }
    }
    uriEl.textContent = preview;
    uriEl.setAttribute("data-storm-tip", uri);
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
    const modal = document.getElementById("addModal");
    const modalOpen = modal && !modal.classList.contains("hidden");
    const input = document.getElementById("addMagnetInput");
    const magnetLines = val.split(/\r?\n/).map((s) => s.trim()).filter((s) => /^magnet:\?/i.test(s));
    if (modalOpen && activeAddTab === "magnet" && input && magnetLines.length > 0 && !input.value.trim()) {
      input.value = magnetLines.join("\n");
      updateAddMagnetCountPill();
      updateAddInfoGrid(pendingInspectPreview);
      inspectMagnetUrl(magnetLines[0], true);
      return;
    }
    if (magnetLines.length > 0) {
      window.__stormClipboardMagnet(magnetLines[0]);
      return;
    }
    if (modalOpen && input && !input.value.trim()) {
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
    if (e.target.closest(".storm-popup-backdrop") || e.target.closest(".is-centered-popup") || e.target.closest(".storm-ctx-menu")) {
      return;
    }
    if (!e.target.closest("#contextMenu")) {
      closeContextMenu();
    }
    if (!e.target.closest(".storm-dd") && !e.target.closest(".tag-picker")) {
      closeAllCustomPopups();
    }
    if (!e.target.closest("#tableColumnsWrap") && !e.target.closest("#colPickerPopover")) {
      closeColumnPickerPopover();
    }
    if (!e.target.closest(".inline-cat-popover") && !e.target.closest("[data-inline-cat]")) {
      closeInlineCategoryPopover();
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
    const sb = document.getElementById("sidebar");
    if (!resizer || !sb) return;
    let currentWidth = 268;
    let startX = 0;
    let startW = 268;
    resizer.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      const sc = cachedUiScale || 1;
      sidebarDragging = true;
      resizer.classList.add("dragging");
      sb.classList.add("is-resizing");
      startX = e.clientX;
      startW = Math.round(sb.getBoundingClientRect().width / sc) || 268;
      currentWidth = startW;
      if (typeof resizer.setPointerCapture === "function") {
        try { resizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
      }
      const onMove = (ev) => {
        if (!sidebarDragging) return;
        const curSc = cachedUiScale || 1;
        const isRtl = document.documentElement.dir === "rtl";
        const delta = (ev.clientX - startX) / curSc;
        const rawW = isRtl ? Math.round(startW - delta) : Math.round(startW + delta);
        currentWidth = Math.max(224, Math.min(560, rawW));
        document.documentElement.style.setProperty("--sidebar-width", `${currentWidth}px`);
        cachedCardsOffsetTop = -1;
      };
      const onUp = () => {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
        if (!sidebarDragging) return;
        sidebarDragging = false;
        resizer.classList.remove("dragging");
        sb.classList.remove("is-resizing");
        lastAppearanceKey = "";
        if (appState && appState.settings) appState.settings.sidebar_width = currentWidth;
        sendIpc("save_sidebar_width", { width: currentWidth });
        requestAnimationFrame(() => {
          redrawVisibleCanvases();
          if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
          syncWinMaxSnapRect();
        });
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onUp);
    });
    resizer.addEventListener("dblclick", () => {
      currentWidth = 268;
      document.documentElement.style.setProperty("--sidebar-width", "268px");
      lastAppearanceKey = "";
      cachedCardsOffsetTop = -1;
      if (appState && appState.settings) appState.settings.sidebar_width = 268;
      sendIpc("save_sidebar_width", { width: 268 });
      requestAnimationFrame(() => {
        redrawVisibleCanvases();
        syncWinMaxSnapRect();
      });
    });
  })();

  // Sidebar footer height resizer
  (() => {
    const resizer = document.getElementById("sidebarFooterResizer");
    const footer = document.getElementById("sidebarFooter");
    if (!resizer || !footer) return;
    resizer.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      const sc = cachedUiScale || 1;
      const startY = e.clientY;
      const startH = Math.round(footer.getBoundingClientRect().height / sc) || 132;
      let curH = startH;
      resizer.classList.add("is-resizing");
      if (typeof resizer.setPointerCapture === "function") {
        try { resizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
      }
      const onMove = (ev) => {
        const curSc = cachedUiScale || 1;
        curH = Math.max(72, Math.min(360, Math.round(startH - (ev.clientY - startY) / curSc)));
        footer.style.height = `${curH}px`;
      };
      const onUp = () => {
        resizer.classList.remove("is-resizing");
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
        saveLayoutPatch({ sidebarFooterHeight: curH });
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onUp);
    });
    resizer.addEventListener("dblclick", () => {
      footer.style.height = "";
      saveLayoutPatch({ sidebarFooterHeight: 0 });
    });
  })();

  // Speed chart height resizer
  (() => {
    const resizer = document.getElementById("speedChartResizer");
    const chartBody = document.getElementById("speedChartBody");
    const chartCard = document.getElementById("speedChartCard");
    if (!resizer || !chartBody) return;
    resizer.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      if (chartCard) chartCard.classList.remove("collapsed");
      const sc = cachedUiScale || 1;
      const startY = e.clientY;
      const startH = Math.round(chartBody.getBoundingClientRect().height / sc) || 116;
      let curH = startH;
      resizer.classList.add("is-resizing");
      if (typeof resizer.setPointerCapture === "function") {
        try { resizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
      }
      const onMove = (ev) => {
        const curSc = cachedUiScale || 1;
        curH = Math.max(72, Math.min(460, Math.round(startH + (ev.clientY - startY) / curSc)));
        chartBody.style.height = `${curH}px`;
        cachedCardsOffsetTop = -1;
        redrawVisibleCanvases();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
      };
      const onUp = () => {
        resizer.classList.remove("is-resizing");
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
        saveLayoutPatch({ speedChartHeight: curH });
        cachedCardsOffsetTop = -1;
        requestAnimationFrame(() => redrawVisibleCanvases());
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onUp);
    });
    resizer.addEventListener("dblclick", () => {
      chartBody.style.height = "";
      saveLayoutPatch({ speedChartHeight: 0 });
      cachedCardsOffsetTop = -1;
      requestAnimationFrame(() => {
        redrawVisibleCanvases();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
      });
    });
  })();

  // KPI stats grid height & column width resizers
  (() => {
    const hResizer = document.getElementById("statsGridResizer");
    const statsGrid = document.getElementById("statsGrid");
    if (!statsGrid) return;
    if (hResizer) {
      hResizer.addEventListener("pointerdown", (e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        e.stopPropagation();
        const sc = cachedUiScale || 1;
        const firstCard = statsGrid.querySelector(".stat-card");
        const startY = e.clientY;
        const startH = firstCard ? (Math.round(firstCard.getBoundingClientRect().height / sc) || 78) : 78;
        let curH = startH;
        hResizer.classList.add("is-resizing");
        if (typeof hResizer.setPointerCapture === "function") {
          try { hResizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
        }
        const onMove = (ev) => {
          const curSc = cachedUiScale || 1;
          curH = Math.max(64, Math.min(220, Math.round(startH + (ev.clientY - startY) / curSc)));
          statsGrid.querySelectorAll(".stat-card").forEach((c) => { c.style.minHeight = `${curH}px`; });
          cachedCardsOffsetTop = -1;
          if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
        };
        const onUp = () => {
          hResizer.classList.remove("is-resizing");
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          saveLayoutPatch({ statsHeight: curH });
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });
      hResizer.addEventListener("dblclick", () => {
        statsGrid.querySelectorAll(".stat-card").forEach((c) => { c.style.minHeight = ""; });
        saveLayoutPatch({ statsHeight: 0 });
        cachedCardsOffsetTop = -1;
      });
    }

    statsGrid.querySelectorAll(".kpi-col-resizer[data-kpi-split]").forEach((handle) => {
      const idx = parseInt(handle.getAttribute("data-kpi-split"), 10);
      if (Number.isNaN(idx) || idx < 0 || idx > 2) return;
      handle.addEventListener("pointerdown", (e) => {
        if (e.button !== 0 || window.innerWidth <= 1020) return;
        e.preventDefault();
        e.stopPropagation();
        const cards = Array.from(statsGrid.querySelectorAll(".stat-card"));
        if (cards.length !== 4) return;
        const sc = cachedUiScale || 1;
        const startX = e.clientX;
        const widths = cards.map((c) => Math.max(120, c.getBoundingClientRect().width / sc));
        const pairSum = widths[idx] + widths[idx + 1];
        const total = widths.reduce((a, b) => a + b, 0) || 1;
        let frWeights = widths.map((w) => (w / total) * 4);
        handle.classList.add("is-resizing");
        if (typeof handle.setPointerCapture === "function") {
          try { handle.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
        }
        const onMove = (ev) => {
          const curSc = cachedUiScale || 1;
          const dx = (ev.clientX - startX) / curSc;
          const nextA = Math.max(130, Math.min(pairSum - 130, widths[idx] + dx));
          const nextB = pairSum - nextA;
          const copy = widths.slice();
          copy[idx] = nextA;
          copy[idx + 1] = nextB;
          const sum = copy.reduce((a, b) => a + b, 0) || 1;
          frWeights = copy.map((w) => Number(((w / sum) * 4).toFixed(3)));
          statsGrid.style.setProperty("--kpi-grid-cols", frWeights.map((f) => `minmax(120px, ${f}fr)`).join(" "));
        };
        const onUp = () => {
          handle.classList.remove("is-resizing");
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          saveLayoutPatch({ statsCols: frWeights });
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });
      handle.addEventListener("dblclick", (e) => {
        e.preventDefault();
        e.stopPropagation();
        statsGrid.style.removeProperty("--kpi-grid-cols");
        saveLayoutPatch({ statsCols: null });
      });
    });
  })();

  // Grid column resizers for Detail Files & Add-Torrent virtual file table
  document.addEventListener("pointerdown", (e) => {
    const handle = e.target.closest(".grid-col-resizer[data-grid-resize]");
    if (!handle || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const key = handle.getAttribute("data-grid-resize");
    const map = {
      "detail-size": { css: "--detail-file-size-w", field: "detailFileSizeW", def: 100, min: 60, max: 260 },
      "detail-prog": { css: "--detail-file-prog-w", field: "detailFileProgW", def: 130, min: 70, max: 300 },
      "detail-prio": { css: "--detail-file-prio-w", field: "detailFilePrioW", def: 130, min: 76, max: 260 },
      "add-size": { css: "--add-vfile-size-w", field: "addVfileSizeW", def: 96, min: 60, max: 260 },
      "add-prio": { css: "--add-vfile-prio-w", field: "addVfilePrioW", def: 134, min: 84, max: 280 }
    };
    const cfg = map[key];
    if (!cfg) return;
    const sc = cachedUiScale || 1;
    const startX = e.clientX;
    const parentRect = handle.parentElement ? handle.parentElement.getBoundingClientRect() : null;
    const startW = parentRect ? Math.round(parentRect.width / sc) : cfg.def;
    let curW = startW;
    handle.classList.add("is-resizing");
    if (typeof handle.setPointerCapture === "function") {
      try { handle.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
    }
    const onMove = (ev) => {
      const curSc = cachedUiScale || 1;
      curW = Math.max(cfg.min, Math.min(cfg.max, Math.round(startW + (ev.clientX - startX) / curSc)));
      document.documentElement.style.setProperty(cfg.css, `${curW}px`);
    };
    const onUp = () => {
      handle.classList.remove("is-resizing");
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onUp);
      saveLayoutPatch({ [cfg.field]: curW });
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onUp);
  });
  document.addEventListener("dblclick", (e) => {
    const handle = e.target.closest(".grid-col-resizer[data-grid-resize]");
    if (!handle) return;
    e.preventDefault();
    e.stopPropagation();
    const map = {
      "detail-size": { css: "--detail-file-size-w", field: "detailFileSizeW" },
      "detail-prog": { css: "--detail-file-prog-w", field: "detailFileProgW" },
      "detail-prio": { css: "--detail-file-prio-w", field: "detailFilePrioW" },
      "add-size": { css: "--add-vfile-size-w", field: "addVfileSizeW" },
      "add-prio": { css: "--add-vfile-prio-w", field: "addVfilePrioW" }
    };
    const cfg = map[handle.getAttribute("data-grid-resize")];
    if (!cfg) return;
    document.documentElement.style.removeProperty(cfg.css);
    saveLayoutPatch({ [cfg.field]: 0 });
  });

  document.getElementById("btnWinMin").addEventListener("click", () => sendIpc("window_minimize", {}));
  document.getElementById("btnWinMax").addEventListener("click", () => sendIpc("window_toggle_maximize", {}));
  document.getElementById("btnWinClose").addEventListener("click", () => sendIpc("window_request_close", {}));
  document.getElementById("btnExitCancel").addEventListener("click", () => closeModalAnimated("exitConfirmModal"));
  document.getElementById("btnExitConfirm").addEventListener("click", () => {
    closeModalAnimated("exitConfirmModal");
    sendIpc("confirm_exit", {});
  });
  let mobileDrawerOpen = false;
  function setMobileDrawerOpen(open) {
    mobileDrawerOpen = !!open;
    document.body.classList.toggle("mobile-drawer-open", mobileDrawerOpen);
    const sbBtn = document.getElementById("btnToggleSidebar");
    if (sbBtn && window.innerWidth <= 860) {
      sbBtn.classList.toggle("active", mobileDrawerOpen);
    }
  }
  const sidebarScrimEl = document.getElementById("sidebarScrim");
  if (sidebarScrimEl) {
    sidebarScrimEl.addEventListener("click", () => setMobileDrawerOpen(false));
  }
  window.__stormOnBack = function () {
    const openModalEl = document.querySelector(".modal-backdrop:not(.hidden)");
    if (openModalEl && openModalEl.id) {
      closeModalAnimated(openModalEl.id);
      return true;
    }
    if (mobileDrawerOpen) {
      setMobileDrawerOpen(false);
      return true;
    }
    return false;
  };
  window.__stormHandleSseAction = function (msg) {
    if (msg && msg.event === "action" && window.StormAndroid && typeof window.StormAndroid.onAction === "function") {
      window.StormAndroid.onAction(String(msg.action || ""));
    }
  };
  window.__stormSetFullscreen = function (active) {
    isWindowFullscreen = !!active;
    document.body.classList.toggle("storm-fullscreen", isWindowFullscreen);
    document.documentElement.dataset.stormFullscreen = isWindowFullscreen ? "1" : "0";
  };

  function toggleWindowFullscreen(targetState) {
    const next = typeof targetState === "boolean"
      ? targetState
      : !(isWindowFullscreen || !!document.fullscreenElement);
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      sendIpc("toggle_fullscreen", { fullscreen: next });
      return;
    }
    if (next) {
      if (document.documentElement.requestFullscreen && !document.fullscreenElement) {
        document.documentElement.requestFullscreen().catch((err) => console.debug("[STORM] requestFullscreen:", err));
      }
      window.__stormSetFullscreen(true);
    } else {
      if (document.exitFullscreen && document.fullscreenElement) {
        document.exitFullscreen().catch((err) => console.debug("[STORM] exitFullscreen:", err));
      }
      window.__stormSetFullscreen(false);
    }
  }

  document.addEventListener("fullscreenchange", () => {
    window.__stormSetFullscreen(!!document.fullscreenElement);
  });

  function isTypingTarget(el) {
    if (!el) return false;
    const tag = el.tagName;
    return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || !!el.isContentEditable;
  }

  document.getElementById("btnToggleSidebar").addEventListener("click", () => {
    if (window.innerWidth <= 860) {
      setMobileDrawerOpen(!mobileDrawerOpen);
      return;
    }
    const currentlyCollapsed =
      document.body.classList.contains("sidebar-collapsed") ||
      document.body.classList.contains("icon-only-nav") ||
      document.body.getAttribute("data-icon-only") === "1";
    const nextCollapsed = !currentlyCollapsed;
    document.body.classList.toggle("sidebar-collapsed", nextCollapsed);
    if (!nextCollapsed) {
      document.body.classList.remove("icon-only-nav");
      document.body.setAttribute("data-icon-only", "0");
    }
    document.getElementById("btnToggleSidebar").classList.toggle("active", nextCollapsed);
    if (appState && appState.settings) {
      appState.settings.sidebar_collapsed = nextCollapsed;
      if (!nextCollapsed && appState.settings.icon_only_nav) {
        appState.settings.icon_only_nav = false;
        updateSettingsPatch({ icon_only_nav: false, sidebar_collapsed: false });
        return;
      }
    }
    sendIpc("save_sidebar_collapsed", { collapsed: nextCollapsed });
  });
  document.getElementById("btnCompact").addEventListener("click", () => {
    const nextCompact = !(appState && appState.settings && appState.settings.compact_mode);
    if (appState && appState.settings) {
      appState.settings.compact_mode = nextCompact;
    }
    if (nextCompact) {
      const drawer = document.getElementById("detailsDrawer");
      if (drawer) drawer.classList.add("collapsed");
    }
    sendIpc("window_toggle_compact", { compact_mode: nextCompact });
  });
  document.getElementById("btnTitleAltSpeed").addEventListener("click", () => sendIpc("toggle_alt_speed", {}));
  document.getElementById("btnToggleMiniWidget").addEventListener("click", () => sendIpc("toggle_floating_widget", {}));
  document.getElementById("btnOpenGuide").addEventListener("click", openGuideModal);
  document.getElementById("btnSettings").addEventListener("click", () => openSettingsModal("appearance"));
  document.getElementById("runtimeBadgesBar").addEventListener("click", (e) => {
    const pill = e.target.closest("[data-runtime-tab]");
    if (pill) openSettingsModal(pill.getAttribute("data-runtime-tab") || "automation");
  });
  document.getElementById("btnUpdatePill").addEventListener("click", () => {
    if (appState && appState.update_info) {
      openUpdateModal(appState.update_info);
    }
  });

  // Sidebar navigation, categories, tags, MINERVA footer
  document.getElementById("statusFilterNav").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-filter]");
    if (!btn) return;
    activeFilter = btn.getAttribute("data-filter") || "all";
    renderSidebar();
    renderToolbarState();
    renderTorrentsList();
    renderDetailsDrawer();
  });
  const hypHorizNavEl = document.getElementById("hypHorizNav");
  if (hypHorizNavEl) {
    hypHorizNavEl.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-filter]");
      if (!btn) return;
      activeFilter = btn.getAttribute("data-filter") || "all";
      renderSidebar();
      renderToolbarState();
      renderTorrentsList();
      renderDetailsDrawer();
    });
  }

  document.getElementById("btnCreateCategory").addEventListener("click", () => {
    document.getElementById("catOldName").value = "";
    document.getElementById("lblCategoryModalTitle").textContent = trEx("create_category");
    document.getElementById("catNameInput").value = "";
    document.getElementById("catPathInput").value = (appState && appState.settings && appState.settings.download_dir) || "";
    openModal("categoryModal");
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
      openModal("categoryModal");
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
    selectTorrentHash(null);
    lastClickedHash = null;
    const drawer = document.getElementById("detailsDrawer");
    if (drawer) drawer.classList.add("collapsed");
    syncSelectionUiFast();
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
  document.getElementById("btnToolbarAddFile").addEventListener("click", () => sendIpc("pick_torrent_file", {}));
  document.getElementById("btnToolbarAddMagnet").addEventListener("click", () => openAddModal("magnet"));
  document.getElementById("btnEmptyAddFile").addEventListener("click", () => sendIpc("pick_torrent_file", {}));
  document.getElementById("btnEmptyAddMagnet").addEventListener("click", () => openAddModal("magnet"));

  function allTorrentHashes() {
    return ((appState && appState.torrents) || []).map((t) => t.hash).filter(Boolean);
  }

  document.getElementById("btnToolbarStart").addEventListener("click", () => {
    const hashes = allTorrentHashes();
    if (hashes.length > 0) {
      sendIpc("resume", { hashes });
      window.__stormToast("info", trEx("toast_resumed_all", "Торренты запущены"), false, {
        onUndo: () => sendIpc("pause", { hashes }),
        undoLabel: trEx("toast_undo", "Отмена"),
      });
    }
  });
  document.getElementById("btnToolbarPause").addEventListener("click", () => {
    const hashes = allTorrentHashes();
    if (hashes.length > 0) {
      sendIpc("pause", { hashes });
      window.__stormToast("info", trEx("toast_paused_all", "Торренты приостановлены"), false, {
        onUndo: () => sendIpc("resume", { hashes }),
        undoLabel: trEx("toast_undo", "Отмена"),
      });
    }
  });
  function toggleForceStartForHashes(hashes) {
    if (!hashes || hashes.length === 0) return;
    const all = (appState && appState.torrents) || [];
    const targetSet = new Set(hashes);
    const items = all.filter((x) => targetSet.has(x.hash));
    const allForced = items.length > 0 && items.every((x) => !!x.force_start);
    sendIpc("set_force_start", { hashes, value: !allForced });
  }

  document.getElementById("btnToolbarForceStart").addEventListener("click", () => {
    const hashes = allTorrentHashes();
    if (hashes.length > 0) toggleForceStartForHashes(hashes);
  });
  document.getElementById("btnToolbarRecheck").addEventListener("click", () => {
    const hashes = allTorrentHashes();
    if (hashes.length > 0) sendIpc("recheck", { hashes });
  });
  document.getElementById("btnToolbarDelete").addEventListener("click", () => {
    requestDeleteTorrents(Array.from(selectedHashes));
  });
  document.getElementById("btnOpenCreator").addEventListener("click", openCreateTorrentModal);
  document.getElementById("btnOpenRss").addEventListener("click", openRssModal);
  document.getElementById("btnOpenStats").addEventListener("click", openStatsModal);
  document.getElementById("btnTaskSnapshots").addEventListener("click", () => openTaskSnapshotModal("export"));

  // Table Column Picker Popover & Column Resizing
  document.getElementById("btnTableColumns").addEventListener("click", (e) => {
    e.stopPropagation();
    const pop = document.getElementById("colPickerPopover");
    if (!pop) return;
    const willShow = pop.classList.contains("hidden");
    if (willShow) {
      closeInlineCategoryPopover();
      renderColumnPicker();
      pop.classList.remove("hidden");
      positionColPickerPopover();
    } else {
      closeColumnPickerPopover();
    }
  });
  const btnCloseColPicker = document.getElementById("btnCloseColPicker");
  if (btnCloseColPicker) {
    btnCloseColPicker.addEventListener("click", (e) => {
      e.stopPropagation();
      closeColumnPickerPopover();
    });
  }
  document.getElementById("colPickerList").addEventListener("change", (e) => {
    const chk = e.target.closest("[data-col-toggle]");
    if (!chk || !appState || !appState.settings) return;
    const colId = chk.getAttribute("data-col-toggle");
    const cols = getEffectiveTableColumns();
    const target = cols.find((c) => c.id === colId);
    if (!target) return;
    target.visible = chk.checked;
    if (!cols.some((c) => c.visible)) {
      target.visible = true;
      chk.checked = true;
      return;
    }
    appState.settings.table_columns = cols;
    lastTableColsKey = "";
    lastTableVisibleColsKey = "";
    renderTorrentsList();
    sendIpc("save_table_columns", { columns: cols });
  });
  document.getElementById("btnResetTableColumns").addEventListener("click", () => {
    try { localStorage.removeItem(STORM_TABLE_COLS_KEY); } catch (err) { console.debug("[STORM]", err); }
    if (!appState || !appState.settings) return;
    const fresh = DEFAULT_TABLE_COLUMNS.map((c) => Object.assign({}, c));
    appState.settings.table_columns = fresh;
    lastTableColsKey = "";
    lastTableVisibleColsKey = "";
    renderColumnPicker();
    renderTorrentsList();
    sendIpc("save_table_columns", { columns: fresh });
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
    const card = document.getElementById("speedChartCard");
    card.classList.toggle("collapsed");
    cachedCardsOffsetTop = -1;
    if (!card.classList.contains("collapsed")) {
      requestAnimationFrame(() => {
        redrawVisibleCanvases();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
      });
    } else if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) {
      requestAnimationFrame(() => renderVirtualizedSliceOnly());
    }
  });

  // Table header sorting & smooth zoom-aware pointer column resizing (all cols incl. actions)
  document.getElementById("torrentTableHead").addEventListener("pointerdown", (e) => {
    const handle = e.target.closest(".col-resizer[data-col-resize]");
    if (!handle || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const colId = handle.getAttribute("data-col-resize");
    const th = handle.closest("th");
    const tableEl = document.getElementById("torrentTable");
    const colgroupEl = document.getElementById("torrentTableColGroup");
    if (!th || !colId) return;
    const isActions = colId === "actions";
    const minW = isActions ? 64 : 48;
    const maxW = isActions ? 260 : 1400;
    const sc = cachedUiScale || 1;
    const startX = e.clientX;
    const allThs = Array.from(document.querySelectorAll("#torrentTableHead th"));
    const allCols = colgroupEl ? Array.from(colgroupEl.querySelectorAll("col")) : [];
    const snappedWidths = allThs.map((el) => Math.max(48, Math.round(el.getBoundingClientRect().width / sc)));
    const dragIdx = allThs.indexOf(th);
    if (dragIdx < 0) return;
    allThs.forEach((el, i) => {
      el.style.width = `${snappedWidths[i]}px`;
      if (allCols[i]) allCols[i].style.width = `${snappedWidths[i]}px`;
    });
    const baseTotal = snappedWidths.reduce((a, b) => a + b, 0);
    if (tableEl) {
      tableEl.style.minWidth = "0";
      tableEl.style.width = `${baseTotal}px`;
    }
    const startW = snappedWidths[dragIdx] || 100;
    const matchingCol = allCols[dragIdx] || null;
    tableColResizing = true;
    handle.classList.add("resizing", "is-resizing");
    if (typeof handle.setPointerCapture === "function") {
      try { handle.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
    }
    let finalW = startW;

    const onMove = (mv) => {
      const curSc = cachedUiScale || 1;
      finalW = Math.max(minW, Math.min(maxW, Math.round(startW + (mv.clientX - startX) / curSc)));
      th.style.width = `${finalW}px`;
      if (matchingCol) matchingCol.style.width = `${finalW}px`;
      if (tableEl) {
        tableEl.style.width = `${Math.max(400, baseTotal + (finalW - startW))}px`;
      }
    };
    const onUp = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      window.removeEventListener("pointercancel", onUp);
      if (tableEl) {
        tableEl.style.minWidth = "";
      }
      handle.classList.remove("resizing", "is-resizing");
      setTimeout(() => { tableColResizing = false; }, 50);
      saveTableColWidthLocal(colId, finalW);
      if (!isActions && appState && appState.settings) {
        const cols = getEffectiveTableColumns();
        const found = cols.find((c) => c.id === colId);
        if (found) found.width = finalW;
        appState.settings.table_columns = cols;
        lastTableColsKey = "";
        sendIpc("save_table_columns", { columns: cols });
      } else {
        lastTableColsKey = "";
      }
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onUp);
  });

  // Double-click column resizer to auto-fit column width to visible header/cells
  document.getElementById("torrentTableHead").addEventListener("dblclick", (e) => {
    const handle = e.target.closest(".col-resizer[data-col-resize]");
    if (!handle) return;
    e.preventDefault();
    e.stopPropagation();
    const colId = handle.getAttribute("data-col-resize");
    const th = handle.closest("th");
    const tableEl = document.getElementById("torrentTable");
    const colgroupEl = document.getElementById("torrentTableColGroup");
    if (!th || !colId || !tableEl) return;
    const isActions = colId === "actions";
    const thIdx = Array.from(th.parentElement.children).indexOf(th);
    let maxTextPx = isActions ? 86 : 64;
    if (!isActions) {
      const span = th.querySelector("span");
      if (span) maxTextPx = Math.max(maxTextPx, Math.ceil(span.scrollWidth + 34));
      const rows = tableEl.querySelectorAll("tbody tr:not(.virtual-spacer)");
      for (let i = 0; i < rows.length && i < 60; i += 1) {
        const td = rows[i].children[thIdx];
        if (td) maxTextPx = Math.max(maxTextPx, Math.min(900, Math.ceil(td.scrollWidth + 24)));
      }
    }
    const fitW = Math.max(isActions ? 64 : 64, Math.min(isActions ? 260 : 900, maxTextPx));
    th.style.width = `${fitW}px`;
    const matchingCol = colgroupEl ? colgroupEl.querySelector(`col[data-col-id="${CSS.escape ? CSS.escape(colId) : colId}"]`) : null;
    if (matchingCol) matchingCol.style.width = `${fitW}px`;
    saveTableColWidthLocal(colId, fitW);
    if (!isActions && appState && appState.settings) {
      const cols = getEffectiveTableColumns();
      const found = cols.find((c) => c.id === colId);
      if (found) found.width = fitW;
      appState.settings.table_columns = cols;
      lastTableColsKey = "";
      sendIpc("save_table_columns", { columns: cols });
    } else {
      lastTableColsKey = "";
    }
  });

  document.getElementById("torrentTableHead").addEventListener("click", (e) => {
    if (tableColResizing || e.target.closest(".col-resizer")) return;
    const th = e.target.closest("th.sortable[data-sort], th[data-col-sort]");
    if (!th) return;
    const col = th.getAttribute("data-sort") || th.getAttribute("data-col-sort");
    if (!col) return;
    const s = (appState && appState.settings) || {};
    const nextDesc = s.sort_by === col ? !(s.sort_desc !== false) : true;
    updateSettingsPatch({ sort_by: col, sort_desc: nextDesc });
  });

  // Torrent selection, double-click open folder, actions, and right-click context menu
  function handleTorrentRowClick(e) {
    if (e.target.closest(".inline-rename-input")) {
      e.stopPropagation();
      return;
    }
    const catBtn = e.target.closest("[data-inline-cat]");
    if (catBtn) {
      e.stopPropagation();
      const catHash = catBtn.getAttribute("data-inline-cat");
      if (catHash) openInlineCategoryPopover(catHash, catBtn);
      return;
    }
    const actBtn = e.target.closest("[data-card-act]");
    if (actBtn) {
      e.stopPropagation();
      const act = actBtn.getAttribute("data-card-act");
      const hash = actBtn.getAttribute("data-hash");
      if (act === "pause") sendIpc("pause", { hashes: [hash] });
      else if (act === "resume") sendIpc("resume", { hashes: [hash] });
      else if (act === "reseed") openReseedModal(hash);
      else if (act === "open_folder") sendIpc("open_folder", { hash });
      else if (act === "delete") requestDeleteTorrents([hash]);
      return;
    }

    const row = e.target.closest("[data-hash]");
    if (!row) return;
    const hash = row.getAttribute("data-hash");
    if (e.shiftKey && lastClickedHash) {
      const list = lastFilteredTorrents;
      const idxA = lastFilteredIndexByHash.get(lastClickedHash);
      const idxB = lastFilteredIndexByHash.get(hash);
      if (idxA !== undefined && idxB !== undefined) {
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
    const nextHash = selectedHashes.has(hash)
      ? hash
      : (selectedHashes.size > 0 ? (selectedHashes.values().next().value || null) : null);
    selectTorrentHash(nextHash);
    const drawer = document.getElementById("detailsDrawer");
    if (drawer) {
      drawer.classList.toggle("collapsed", !selectedHash);
    }
    syncSelectionUiFast();
    if (drawer && !drawer.classList.contains("collapsed")) {
      renderDetailsDrawer();
    }
  }

  function handleTorrentRowDblClick(e) {
    if (e.target.closest("input, a")) return;
    const catBtn = e.target.closest("[data-inline-cat], td[data-col='category']");
    if (catBtn) {
      e.preventDefault();
      e.stopPropagation();
      const row = e.target.closest("[data-hash]");
      if (row) openInlineCategoryPopover(row.getAttribute("data-hash"), catBtn);
      return;
    }
    const nameCell = e.target.closest('td[data-col="name"], .torrent-name, .torrent-title');
    if (nameCell) {
      const row = e.target.closest("[data-hash]");
      if (row) {
        e.preventDefault();
        e.stopPropagation();
        startInlineTorrentRename(nameCell, row.getAttribute("data-hash"));
        return;
      }
    }
    if (e.target.closest("button")) return;
    const row = e.target.closest("[data-hash]");
    if (!row) return;
    const hash = row.getAttribute("data-hash");
    if (hash) sendIpc("open_folder", { hash });
  }

  function handleTorrentContextMenu(e) {
    const row = e.target.closest("[data-hash]");
    if (!row) return;
    e.preventDefault();
    e.stopPropagation();
    if (stormUniversalCtx) stormUniversalCtx.close();
    const hash = row.getAttribute("data-hash");
    if (!selectedHashes.has(hash)) {
      selectedHashes.clear();
      selectedHashes.add(hash);
    }
    selectTorrentHash(hash);
    contextTargetHash = hash;
    syncSelectionUiFast();

    const menu = document.getElementById("contextMenu");
    closeAllCustomPopups();
    closeColumnPickerPopover();
    openCenteredPopupElement(menu, trEx("actions_menu_title", "Actions"), () => {
      contextTargetHash = null;
    });
  }

  document.getElementById("torrentCardsList").addEventListener("click", handleTorrentRowClick);
  document.getElementById("torrentTableBody").addEventListener("click", handleTorrentRowClick);
  document.getElementById("torrentCardsList").addEventListener("dblclick", handleTorrentRowDblClick);
  document.getElementById("torrentTableBody").addEventListener("dblclick", handleTorrentRowDblClick);
  document.getElementById("torrentCardsList").addEventListener("contextmenu", handleTorrentContextMenu);
  document.getElementById("torrentTableBody").addEventListener("contextmenu", handleTorrentContextMenu);

  function attachVirtualScrollListener(scrollEl, isTableWrap) {
    if (!scrollEl) return;
    scrollEl.addEventListener("scroll", () => {
      if (lastFilteredTorrents.length <= VIRTUAL_THRESHOLD) return;
      const prevTop = lastScrollPosByEl.get(scrollEl) || 0;
      const curTop = scrollEl.scrollTop;
      lastScrollPosByEl.set(scrollEl, curTop);
      const jumpThreshold = Math.max(120, (scrollEl.clientHeight || 400) * 0.25);
      // Single-pass update: sync immediately on large jumps (0 blank frames) without duplicate rAF.
      if (Math.abs(curTop - prevTop) >= jumpThreshold) {
        if (isTableWrap && tableWrapScrollRaf !== null) {
          cancelAnimationFrame(tableWrapScrollRaf);
          tableWrapScrollRaf = null;
        } else if (!isTableWrap && mainListScrollRaf !== null) {
          cancelAnimationFrame(mainListScrollRaf);
          mainListScrollRaf = null;
        }
        renderVirtualizedSliceOnly();
        return;
      }
      if (isTableWrap) {
        if (tableWrapScrollRaf !== null) return;
        tableWrapScrollRaf = requestAnimationFrame(() => {
          tableWrapScrollRaf = null;
          renderVirtualizedSliceOnly();
        });
      } else {
        if (mainListScrollRaf !== null) return;
        mainListScrollRaf = requestAnimationFrame(() => {
          mainListScrollRaf = null;
          renderVirtualizedSliceOnly();
        });
      }
    }, { passive: true });
  }
  attachVirtualScrollListener(document.getElementById("mainScroll"), false);
  attachVirtualScrollListener(document.getElementById("torrentTableWrap"), true);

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
    else if (cmd === "force_start") toggleForceStartForHashes(hashes);
    else if (cmd === "open_folder") sendIpc("open_folder", { hash });
    else if (cmd === "copy_magnet" && t) copyToClipboard(t.magnet_uri || `magnet:?xt=urn:btih:${t.hash}`);
    else if (cmd === "copy_hash") copyToClipboard(hash);
    else if (cmd === "rename") openActionModal("rename", hash);
    else if (cmd === "move_location") sendIpc("browse_folder", { target: "move_location" });
    else if (cmd === "set_category") openActionModal("set_category", hash);
    else if (cmd === "add_tag") openActionModal("add_tag", hash);
    else if (cmd === "queue_top") sendIpc("queue_action", { hashes, action: "top" });
    else if (cmd === "queue_up") sendIpc("queue_action", { hashes, action: "up" });
    else if (cmd === "queue_down") sendIpc("queue_action", { hashes, action: "down" });
    else if (cmd === "queue_bottom") sendIpc("queue_action", { hashes, action: "bottom" });
    else if (cmd === "boost_trackers") sendIpc("boost_trackers", { hashes });
    else if (cmd === "reseed_request") openReseedModal(hash);
    else if (cmd === "recheck") sendIpc("recheck", { hashes });
    else if (cmd === "delete") requestDeleteTorrents(hashes);
  });

  // Details Drawer tabs, resizer, and controls
  document.getElementById("detailsTabs").addEventListener("click", (e) => {
    const tabBtn = e.target.closest("[data-detail-tab]");
    if (!tabBtn) return;
    activeDetailTab = tabBtn.getAttribute("data-detail-tab") || "general";
    if (!cachedDetailsTabBtns) {
      cachedDetailsTabBtns = Array.from(document.querySelectorAll("#detailsTabs .details-tab"));
    }
    for (let i = 0; i < cachedDetailsTabBtns.length; i += 1) {
      const b = cachedDetailsTabBtns[i];
      b.classList.toggle("active", b.getAttribute("data-detail-tab") === activeDetailTab);
    }
    const paneMap = {
      general: "paneGeneral",
      files: "paneFiles",
      trackers: "paneTrackers",
      peers: "panePeers",
      graph: "paneGraph",
      log: "paneLog"
    };
    if (!cachedDetailsPaneEls) {
      cachedDetailsPaneEls = Array.from(document.querySelectorAll(".details-pane"));
    }
    const targetPaneId = paneMap[activeDetailTab];
    for (let i = 0; i < cachedDetailsPaneEls.length; i += 1) {
      const p = cachedDetailsPaneEls[i];
      p.classList.toggle("active", p.id === targetPaneId);
    }
    const drawer = document.getElementById("detailsDrawer");
    if (drawer.classList.contains("collapsed")) drawer.classList.remove("collapsed");
    cachedCardsOffsetTop = -1;
    sendIpc("set_detail_view_state", {
      open: true,
      tab: activeDetailTab,
      hash: selectedHash,
      request_now: Boolean(selectedHash && selectedHashes.size <= 1 && activeDetailTab === "files")
    });
    if (selectedHash && selectedHashes.size <= 1) sendIpc("set_selected_torrent", { hash: selectedHash, drawer_open: true, include_files: activeDetailTab === "files" });
    renderDetailsDrawer();
    requestAnimationFrame(() => redrawVisibleCanvases());
  });

  document.getElementById("btnToggleDrawer").addEventListener("click", () => {
    const drawer = document.getElementById("detailsDrawer");
    drawer.classList.toggle("collapsed");
    const isOpen = !drawer.classList.contains("collapsed");
    cachedCardsOffsetTop = -1;
    sendIpc("set_detail_view_state", {
      open: isOpen,
      tab: activeDetailTab,
      hash: selectedHash,
      request_now: isOpen && Boolean(selectedHash && activeDetailTab === "files")
    });
    if (isOpen && selectedHash) {
      selectTorrentHash(selectedHash);
      renderDetailsDrawer();
      requestAnimationFrame(() => redrawVisibleCanvases());
    }
    requestAnimationFrame(() => {
      if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
    });
  });

  // Drawer drag-resize (zoom-aware, pointer capture, drag-open from collapsed, persisted + dblclick reset)
  (() => {
    const resizer = document.getElementById("detailsResizer");
    const drawer = document.getElementById("detailsDrawer");
    if (!resizer || !drawer) return;
    resizer.setAttribute("data-storm-tip", trEx("tip_resize_block", "Перетащите для изменения высоты (двойной клик - сброс)"));
    resizer.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      const wasCollapsed = drawer.classList.contains("collapsed");
      drawer.classList.remove("collapsed");
      drawer.classList.add("is-resizing");
      resizer.classList.add("is-resizing");
      if (typeof resizer.setPointerCapture === "function") {
        try { resizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("[STORM]", err); }
      }
      const statusBar = document.getElementById("statusBar");
      let finalH = Math.round(drawer.getBoundingClientRect().height / (cachedUiScale || 1)) || 270;
      const onMove = (ev) => {
        const sc = cachedUiScale || 1;
        const barH = statusBar ? statusBar.getBoundingClientRect().height / sc : 28;
        const maxH = Math.max(180, Math.round((window.innerHeight || 800) / sc - 130));
        const rawH = Math.round((window.innerHeight - ev.clientY) / sc - barH);
        finalH = Math.max(110, Math.min(maxH, rawH));
        drawer.style.height = `${finalH}px`;
        cachedCardsOffsetTop = -1;
        redrawVisibleCanvases();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
      };
      const onUp = () => {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
        drawer.classList.remove("is-resizing");
        resizer.classList.remove("is-resizing");
        saveLayoutPatch({ detailsHeight: finalH });
        cachedCardsOffsetTop = -1;
        if (wasCollapsed) {
          sendIpc("set_detail_view_state", {
            open: true,
            tab: activeDetailTab,
            hash: selectedHash,
            request_now: Boolean(selectedHash && activeDetailTab === "files")
          });
          if (selectedHash) selectTorrentHash(selectedHash);
          renderDetailsDrawer();
        }
        requestAnimationFrame(() => {
          redrawVisibleCanvases();
          if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
        });
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onUp);
    });
    resizer.addEventListener("dblclick", (e) => {
      e.preventDefault();
      e.stopPropagation();
      drawer.style.height = "270px";
      saveLayoutPatch({ detailsHeight: 270 });
      cachedCardsOffsetTop = -1;
      requestAnimationFrame(() => {
        redrawVisibleCanvases();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) renderVirtualizedSliceOnly();
      });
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
  document.getElementById("selDetailCategory").addEventListener("change", (e) => {
    if (selectedHash) sendIpc("set_category", { hashes: [selectedHash], category: e.target.value || "" });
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

  // Detail Files tree/list view, expand/collapse, search, live priority, inline rename & stream
  document.getElementById("btnDetailFilesTree").addEventListener("click", () => {
    detailFilesViewMode = "tree";
    lastDetailFilesStructureKey = "";
    renderDetailsDrawer();
  });
  document.getElementById("btnDetailFilesList").addEventListener("click", () => {
    detailFilesViewMode = "list";
    lastDetailFilesStructureKey = "";
    renderDetailsDrawer();
  });
  document.getElementById("btnDetailFilesExpandAll").addEventListener("click", () => {
    if (!selectedHash || !detailTreeCache.folderByPath) return;
    const set = new Set();
    for (const p of detailTreeCache.folderByPath.keys()) {
      if (p) set.add(p);
    }
    detailExpandedFolders.set(selectedHash, set);
    detailFolderInitDone.add(selectedHash);
    lastDetailFilesStructureKey = "";
    renderDetailsDrawer();
  });
  document.getElementById("btnDetailFilesCollapseAll").addEventListener("click", () => {
    if (!selectedHash) return;
    detailExpandedFolders.set(selectedHash, new Set());
    detailFolderInitDone.add(selectedHash);
    lastDetailFilesStructureKey = "";
    renderDetailsDrawer();
  });

  document.getElementById("detailFileFilterInput").addEventListener("input", (e) => {
    detailFileFilterQuery = e.target.value || "";
    applyDetailFileFilter();
  });

  function setDetailFilteredSelection(included) {
    if (!selectedHash || !currentDetail || !Array.isArray(currentDetail.files)) return;
    const q = detailFileFilterQuery.trim().toLowerCase();
    const ids = [];
    for (let i = 0; i < currentDetail.files.length; i += 1) {
      const f = currentDetail.files[i];
      const name = String(f.relative_path || f.name || "").toLowerCase();
      if (!q || name.includes(q)) {
        ids.push(f.index);
      }
    }
    if (ids.length > 0) {
      sendIpc("set_file_priorities", { hash: selectedHash, ids, priority: included ? 2 : 0 });
    }
  }

  document.getElementById("btnDetailSelectFiltered").addEventListener("click", () => setDetailFilteredSelection(true));
  document.getElementById("btnDetailDeselectFiltered").addEventListener("click", () => setDetailFilteredSelection(false));

  document.getElementById("detailFilesList").addEventListener("change", (e) => {
    if (!selectedHash) return;
    const fchk = e.target.closest("[data-folder-check]");
    if (fchk && detailTreeCache.folderByPath) {
      const fpath = fchk.getAttribute("data-folder-check");
      const node = detailTreeCache.folderByPath.get(fpath);
      if (node && node.allIndices.length > 0) {
        sendIpc("set_file_priorities", { hash: selectedHash, ids: node.allIndices, priority: fchk.checked ? 2 : 0 });
      }
      return;
    }
    const fprio = e.target.closest("[data-folder-prio]");
    if (fprio && detailTreeCache.folderByPath) {
      const prio = parseInt(fprio.value, 10);
      if (prio < 0) return;
      const fpath = fprio.getAttribute("data-folder-prio");
      const node = detailTreeCache.folderByPath.get(fpath);
      if (node && node.allIndices.length > 0) {
        sendIpc("set_file_priorities", { hash: selectedHash, ids: node.allIndices, priority: prio });
      }
      return;
    }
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
    if (!selectedHash) return;
    const moreFlat = e.target.closest("[data-show-more-flat]");
    if (moreFlat) {
      detailFlatListLimit += 300;
      lastDetailFilesStructureKey = "";
      renderDetailsDrawer();
      return;
    }
    const moreFolder = e.target.closest("[data-show-more-folder]");
    if (moreFolder) {
      const fpath = moreFolder.getAttribute("data-show-more-folder") || "";
      const key = `${selectedHash}:${fpath}`;
      detailFolderLimits.set(key, (detailFolderLimits.get(key) || 300) + 300);
      lastDetailFilesStructureKey = "";
      renderDetailsDrawer();
      return;
    }
    const renFolder = e.target.closest("[data-rename-folder]");
    if (renFolder) {
      e.stopPropagation();
      const oldPath = renFolder.getAttribute("data-rename-folder") || "";
      if (oldPath) openActionModal("rename_folder", selectedHash, { oldPath });
      return;
    }
    const renFile = e.target.closest("[data-rename-file]");
    if (renFile) {
      e.stopPropagation();
      const fileIdx = parseInt(renFile.getAttribute("data-rename-file"), 10);
      const oldPath = renFile.getAttribute("data-old-path") || "";
      openActionModal("rename_file", selectedHash, { fileIdx, oldPath });
      return;
    }
    const toggleBtn = e.target.closest("[data-folder-toggle]");
    if (toggleBtn || (e.target.closest(".tree-folder-row") && !e.target.closest("input, select, button, .storm-dd"))) {
      const row = e.target.closest(".tree-folder-row");
      const fpath = toggleBtn ? toggleBtn.getAttribute("data-folder-toggle") : (row && row.getAttribute("data-folder-path"));
      if (fpath) {
        const set = detailExpandedFolders.get(selectedHash) || new Set();
        if (set.has(fpath)) set.delete(fpath);
        else set.add(fpath);
        detailExpandedFolders.set(selectedHash, set);
        detailFolderInitDone.add(selectedHash);
        lastDetailFilesStructureKey = "";
        renderDetailsDrawer();
      }
      return;
    }
    const btn = e.target.closest("[data-file-stream]");
    if (!btn) return;
    const idx = parseInt(btn.getAttribute("data-file-stream"), 10);
    const webPort = (appState && appState.settings && appState.settings.web_port) || 18090;
    const url = `http://127.0.0.1:${webPort}/api/stream/${encodeURIComponent(selectedHash)}/${idx}`;
    sendIpc("open_file_stream", { hash: selectedHash, file_index: idx, url });
  });

  // Detail Trackers, Web Seeds & Logs
  document.getElementById("btnAddTracker").addEventListener("click", () => {
    if (!selectedHash) return;
    const raw = document.getElementById("inpAddTracker").value.trim();
    if (!raw) return;
    const urls = raw.split(/\s+/).filter(Boolean);
    sendIpc("add_trackers", { hash: selectedHash, urls });
    document.getElementById("inpAddTracker").value = "";
  });
  const btnAddTrackersDlg = document.getElementById("btnAddTrackersDialog");
  if (btnAddTrackersDlg) {
    btnAddTrackersDlg.addEventListener("click", () => {
      if (selectedHash) openActionModal("add_trackers", selectedHash);
    });
  }
  document.getElementById("btnBoostTrackers").addEventListener("click", () => {
    if (selectedHash) sendIpc("boost_trackers", { hashes: [selectedHash] });
  });
  document.getElementById("btnReannounce").addEventListener("click", () => {
    if (selectedHash) sendIpc("reannounce", { hashes: [selectedHash] });
  });
  const btnReseedSignalEl = document.getElementById("btnReseedSignal");
  if (btnReseedSignalEl) {
    btnReseedSignalEl.addEventListener("click", () => {
      if (selectedHash) openReseedModal(selectedHash);
    });
  }
  document.getElementById("btnRefreshTrackerList").addEventListener("click", () => {
    sendIpc("refresh_tracker_list", {});
  });
  document.getElementById("detailTrackersBody").addEventListener("click", (e) => {
    if (!selectedHash) return;
    const editBtn = e.target.closest("[data-edit-tracker]");
    if (editBtn) {
      const oldUrl = editBtn.getAttribute("data-edit-tracker") || "";
      if (oldUrl) openActionModal("edit_tracker", selectedHash, { oldUrl });
      return;
    }
    const remBtn = e.target.closest("[data-remove-tracker]");
    if (remBtn) {
      const url = remBtn.getAttribute("data-remove-tracker") || "";
      if (url) sendIpc("remove_tracker", { hash: selectedHash, url });
    }
  });
  document.getElementById("btnAddWebSeed").addEventListener("click", () => {
    if (!selectedHash) return;
    const inp = document.getElementById("inpAddWebSeed");
    const url = (inp && inp.value.trim()) || "";
    if (!url) return;
    sendIpc("add_web_seed", { hash: selectedHash, url });
    if (inp) inp.value = "";
  });
  document.getElementById("detailWebSeedsList").addEventListener("click", (e) => {
    if (!selectedHash) return;
    const testBtn = e.target.closest("[data-test-web-seed]");
    if (testBtn) {
      const url = testBtn.getAttribute("data-test-web-seed") || "";
      if (!url) return;
      webSeedTestResults.set(url, { testing: true });
      lastDetailWebSeedsKey = "";
      renderDetailsDrawer();
      sendIpc("test_web_seed", { url });
      return;
    }
    const remBtn = e.target.closest("[data-remove-web-seed]");
    if (remBtn) {
      const url = remBtn.getAttribute("data-remove-web-seed") || "";
      if (url) sendIpc("remove_web_seed", { hash: selectedHash, url });
    }
  });
  const logFilterPills = document.getElementById("logFilterPills");
  if (logFilterPills) {
    logFilterPills.addEventListener("click", (e) => {
      const btn = e.target.closest(".log-filter-btn[data-log-filter]");
      if (!btn) return;
      activeLogFilter = btn.getAttribute("data-log-filter") || "all";
      logFilterPills.querySelectorAll(".log-filter-btn").forEach((b) => {
        b.classList.toggle("active", b.getAttribute("data-log-filter") === activeLogFilter);
      });
      lastLogsKey = "";
      renderLogsTab();
    });
  }
  const btnCopyLogs = document.getElementById("btnCopyLogs");
  if (btnCopyLogs) {
    btnCopyLogs.addEventListener("click", () => {
      const entries = getFilteredLogs();
      const text = entries
        .map((entry) => `[${formatTime(entry.timestamp)}] [${String(entry.level || "info").toUpperCase()}] ${entry.message || ""}`)
        .join("\n");
      if (!text) return;
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).catch((err) => {
          console.debug("clipboard write fallback to native IPC:", err);
        });
      }
      sendIpc("copy_text", { text });
      window.__stormToast("success", tr("logCopied"));
    });
  }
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

  // Magnet auto-inspect (supports multiple magnets one per line)
  document.getElementById("addMagnetInput").addEventListener("input", (e) => {
    const raw = e.target.value || "";
    updateAddMagnetCountPill();
    updateAddInfoGrid(pendingInspectPreview);
    clearTimeout(magnetInspectTimer);
    const first = raw.split(/\r?\n/).map((s) => s.trim()).find((s) => /^magnet:\?xt=urn:btih:[a-zA-Z0-9]{16,}/i.test(s));
    if (first) {
      magnetInspectTimer = setTimeout(() => inspectMagnetUrl(first, false), 450);
    }
  });
  document.getElementById("addMagnetInput").addEventListener("paste", () => {
    setTimeout(() => {
      updateAddMagnetCountPill();
      const first = document.getElementById("addMagnetInput").value.split(/\r?\n/).map((s) => s.trim()).find((s) => /^magnet:\?/i.test(s));
      if (first) inspectMagnetUrl(first, true);
    }, 20);
  });
  document.getElementById("addMagnetInput").addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey && !e.ctrlKey) {
      const lines = document.getElementById("addMagnetInput").value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
      if (lines.length === 1 && /^magnet:\?/i.test(lines[0])) {
        e.preventDefault();
        inspectMagnetUrl(lines[0], true);
      }
    }
  });
  document.getElementById("btnInspectMagnet").addEventListener("click", () => {
    const first = document.getElementById("addMagnetInput").value.split(/\r?\n/).map((s) => s.trim()).find((s) => /^magnet:\?/i.test(s));
    if (first) inspectMagnetUrl(first, true);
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

  document.getElementById("btnAddNewFolder").addEventListener("click", () => {
    let parentDir = "";
    if (lastSelectedFileIdx !== null) {
      const f = addFilesByIndex.get(lastSelectedFileIdx);
      if (f) {
        parentDir = splitRelDirAndName(f.customName || f.origPath).dir;
      }
    }
    createNewVirtualFolder(parentDir);
  });

  document.getElementById("btnAddClearMultiSel").addEventListener("click", () => {
    addSelectedRowIndices.clear();
    lastSelectedFileIdx = null;
    updateAddMultiSelBar();
    updateRowSelectionClassesInPlace();
  });

  document.getElementById("vfileRootRenameBtn").addEventListener("click", (e) => {
    e.stopPropagation();
    openRootRename();
  });

  document.getElementById("vfileRootAddFolderBtn").addEventListener("click", (e) => {
    e.stopPropagation();
    createNewVirtualFolder("");
  });

  document.getElementById("vfileRootRow").addEventListener("dblclick", (e) => {
    if (e.target.closest("input, button, select")) return;
    openRootRename();
  });

  document.getElementById("vfileRootRenameInput").addEventListener("input", (e) => {
    const customEl = document.getElementById("addCustomName");
    if (customEl) customEl.value = e.target.value;
    updateAddModalTitle();
    updateAddFinalPathPreview();
  });

  document.getElementById("vfileRootRenameInput").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      e.stopPropagation();
      closeRootRename(true);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      closeRootRename(false);
    }
  });

  document.getElementById("vfileRootRenameInput").addEventListener("blur", () => {
    if (editingFolderPath === "__ROOT__") {
      closeRootRename(true);
    }
  });

  // Virtualized File Tree events (60fps rAF scroll + folders + multi-select + inline rename + drag-and-drop)
  const vfileViewportEl = document.getElementById("vfileViewport");
  const vfileCanvasEl = document.getElementById("vfileCanvas");
  const vfileRootRowEl = document.getElementById("vfileRootRow");

  vfileViewportEl.addEventListener("scroll", () => {
    if (vfileScrollRaf !== null) return;
    vfileScrollRaf = requestAnimationFrame(() => {
      vfileScrollRaf = null;
      renderVirtualFiles();
    });
  }, { passive: true });

  vfileCanvasEl.addEventListener("change", (e) => {
    const fChk = e.target.closest("[data-vfile-chk]");
    if (fChk) {
      const idx = parseInt(fChk.getAttribute("data-vfile-chk"), 10);
      const f = addFilesByIndex.get(idx);
      if (!f) return;
      f.checked = fChk.checked;
      f.priority = f.checked ? (f.priority > 0 ? f.priority : 1) : 0;
      refreshAddFilesUi();
      return;
    }
    const dirChk = e.target.closest("[data-vfolder-chk]");
    if (dirChk) {
      const folderPath = normalizeRelPath(dirChk.getAttribute("data-vfolder-chk"));
      const checked = dirChk.checked;
      for (let i = 0; i < addFilesState.length; i += 1) {
        const f = addFilesState[i];
        const dir = splitRelDirAndName(f.customName || f.origPath).dir;
        if (isFolderOrDescendant(dir, folderPath)) {
          f.checked = checked;
          f.priority = checked ? (f.priority > 0 ? f.priority : 1) : 0;
        }
      }
      refreshAddFilesUi();
    }
  });

  vfileCanvasEl.addEventListener("click", (e) => {
    const toggleBtn = e.target.closest("[data-vfolder-toggle]");
    if (toggleBtn) {
      const path = normalizeRelPath(toggleBtn.getAttribute("data-vfolder-toggle"));
      if (addCollapsedFolders.has(path)) addCollapsedFolders.delete(path);
      else addCollapsedFolders.add(path);
      applyAddFileFilter();
      return;
    }
    const dirRenBtn = e.target.closest("[data-vfolder-rename]");
    if (dirRenBtn) {
      const path = normalizeRelPath(dirRenBtn.getAttribute("data-vfolder-rename"));
      if (editingFolderPath === path) {
        editingFolderPath = null;
        renderVirtualFiles();
      } else {
        openInlineFolderRename(path);
      }
      return;
    }
    const dirAddBtn = e.target.closest("[data-vfolder-add]");
    if (dirAddBtn) {
      const path = normalizeRelPath(dirAddBtn.getAttribute("data-vfolder-add"));
      createNewVirtualFolder(path);
      return;
    }
    const dirDelBtn = e.target.closest("[data-vfolder-del]");
    if (dirDelBtn) {
      const path = normalizeRelPath(dirDelBtn.getAttribute("data-vfolder-del"));
      Array.from(addVirtualFolders).forEach((vp) => {
        if (isFolderOrDescendant(vp, path)) addVirtualFolders.delete(vp);
      });
      Array.from(addCollapsedFolders).forEach((cp) => {
        if (isFolderOrDescendant(cp, path)) addCollapsedFolders.delete(cp);
      });
      refreshAddFilesUi();
      return;
    }
    const dirPrioBtn = e.target.closest("[data-vfolder-prio]");
    if (dirPrioBtn) {
      const path = normalizeRelPath(dirPrioBtn.getAttribute("data-vfolder-prio"));
      const row = addVisibleTreeRows.find((r) => r.kind === "folder" && r.path === path);
      const cycle = [0, 1, 2, 3];
      const nextPrio = (row && !row.hasPrioConflict && row.uniformPrio !== null)
        ? cycle[(cycle.indexOf(row.uniformPrio) + 1) % cycle.length]
        : 1;
      for (let i = 0; i < addFilesState.length; i += 1) {
        const f = addFilesState[i];
        const dir = splitRelDirAndName(f.customName || f.origPath).dir;
        if (isFolderOrDescendant(dir, path)) {
          f.priority = nextPrio;
          f.checked = nextPrio > 0;
        }
      }
      refreshAddFilesUi();
      return;
    }
    const renBtn = e.target.closest("[data-vfile-rename]");
    if (renBtn) {
      const idx = parseInt(renBtn.getAttribute("data-vfile-rename"), 10);
      if (editingFileIndex === idx) {
        editingFileIndex = null;
        renderVirtualFiles();
      } else {
        openInlineFileRename(idx);
      }
      return;
    }
    const prioBtn = e.target.closest("[data-vfile-prio]");
    if (prioBtn) {
      const idx = parseInt(prioBtn.getAttribute("data-vfile-prio"), 10);
      const f = addFilesByIndex.get(idx);
      if (!f) return;
      const cycle = [0, 1, 2, 3];
      const nextPrio = cycle[(cycle.indexOf(f.priority) + 1) % cycle.length];
      f.priority = nextPrio;
      f.checked = nextPrio > 0;
      refreshAddFilesUi();
      return;
    }

    // Row selection (in-place class update so dblclick always fires cleanly!)
    if (e.target.closest("input, button, select, .vfile-rename-input")) return;
    const fileRow = e.target.closest(".vfile-row");
    if (fileRow) {
      const idx = parseInt(fileRow.getAttribute("data-vfile-idx"), 10);
      if (e.shiftKey && lastSelectedFileIdx !== null) {
        const a = addVisibleFileRowPosByIdx.get(lastSelectedFileIdx);
        const b = addVisibleFileRowPosByIdx.get(idx);
        if (a !== undefined && b !== undefined) {
          if (!e.ctrlKey && !e.metaKey) addSelectedRowIndices.clear();
          const lo = Math.min(a, b);
          const hi = Math.max(a, b);
          for (let i = lo; i <= hi; i += 1) {
            const r = addVisibleTreeRows[i];
            if (r && r.kind === "file") addSelectedRowIndices.add(r.index);
          }
        } else {
          addSelectedRowIndices.add(idx);
        }
      } else if (e.ctrlKey || e.metaKey) {
        if (addSelectedRowIndices.has(idx)) addSelectedRowIndices.delete(idx);
        else addSelectedRowIndices.add(idx);
        lastSelectedFileIdx = idx;
      } else {
        addSelectedRowIndices.clear();
        addSelectedRowIndices.add(idx);
        lastSelectedFileIdx = idx;
      }
      updateAddMultiSelBar();
      updateRowSelectionClassesInPlace();
    }
  });

  vfileCanvasEl.addEventListener("dblclick", (e) => {
    if (e.target.closest("input, button, select")) return;
    const fileRow = e.target.closest(".vfile-row");
    if (fileRow) {
      const idx = parseInt(fileRow.getAttribute("data-vfile-idx"), 10);
      openInlineFileRename(idx);
      return;
    }
    const folderRow = e.target.closest(".vfile-folder-row");
    if (folderRow) {
      const path = normalizeRelPath(folderRow.getAttribute("data-vfolder-path"));
      openInlineFolderRename(path);
    }
  });

  vfileCanvasEl.addEventListener("keydown", (e) => {
    const fileInp = e.target.closest("[data-vfile-rename-input]");
    if (fileInp) {
      const idx = parseInt(fileInp.getAttribute("data-vfile-rename-input"), 10);
      if (e.key === "Enter") {
        e.preventDefault();
        e.stopPropagation();
        commitInlineFileRename(idx, fileInp.value);
      } else if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        editingFileIndex = null;
        inlineRenameNeedsFocus = false;
        renderVirtualFiles();
      }
      return;
    }
    const dirInp = e.target.closest("[data-vfolder-rename-input]");
    if (dirInp) {
      const path = dirInp.getAttribute("data-vfolder-rename-input");
      if (e.key === "Enter") {
        e.preventDefault();
        e.stopPropagation();
        commitInlineFolderRename(path, dirInp.value);
      } else if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        editingFolderPath = null;
        inlineRenameNeedsFocus = false;
        renderVirtualFiles();
      }
    }
  });

  vfileCanvasEl.addEventListener("focusout", (e) => {
    const fileInp = e.target.closest("[data-vfile-rename-input]");
    if (fileInp) {
      const idx = parseInt(fileInp.getAttribute("data-vfile-rename-input"), 10);
      if (editingFileIndex === idx) {
        commitInlineFileRename(idx, fileInp.value);
      }
      return;
    }
    const dirInp = e.target.closest("[data-vfolder-rename-input]");
    if (dirInp) {
      const path = normalizeRelPath(dirInp.getAttribute("data-vfolder-rename-input"));
      if (editingFolderPath === path) {
        commitInlineFolderRename(path, dirInp.value);
      }
    }
  });

  // HTML5 Drag-and-Drop for files and folders
  vfileCanvasEl.addEventListener("dragstart", (e) => {
    if (editingFileIndex !== null || editingFolderPath !== null || e.target.closest("input, button, select")) {
      e.preventDefault();
      return;
    }
    const fileRow = e.target.closest(".vfile-row");
    const folderRow = e.target.closest(".vfile-folder-row");
    const ghost = document.getElementById("addDragGhost");

    if (fileRow) {
      const idx = parseInt(fileRow.getAttribute("data-vfile-idx"), 10);
      let indices;
      if (addSelectedRowIndices.has(idx) && addSelectedRowIndices.size >= 2) {
        indices = Array.from(addSelectedRowIndices);
      } else {
        addSelectedRowIndices.clear();
        addSelectedRowIndices.add(idx);
        lastSelectedFileIdx = idx;
        updateAddMultiSelBar();
        updateRowSelectionClassesInPlace();
        indices = [idx];
      }
      addDragPayload = { kind: "files", indices };
      if (ghost) {
        if (indices.length === 1) {
          const f = addFilesByIndex.get(indices[0]);
          const base = f ? splitRelDirAndName(f.customName || f.origPath).base : "";
          ghost.textContent = tr("addDragMovingOne", "Перемещение: {name}").replace("{name}", base);
        } else {
          ghost.textContent = tr("addDragMovingMany", "Перемещение файлов: {count}").replace("{count}", formatNumber(indices.length));
        }
      }
    } else if (folderRow) {
      const path = normalizeRelPath(folderRow.getAttribute("data-vfolder-path"));
      addDragPayload = { kind: "folder", path };
      if (ghost) {
        const name = splitRelDirAndName(path).base;
        ghost.textContent = tr("addDragMovingOne", "Перемещение: {name}").replace("{name}", name);
      }
    } else {
      e.preventDefault();
      return;
    }

    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", addDragPayload.kind === "folder" ? addDragPayload.path : String(addDragPayload.indices.length));
      if (ghost) {
        ghost.classList.remove("hidden");
        void ghost.offsetWidth;
        try {
          e.dataTransfer.setDragImage(ghost, 14, 16);
        } catch (err) { console.debug("[STORM]", err); }
        setTimeout(() => ghost.classList.add("hidden"), 0);
      }
    }
    requestAnimationFrame(() => {
      if (!addDragPayload) return;
      if (addDragPayload.kind === "files") {
        const dragSet = new Set(addDragPayload.indices);
        vfileCanvasEl.querySelectorAll(".vfile-row").forEach((el) => {
          el.classList.toggle("is-dragging", dragSet.has(parseInt(el.getAttribute("data-vfile-idx"), 10)));
        });
      } else {
        vfileCanvasEl.querySelectorAll(".vfile-folder-row").forEach((el) => {
          el.classList.toggle("is-dragging", normalizeRelPath(el.getAttribute("data-vfolder-path")) === addDragPayload.path);
        });
      }
    });
  });

  const canDropToDir = (targetDir) => {
    if (!addDragPayload) return false;
    if (addDragPayload.kind === "folder") {
      return !isFolderOrDescendant(targetDir, addDragPayload.path);
    }
    return true;
  };

  vfileRootRowEl.addEventListener("dragover", (e) => {
    if (!canDropToDir("")) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    clearAllDropHighlights();
    vfileRootRowEl.classList.add("is-drop-target");
  });

  vfileRootRowEl.addEventListener("dragleave", (e) => {
    if (!vfileRootRowEl.contains(e.relatedTarget)) {
      vfileRootRowEl.classList.remove("is-drop-target");
    }
  });

  vfileRootRowEl.addEventListener("drop", (e) => {
    if (!addDragPayload) return;
    e.preventDefault();
    e.stopPropagation();
    const payload = addDragPayload;
    addDragPayload = null;
    clearAllDropHighlights();
    if (payload.kind === "folder" && isFolderOrDescendant("", payload.path)) return;
    performAddTreeMove(payload, "");
  });

  vfileViewportEl.addEventListener("dragover", (e) => {
    if (!addDragPayload) return;
    const folderRow = e.target.closest(".vfile-folder-row");
    const fileRow = e.target.closest(".vfile-row");
    let targetDir = "";
    let highlightEl = null;

    if (folderRow) {
      targetDir = normalizeRelPath(folderRow.getAttribute("data-vfolder-path"));
      highlightEl = folderRow;
    } else if (fileRow) {
      const idx = parseInt(fileRow.getAttribute("data-vfile-idx"), 10);
      const f = addFilesByIndex.get(idx);
      targetDir = f ? splitRelDirAndName(f.customName || f.origPath).dir : "";
      highlightEl = fileRow;
    } else {
      targetDir = "";
    }

    if (!canDropToDir(targetDir)) {
      if (e.dataTransfer) e.dataTransfer.dropEffect = "none";
      clearAllDropHighlights();
      return;
    }

    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    clearAllDropHighlights();
    if (highlightEl) highlightEl.classList.add("is-drop-target");
    else vfileViewportEl.classList.add("is-drop-root");
  });

  vfileViewportEl.addEventListener("dragleave", (e) => {
    if (!vfileViewportEl.contains(e.relatedTarget)) {
      clearAllDropHighlights();
    }
  });

  vfileViewportEl.addEventListener("drop", (e) => {
    if (!addDragPayload) return;
    e.preventDefault();
    e.stopPropagation();
    const folderRow = e.target.closest(".vfile-folder-row");
    const fileRow = e.target.closest(".vfile-row");
    let targetDir = "";
    if (folderRow) {
      targetDir = normalizeRelPath(folderRow.getAttribute("data-vfolder-path"));
    } else if (fileRow) {
      const idx = parseInt(fileRow.getAttribute("data-vfile-idx"), 10);
      const f = addFilesByIndex.get(idx);
      targetDir = f ? splitRelDirAndName(f.customName || f.origPath).dir : "";
    }
    const payload = addDragPayload;
    addDragPayload = null;
    clearAllDropHighlights();
    if (payload.kind === "folder" && isFolderOrDescendant(targetDir, payload.path)) return;
    performAddTreeMove(payload, targetDir);
  });

  document.addEventListener("dragend", () => {
    if (!addDragPayload) return;
    addDragPayload = null;
    clearAllDropHighlights();
    const ghost = document.getElementById("addDragGhost");
    if (ghost) ghost.classList.add("hidden");
    vfileCanvasEl.querySelectorAll(".is-dragging").forEach((el) => el.classList.remove("is-dragging"));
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
  [
    "chkRomHideBeta",
    "chkRomHideProto",
    "chkRomHideDemo",
    "chkRomHideSample",
    "chkRomHideUnl",
    "chkRomHidePirate",
    "chkRomHideBios"
  ].forEach((id) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("change", applyRomFilterMode);
  });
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
    if (isHidden) {
      openCenteredPopupElement(menu, tr("rom_dat_btn", "DAT"), () => {
        menu.classList.add("hidden");
      });
    }
  });

  document.getElementById("btnRomDatImport").addEventListener("click", () => {
    closeCenteredPopupElement(document.getElementById("addDatMenu"));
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
    closeCenteredPopupElement(document.getElementById("addDatMenu"));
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
      const f = addFilesByIndex.get(r.id);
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
        if (f.customName && normalizeRelPath(f.customName) !== normalizeRelPath(f.origPath)) {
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

    let effectiveRename = customName;
    if (!effectiveRename && contentLayout === "subfolder" && pendingInspectPreview && Array.isArray(pendingInspectPreview.files) && pendingInspectPreview.files.length === 1) {
      effectiveRename = getDefaultAddFolderName(pendingInspectPreview) || null;
    }

    if (document.getElementById("chkRememberLastPath").checked && savePath) {
      updateSettingsPatch({ last_save_path: savePath });
    }

    if (activeAddTab === "file" && pendingTorrentBase64) {
      sendIpc("add_torrent_bytes", {
        base64: pendingTorrentBase64,
        save_path: savePath,
        rename: effectiveRename,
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
      const isBatch = urls.length > 1;
      sendIpc("add_torrent_url", {
        urls,
        save_path: savePath,
        rename: isBatch ? null : effectiveRename,
        paused,
        category,
        tags,
        only_files: isBatch ? null : onlyFiles,
        file_priorities: isBatch ? {} : filePriorities,
        renamed_files: isBatch ? {} : renamedFiles,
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
    addFilesByIndex.clear();
    addFilteredFiles = [];
    renamedFilesMap.clear();
    resetAddTreeState();
    closeModalAnimated("addModal");
  });

  // Settings Modal wiring
  document.getElementById("settingsTabs").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-settings-tab], [data-stab]");
    if (btn) openSettingsModal(btn.getAttribute("data-settings-tab") || btn.getAttribute("data-stab"));
  });

  (() => {
    const tc = document.getElementById("themeChips");
    tc.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-theme]");
      if (btn) {
        previewHover.theme = null;
        updateSettingsPatch({ theme: btn.getAttribute("data-set-theme") });
      }
    });
    const setThemeHover = (e) => {
      const btn = e.target.closest("[data-set-theme]");
      previewHover.theme = btn ? btn.getAttribute("data-set-theme") : null;
      applyAppearancePreview();
    };
    tc.addEventListener("pointerover", setThemeHover);
    tc.addEventListener("focusin", setThemeHover);
    tc.addEventListener("pointerleave", () => { previewHover.theme = null; applyAppearancePreview(); });
    tc.addEventListener("focusout", () => { previewHover.theme = null; applyAppearancePreview(); });

    const ad = document.getElementById("accentDots");
    ad.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-accent]");
      if (btn) {
        previewHover.accent = null;
        updateSettingsPatch({ accent: btn.getAttribute("data-set-accent") });
      }
    });
    const setAccHover = (e) => {
      const btn = e.target.closest("[data-set-accent]");
      previewHover.accent = btn ? btn.getAttribute("data-set-accent") : null;
      applyAppearancePreview();
    };
    ad.addEventListener("pointerover", setAccHover);
    ad.addEventListener("focusin", setAccHover);
    ad.addEventListener("pointerleave", () => { previewHover.accent = null; applyAppearancePreview(); });
    ad.addEventListener("focusout", () => { previewHover.accent = null; applyAppearancePreview(); });

    const fp = document.getElementById("fontPills");
    fp.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-font]");
      if (btn) {
        previewHover.font = null;
        updateSettingsPatch({ font: btn.getAttribute("data-set-font") });
      }
    });
    const setFontHover = (e) => {
      const btn = e.target.closest("[data-set-font]");
      previewHover.font = btn ? btn.getAttribute("data-set-font") : null;
      applyAppearancePreview();
    };
    fp.addEventListener("pointerover", setFontHover);
    fp.addEventListener("focusin", setFontHover);
    fp.addEventListener("pointerleave", () => { previewHover.font = null; applyAppearancePreview(); });
    fp.addEventListener("focusout", () => { previewHover.font = null; applyAppearancePreview(); });
  })();

  document.getElementById("setLang").addEventListener("change", (e) => updateSettingsPatch({ language: e.target.value }));
  document.getElementById("setScale").addEventListener("change", (e) => updateSettingsPatch({ ui_scale: e.target.value }));
  document.getElementById("setViewMode").addEventListener("change", (e) => updateSettingsPatch({ view_mode: e.target.value }));
  document.getElementById("setUiDensity").addEventListener("change", (e) => updateSettingsPatch({ ui_density: e.target.value }));
  document.getElementById("setAlwaysOnTop").addEventListener("change", (e) => updateSettingsPatch({ always_on_top: e.target.checked }));
  const setEcoSyncBtn = document.getElementById("setEcosystemSync");
  if (setEcoSyncBtn) setEcoSyncBtn.addEventListener("change", (e) => updateSettingsPatch({ ecosystem_profile_sync: e.target.checked }));
  const nsGrid = document.getElementById("navStructureGrid");
  if (nsGrid) {
    nsGrid.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-nav-struct]");
      if (btn) updateSettingsPatch({ nav_structure: btn.getAttribute("data-set-nav-struct") });
    });
  }
  const ipGrid = document.getElementById("iconPackGrid");
  if (ipGrid) {
    ipGrid.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-icon-pack]");
      if (btn) updateSettingsPatch({ icon_pack: btn.getAttribute("data-set-icon-pack") });
    });
    ipGrid.addEventListener("mouseover", (e) => {
      const btn = e.target.closest("[data-set-icon-pack]");
      if (btn && window.STORM_PRISM && window.STORM_PRISM.LivePreview && typeof window.STORM_PRISM.LivePreview.preview === "function") {
        window.STORM_PRISM.LivePreview.preview("icon-pack", btn.getAttribute("data-set-icon-pack"));
      }
    });
    ipGrid.addEventListener("mouseleave", () => {
      if (window.STORM_PRISM && window.STORM_PRISM.LivePreview && typeof window.STORM_PRISM.LivePreview.clearPreview === "function") {
        window.STORM_PRISM.LivePreview.clearPreview();
      }
    });
  }
  const lvGrid = document.getElementById("layoutViewGrid");
  if (lvGrid) {
    lvGrid.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-set-layout-view]");
      if (btn) updateSettingsPatch({ layout_view: btn.getAttribute("data-set-layout-view") });
    });
  }
  const iconOnlySw = document.getElementById("setIconOnlyNav");
  if (iconOnlySw) iconOnlySw.addEventListener("change", (e) => updateSettingsPatch({ icon_only_nav: e.target.checked }));
  const redMotSw = document.getElementById("setReducedMotion");
  if (redMotSw) redMotSw.addEventListener("change", (e) => updateSettingsPatch({ reduced_motion: e.target.checked }));
  const glassBlurEl = document.getElementById("setGlassBlur");
  if (glassBlurEl) {
    glassBlurEl.addEventListener("input", (e) => {
      syncRangeFill(e.target);
      const val = Math.max(0, Math.min(28, Number.isFinite(Number(e.target.value)) ? Math.round(Number(e.target.value)) : 18));
      document.documentElement.style.setProperty("--st-glass-blur", `${val}px`);
      const lbl = document.getElementById("lblGlassBlurVal");
      if (lbl) lbl.textContent = `${val} px`;
    });
    glassBlurEl.addEventListener("change", (e) => {
      const val = Math.max(0, Math.min(28, Number.isFinite(Number(e.target.value)) ? Math.round(Number(e.target.value)) : 18));
      document.documentElement.style.setProperty("--st-glass-blur", `${val}px`);
      const lbl = document.getElementById("lblGlassBlurVal");
      if (lbl) lbl.textContent = `${val} px`;
      updateSettingsPatch({ glass_blur: val });
    });
  }
  const glassEnSw = document.getElementById("setGlassEnabled");
  if (glassEnSw) glassEnSw.addEventListener("change", (e) => updateSettingsPatch({ glass_enabled: e.target.checked }));
  const dotGridSw = document.getElementById("setDotGridEnabled");
  if (dotGridSw) dotGridSw.addEventListener("change", (e) => updateSettingsPatch({ dot_grid_enabled: e.target.checked }));

  document.getElementById("btnBrowseDownloadDir").addEventListener("click", () => sendIpc("browse_folder", { target: "set_download_dir" }));
  document.getElementById("btnBrowseWatchDir").addEventListener("click", () => sendIpc("browse_folder", { target: "set_watch_dir" }));
  const btnBrowseTemp = document.getElementById("btnBrowseTempDir");
  if (btnBrowseTemp) btnBrowseTemp.addEventListener("click", () => sendIpc("browse_folder", { target: "set_temp_dir" }));
  const setTempDirEl = document.getElementById("setTempDir");
  if (setTempDirEl) setTempDirEl.addEventListener("change", (e) => updateSettingsPatch({ temp_dir: e.target.value.trim() }));
  const setUseTempEl = document.getElementById("setUseTempDir");
  if (setUseTempEl) setUseTempEl.addEventListener("change", (e) => updateSettingsPatch({ use_temp_dir: e.target.checked }));
  const setPreallocEl = document.getElementById("setPreallocate");
  if (setPreallocEl) setPreallocEl.addEventListener("change", (e) => updateSettingsPatch({ preallocate: e.target.checked }));
  document.getElementById("setDownloadDir").addEventListener("change", (e) => updateSettingsPatch({ download_dir: e.target.value.trim() }));
  document.getElementById("setWatchDir").addEventListener("change", (e) => updateSettingsPatch({ watch_dir: e.target.value.trim() }));
  document.getElementById("setWatchEnabled").addEventListener("change", (e) => updateSettingsPatch({ watch_enabled: e.target.checked }));
  document.getElementById("setWatchDelete").addEventListener("change", (e) => updateSettingsPatch({ watch_delete_torrent: e.target.checked }));
  document.getElementById("setMgmtMode").addEventListener("change", (e) => updateSettingsPatch({ torrent_management_mode: e.target.value || "manual" }));
  document.getElementById("setDefaultStopCondition").addEventListener("change", (e) => updateSettingsPatch({ default_stop_condition: e.target.value || "none" }));
  document.getElementById("setDefaultContentLayout").addEventListener("change", (e) => updateSettingsPatch({ default_content_layout: e.target.value || "subfolder" }));
  document.getElementById("setDefaultCategory").addEventListener("change", (e) => updateSettingsPatch({ default_category: e.target.value || "" }));
  document.getElementById("setAutoStart").addEventListener("change", (e) => updateSettingsPatch({ auto_start_torrents: e.target.checked }));
  document.getElementById("setDefaultAddTopQueue").addEventListener("change", (e) => updateSettingsPatch({ default_add_to_top_of_queue: e.target.checked }));
  document.getElementById("setFastresume").addEventListener("change", (e) => updateSettingsPatch({ fastresume: e.target.checked }));
  document.getElementById("setSeqDefault").addEventListener("change", (e) => updateSettingsPatch({ sequential_default: e.target.checked }));
  document.getElementById("setFirstLastDefault").addEventListener("change", (e) => updateSettingsPatch({ first_last_piece_default: e.target.checked }));
  document.getElementById("setDefaultSkipChecking").addEventListener("change", (e) => updateSettingsPatch({ default_skip_checking: e.target.checked }));
  document.getElementById("setRememberLastPath").addEventListener("change", (e) => updateSettingsPatch({ remember_last_save_path: e.target.checked }));
  document.getElementById("setRomDefaultMode").addEventListener("change", (e) => updateSettingsPatch({ default_rom_filter_mode: e.target.value || "off" }));
  document.getElementById("setRomDefaultPreset").addEventListener("change", (e) => updateSettingsPatch({ default_rom_region_preset: e.target.value || "ru-eu-us-w-jp" }));
  [
    ["setRomExclBeta", "default_rom_exclude_beta"],
    ["setRomExclProto", "default_rom_exclude_proto"],
    ["setRomExclDemo", "default_rom_exclude_demo"],
    ["setRomExclSample", "default_rom_exclude_sample"],
    ["setRomExclUnl", "default_rom_exclude_unl"],
    ["setRomExclPirate", "default_rom_exclude_pirate"],
    ["setRomExclBios", "default_rom_exclude_bios"]
  ].forEach(([elId, key]) => {
    const el = document.getElementById(elId);
    if (el) el.addEventListener("change", (e) => updateSettingsPatch({ [key]: e.target.checked }));
  });
  document.getElementById("setRom1garRegionChips").addEventListener("click", (e) => {
    const chip = e.target.closest("[data-set-rom-region]");
    if (!chip || !appState || !appState.settings) return;
    const key = chip.getAttribute("data-set-rom-region");
    if (!key) return;
    const set = new Set(normalizeRom1garRegions(appState.settings.default_rom_1gar_regions));
    if (set.has(key)) {
      if (set.size > 1) set.delete(key);
    } else {
      set.add(key);
    }
    chip.classList.toggle("active", set.has(key));
    updateSettingsPatch({ default_rom_1gar_regions: Array.from(set) });
  });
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
  const numChange = (id, key, isFloat, minVal = 0, maxVal = null, isPort = false) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.addEventListener("change", (e) => {
      const raw = isFloat ? parseFloat(e.target.value) : parseInt(e.target.value, 10);
      let val = Number.isFinite(raw) ? raw : minVal;
      let clamped = false;
      if (val < minVal) { val = minVal; clamped = true; }
      if (maxVal !== null && val > maxVal) { val = maxVal; clamped = true; }
      e.target.value = String(val);
      if (clamped && maxVal !== null) {
        const tmpl = tr(isPort ? "invalid_port_range" : "invalid_number_range");
        window.__stormToast("warn", tmpl.replace("{min}", String(minVal)).replace("{max}", String(maxVal)));
      }
      updateSettingsPatch({ [key]: val });
    });
  };
  numChange("setDlLimit", "dl_limit_kib");
  numChange("setUlLimit", "up_limit_kib");
  numChange("setAltDlLimit", "alt_dl_limit_kib");
  numChange("setAltUlLimit", "alt_up_limit_kib");
  numChange("setSchedFromHour", "schedule_from_hour", false, 0, 23);
  numChange("setSchedFromMin", "schedule_from_min", false, 0, 59);
  numChange("setSchedToHour", "schedule_to_hour", false, 0, 23);
  numChange("setSchedToMin", "schedule_to_min", false, 0, 59);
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

  // Automation
  document.getElementById("setGameModeEnabled").addEventListener("change", (e) => updateSettingsPatch({ game_mode_enabled: e.target.checked }));
  document.getElementById("setGameModeFullscreen").addEventListener("change", (e) => updateSettingsPatch({ game_mode_detect_fullscreen: e.target.checked }));
  document.getElementById("setGameModeAction").addEventListener("change", (e) => updateSettingsPatch({ game_mode_action: e.target.value }));
  numChange("setGameModeDlLimit", "game_mode_dl_limit_kbps");
  numChange("setGameModeUlLimit", "game_mode_ul_limit_kbps");
  document.getElementById("setGameModeProcesses").addEventListener("change", (e) => {
    const list = e.target.value.split(/[,\r\n]+/).map((x) => x.trim()).filter(Boolean);
    updateSettingsPatch({ game_mode_processes: list });
  });
  document.getElementById("setScheduleGridEnabled").addEventListener("change", (e) => updateSettingsPatch({ schedule_grid_enabled: e.target.checked }));
  document.getElementById("scheduleBrushBar").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-sched-brush]");
    if (!btn) return;
    scheduleActiveBrush = parseInt(btn.getAttribute("data-sched-brush"), 10) || 0;
    document.querySelectorAll("#scheduleBrushBar [data-sched-brush]").forEach((b) => {
      b.classList.toggle("active", parseInt(b.getAttribute("data-sched-brush"), 10) === scheduleActiveBrush);
    });
  });
  document.getElementById("btnClearScheduleGrid").addEventListener("click", () => {
    const emptyGrid = Array.from({ length: 7 }, () => new Array(24).fill(0));
    renderScheduleGrid(emptyGrid);
    updateSettingsPatch({ schedule_grid: emptyGrid });
  });
  (() => {
    const gridEl = document.getElementById("scheduleGridContainer");
    const cloneCurrentGrid = () => {
      const src = (appState && appState.settings && Array.isArray(appState.settings.schedule_grid) && appState.settings.schedule_grid.length === 7)
        ? appState.settings.schedule_grid
        : Array.from({ length: 7 }, () => new Array(24).fill(0));
      return src.map((row) => (Array.isArray(row) && row.length === 24 ? row.slice() : new Array(24).fill(0)));
    };
    const paintCell = (cell) => {
      if (!cell || !scheduleDraftGrid) return;
      const d = parseInt(cell.getAttribute("data-day"), 10);
      const h = parseInt(cell.getAttribute("data-hour"), 10);
      if (d < 0 || d > 6 || h < 0 || h > 23) return;
      scheduleDraftGrid[d][h] = scheduleActiveBrush;
      cell.setAttribute("data-mode", String(scheduleActiveBrush));
      cell.className = `sched-cell m-${scheduleActiveBrush}`;
    };
    gridEl.addEventListener("pointerdown", (e) => {
      const cell = e.target.closest(".sched-cell");
      if (!cell) return;
      e.preventDefault();
      schedulePainting = true;
      scheduleDraftGrid = cloneCurrentGrid();
      paintCell(cell);
    });
    gridEl.addEventListener("pointermove", (e) => {
      if (!schedulePainting) return;
      const el = document.elementFromPoint(e.clientX, e.clientY);
      const cell = el && el.closest ? el.closest(".sched-cell") : null;
      if (cell) paintCell(cell);
    });
    const finishPaint = () => {
      if (!schedulePainting) return;
      schedulePainting = false;
      const commit = scheduleDraftGrid;
      scheduleDraftGrid = null;
      if (commit) updateSettingsPatch({ schedule_grid: commit });
    };
    window.addEventListener("pointerup", finishPaint);
    window.addEventListener("pointercancel", finishPaint);
  })();
  document.getElementById("setAutoMoveCompleted").addEventListener("change", (e) => updateSettingsPatch({ auto_move_completed: e.target.checked }));
  document.getElementById("setAutoExtractArchives").addEventListener("change", (e) => updateSettingsPatch({ auto_extract_archives: e.target.checked }));
  document.getElementById("setPostCmdEnabled").addEventListener("change", (e) => updateSettingsPatch({ post_download_cmd_enabled: e.target.checked }));
  document.getElementById("setPostCmd").addEventListener("change", (e) => updateSettingsPatch({ post_download_cmd: e.target.value.trim() }));
  document.getElementById("setDiskGuardEnabled").addEventListener("change", (e) => updateSettingsPatch({ disk_guard_enabled: e.target.checked }));
  numChange("setDiskGuardMinGb", "disk_guard_min_gb", false, 1, 10000);
  // 3.2.8 Reseed & SMTP settings bindings
  const bindRsCheck = (id, key) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("change", (e) => updateSettingsPatch({ [key]: !!e.target.checked }));
  };
  const bindRsText = (id, key) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("change", (e) => updateSettingsPatch({ [key]: e.target.value.trim() }));
  };
  bindRsCheck("setReseedAutoSignal", "reseed_auto_signal");
  bindRsCheck("setReseedAutoEmail", "reseed_auto_email");
  numChange("setReseedStallMins", "reseed_stall_minutes", false, 5, 1440);
  numChange("setReseedCooldownHours", "reseed_cooldown_hours", false, 1, 168);
  bindRsText("setReseedDefaultEmail", "reseed_default_email");
  bindRsText("setSmtpHost", "smtp_host");
  numChange("setSmtpPort", "smtp_port", false, 1, 65535);
  bindRsText("setSmtpTlsMode", "smtp_tls_mode");
  bindRsText("setSmtpFrom", "smtp_from");
  bindRsText("setSmtpUser", "smtp_username");
  const elSmtpPassBind = document.getElementById("setSmtpPass");
  if (elSmtpPassBind) {
    elSmtpPassBind.addEventListener("change", (e) => {
      const val = e.target.value;
      if (val) updateSettingsPatch({ smtp_password_enc: val, smtp_password_set: true });
    });
  }
  const btnTestSmtpEl = document.getElementById("btnTestSmtp");
  if (btnTestSmtpEl) {
    btnTestSmtpEl.addEventListener("click", () => {
      const fb = document.getElementById("smtpTestFeedback");
      if (fb) {
        fb.textContent = "Отправка тестового письма...";
        fb.className = "reseed-smtp-feedback";
      }
      const payload = {
        smtp_host: (document.getElementById("setSmtpHost")?.value || "").trim(),
        smtp_port: parseInt(document.getElementById("setSmtpPort")?.value || "587", 10) || 587,
        smtp_tls_mode: (document.getElementById("setSmtpTlsMode")?.value || "starttls").trim(),
        smtp_from: (document.getElementById("setSmtpFrom")?.value || "").trim(),
        smtp_username: (document.getElementById("setSmtpUser")?.value || "").trim(),
        smtp_password: document.getElementById("setSmtpPass")?.value || "",
        to: (document.getElementById("setReseedDefaultEmail")?.value || document.getElementById("setSmtpFrom")?.value || "").trim(),
        use_saved_password: true
      };
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        sendIpc("test_smtp", payload);
      } else {
        fetch("/api/storm/reseed/test-smtp", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload)
        })
          .then((r) => r.json())
          .then((d) => window.__stormOnSmtpTestResult && window.__stormOnSmtpTestResult(d))
          .catch((err) => window.__stormOnSmtpTestResult && window.__stormOnSmtpTestResult({ ok: false, error: String(err) }));
      }
    });
  }

  // Network
  numChange("setListenPort", "listen_port", false, 1, 65535, true);
  numChange("setMaxPeers", "max_peers_per_torrent", false, 10, 2000);
  document.getElementById("setMaxRequestWindow").addEventListener("change", (e) => {
    const val = parseInt(e.target.value, 10) || 256;
    updateSettingsPatch({ max_request_window: val });
  });
  document.getElementById("setWriteCacheMib").addEventListener("change", (e) => {
    const val = parseInt(e.target.value, 10);
    updateSettingsPatch({ write_cache_mib: Number.isFinite(val) ? val : 64 });
  });
  const setEncModeEl = document.getElementById("setEncryptionMode");
  if (setEncModeEl) {
    setEncModeEl.addEventListener("change", (e) => {
      updateSettingsPatch({ encryption_mode: e.target.value || "prefer" });
    });
  }
  document.getElementById("btnApplyTurboProfile").addEventListener("click", () => {
    const reqSel = document.getElementById("setMaxRequestWindow");
    if (reqSel) reqSel.value = "1024";
    const cacheSel = document.getElementById("setWriteCacheMib");
    if (cacheSel) cacheSel.value = "64";
    const maxPeersInp = document.getElementById("setMaxPeers");
    if (maxPeersInp) maxPeersInp.value = "256";
    const encSel = document.getElementById("setEncryptionMode");
    if (encSel) encSel.value = "prefer";
    syncAllDropdowns();
    updateSettingsPatch({
      max_request_window: 1024,
      write_cache_mib: 64,
      max_peers_per_torrent: 256,
      encryption_mode: "prefer"
    });
    window.__stormToast("success", tr("perf_turbo_applied"));
  });
  document.getElementById("setDht").addEventListener("change", (e) => updateSettingsPatch({ enable_dht: e.target.checked }));
  document.getElementById("setPex").addEventListener("change", (e) => updateSettingsPatch({ enable_pex: e.target.checked }));
  document.getElementById("setLsd").addEventListener("change", (e) => updateSettingsPatch({ enable_lsd: e.target.checked }));
  document.getElementById("setUpnp").addEventListener("change", (e) => updateSettingsPatch({ enable_upnp: e.target.checked }));
  document.getElementById("setUtp").addEventListener("change", (e) => updateSettingsPatch({ enable_utp: e.target.checked }));
  document.getElementById("setIpv4Only").addEventListener("change", (e) => updateSettingsPatch({ ipv4_only: e.target.checked }));
  document.getElementById("setDisableUpload").addEventListener("change", (e) => updateSettingsPatch({ disable_upload: e.target.checked }));
  document.getElementById("setBindInterface").addEventListener("change", (e) => updateSettingsPatch({ bind_interface: e.target.value || "" }));
  document.getElementById("btnRefreshNetInterfaces").addEventListener("click", () => sendIpc("list_network_interfaces", {}));
  document.getElementById("setVpnKillSwitch").addEventListener("change", (e) => updateSettingsPatch({ vpn_kill_switch: e.target.checked }));
  document.getElementById("setVpnAutoResume").addEventListener("change", (e) => updateSettingsPatch({ vpn_auto_resume: e.target.checked }));
  document.getElementById("setProxyEnabled").addEventListener("change", (e) => updateSettingsPatch({ proxy_enabled: e.target.checked }));
  document.getElementById("setProxyType").addEventListener("change", (e) => updateSettingsPatch({ proxy_type: e.target.value || "socks5" }));
  document.getElementById("setProxyHost").addEventListener("change", (e) => updateSettingsPatch({ proxy_host: e.target.value.trim() }));
  numChange("setProxyPort", "proxy_port", false, 1, 65535, true);
  document.getElementById("setProxyUser").addEventListener("change", (e) => updateSettingsPatch({ proxy_username: e.target.value.trim() }));
  document.getElementById("setProxyPass").addEventListener("change", (e) => {
    const val = e.target.value;
    if (val) updateSettingsPatch({ proxy_password_enc: val, proxy_password_set: true });
  });
  const btnClrProxy = document.getElementById("btnClearProxyPass");
  if (btnClrProxy) {
    btnClrProxy.addEventListener("click", () => {
      const inp = document.getElementById("setProxyPass");
      if (inp) { inp.value = ""; inp.placeholder = ""; }
      updateSettingsPatch({ proxy_password_enc: "", proxy_password_set: false });
    });
  }
  document.getElementById("setIpBlocklistEnabled").addEventListener("change", (e) => updateSettingsPatch({ ip_blocklist_enabled: e.target.checked }));
  document.getElementById("setIpBlocklistUrl").addEventListener("change", (e) => updateSettingsPatch({ ip_blocklist_url: e.target.value.trim() }));
  document.getElementById("btnPickBlocklistFile").addEventListener("click", () => sendIpc("pick_blocklist_file", { target: "ip_blocklist_url" }));
  document.getElementById("btnDiagnosePort").addEventListener("click", () => {
    lastPortCheckResult = { testing: true, message: tr("portChecking", "Проверка порта...") };
    renderPortCheckResult();
    sendIpc("diagnose_port", {});
  });
  document.getElementById("setTrackerListUrl").addEventListener("change", (e) => updateSettingsPatch({ tracker_list_url: e.target.value.trim() }));
  document.getElementById("setTrackerListAutoUpdate").addEventListener("change", (e) => updateSettingsPatch({ tracker_list_auto_update: e.target.checked }));
  document.getElementById("btnSettingsRefreshTrackers").addEventListener("click", () => sendIpc("refresh_tracker_list", {}));

  // Mobile & Web
  document.getElementById("setWebEnabled").addEventListener("change", (e) => updateSettingsPatch({ web_enabled: e.target.checked }));
  document.getElementById("setWebAllowLan").addEventListener("change", (e) => {
    updateSettingsPatch({ web_allow_lan: e.target.checked });
    updateLanSecurityBadge();
  });
  document.getElementById("setWebBypassLocal").addEventListener("change", (e) => updateSettingsPatch({ web_bypass_localhost: e.target.checked }));
  numChange("setWebPort", "web_port", false, 1024, 65535, true);
  document.getElementById("setWebUser").addEventListener("change", (e) => updateSettingsPatch({ web_username: e.target.value.trim() }));
  document.getElementById("setWebPass").addEventListener("change", (e) => {
    const val = e.target.value;
    if (val) updateSettingsPatch({ web_password: val, web_password_set: true });
    updateLanSecurityBadge();
  });
  const btnClrWebPass = document.getElementById("btnClearWebPass");
  if (btnClrWebPass) {
    btnClrWebPass.addEventListener("click", () => {
      const inp = document.getElementById("setWebPass");
      if (inp) { inp.value = ""; inp.placeholder = ""; }
      updateSettingsPatch({ web_password: "", web_password_set: false });
      updateLanSecurityBadge();
    });
  }
  document.getElementById("setWebPin").addEventListener("change", (e) => {
    const val = e.target.value;
    if (val) updateSettingsPatch({ web_pin: val, web_pin_set: true });
    updateLanSecurityBadge();
  });
  const btnClrWebPin = document.getElementById("btnClearWebPin");
  if (btnClrWebPin) {
    btnClrWebPin.addEventListener("click", () => {
      const inp = document.getElementById("setWebPin");
      if (inp) { inp.value = ""; inp.placeholder = ""; }
      updateSettingsPatch({ web_pin: "", web_pin_set: false });
      updateLanSecurityBadge();
    });
  }
  document.getElementById("btnGenerateWebPin").addEventListener("click", () => {
    const buf = new Uint32Array(1);
    window.crypto.getRandomValues(buf);
    const pin = String(buf[0] % 1000000).padStart(6, "0");
    const pinInp = document.getElementById("setWebPin");
    if (pinInp) {
      pinInp.type = "text";
      pinInp.value = pin;
    }
    updateSettingsPatch({ web_pin: pin, web_pin_set: true });
    updateLanSecurityBadge();
    window.__stormToast("success", tr("sec_pin_generated"));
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
  document.getElementById("setWindowsToasts").addEventListener("change", (e) => updateSettingsPatch({ windows_toast_notifications: e.target.checked }));
  document.getElementById("setFloatingWidgetEnabled").addEventListener("change", (e) => {
    sendIpc("toggle_floating_widget", { enabled: e.target.checked });
  });
  document.getElementById("setFloatingWidgetOpacity").addEventListener("input", (e) => {
    syncRangeFill(e.target);
    const val = Math.max(45, Math.min(100, parseInt(e.target.value, 10) || 92));
    document.getElementById("lblFloatingWidgetOpacityVal").textContent = `${val}%`;
  });
  document.getElementById("setFloatingWidgetOpacity").addEventListener("change", (e) => {
    const val = Math.max(45, Math.min(100, parseInt(e.target.value, 10) || 92));
    document.getElementById("lblFloatingWidgetOpacityVal").textContent = `${val}%`;
    updateSettingsPatch({ floating_widget_opacity: val });
  });
  document.getElementById("setFloatingWidgetSize").addEventListener("change", (e) => {
    updateSettingsPatch({ floating_widget_size: e.target.value || "standard" });
  });
  document.getElementById("setFloatingWidgetAlwaysOnTop").addEventListener("change", (e) => {
    updateSettingsPatch({ floating_widget_always_on_top: e.target.checked });
  });
  document.getElementById("setFloatingWidgetShowGraph").addEventListener("change", (e) => {
    updateSettingsPatch({ floating_widget_show_graph: e.target.checked });
  });
  document.getElementById("setFloatingWidgetShowTopTorrent").addEventListener("change", (e) => {
    updateSettingsPatch({ floating_widget_show_top_torrent: e.target.checked });
  });
  document.getElementById("btnExportFullBackup").addEventListener("click", () => sendIpc("export_full_backup", {}));
  document.getElementById("btnImportFullBackup").addEventListener("click", () => sendIpc("import_full_backup", {}));
  document.getElementById("btnSettingsExportTasks").addEventListener("click", () => openTaskSnapshotModal("export"));
  document.getElementById("btnSettingsRestoreTasks").addEventListener("click", () => openTaskSnapshotModal("restore"));
  document.getElementById("setAutoSnapEnabled").addEventListener("change", (e) => updateSettingsPatch({ auto_task_snapshot_enabled: e.target.checked }));
  document.getElementById("setAutoSnapOnExit").addEventListener("change", (e) => updateSettingsPatch({ auto_task_snapshot_on_exit: e.target.checked }));
  document.getElementById("setAutoSnapDir").addEventListener("change", (e) => updateSettingsPatch({ auto_task_snapshot_dir: e.target.value.trim() }));
  document.getElementById("btnPickAutoSnapDir").addEventListener("click", () => sendIpc("pick_snapshot_dir", {}));
  document.getElementById("setAutoSnapIntervalHours").addEventListener("change", (e) => {
    const v = Math.max(1, Math.min(720, parseInt(e.target.value, 10) || 12));
    e.target.value = String(v);
    updateSettingsPatch({ auto_task_snapshot_interval_hours: v });
  });
  document.getElementById("setAutoSnapKeep").addEventListener("change", (e) => {
    const v = Math.max(1, Math.min(200, parseInt(e.target.value, 10) || 10));
    e.target.value = String(v);
    updateSettingsPatch({ auto_task_snapshot_keep: v });
  });

  // Task Snapshot Modal wiring
  document.getElementById("snapshotTabs").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-snap-tab]");
    if (btn) setSnapshotTab(btn.getAttribute("data-snap-tab"));
  });
  document.getElementById("snapExportOnlySelected").addEventListener("change", renderSnapshotExportSummary);
  document.getElementById("btnSnapDoExport").addEventListener("click", () => {
    const btn = document.getElementById("btnSnapDoExport");
    if (btn) btn.disabled = true;
    const includeBitv = !!document.getElementById("snapExportBitv").checked;
    const includeCatTags = !!document.getElementById("snapExportCatTags").checked;
    const onlySel = !!document.getElementById("snapExportOnlySelected").checked && selectedHashes.size > 0;
    sendIpc("export_tasks_snapshot", {
      include_bitv: includeBitv,
      include_categories_tags: includeCatTags,
      selected_hashes: onlySel ? Array.from(selectedHashes) : null
    });
  });
  document.getElementById("btnSnapPickFile").addEventListener("click", () => {
    sendIpc("pick_inspect_tasks_snapshot", {});
  });
  document.getElementById("snapRootsContainer").addEventListener("input", (e) => {
    const inp = e.target.closest("[data-remap-idx]");
    if (!inp) return;
    const idx = parseInt(inp.getAttribute("data-remap-idx"), 10);
    if (Number.isFinite(idx) && snapPathRemaps[idx]) {
      snapPathRemaps[idx].to_prefix = inp.value;
    }
  });
  document.getElementById("snapRootsContainer").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-remap-browse]");
    if (!btn) return;
    const idx = parseInt(btn.getAttribute("data-remap-browse"), 10);
    if (!Number.isFinite(idx) || !snapPathRemaps[idx]) return;
    sendIpc("pick_remap_folder", { index: idx, current: snapPathRemaps[idx].to_prefix || "" });
  });
  document.getElementById("snapTaskSearch").addEventListener("input", (e) => {
    snapTaskFilter = e.target.value || "";
    renderSnapshotTaskList();
  });
  document.getElementById("snapTaskList").addEventListener("change", (e) => {
    const chk = e.target.closest("[data-snap-hash]");
    if (!chk) return;
    const h = chk.getAttribute("data-snap-hash");
    if (!h) return;
    if (chk.checked) snapSelectedHashes.add(h);
    else snapSelectedHashes.delete(h);
  });
  document.getElementById("btnSnapSelectAll").addEventListener("click", () => {
    const tasks = (currentSnapPreview && Array.isArray(currentSnapPreview.tasks)) ? currentSnapPreview.tasks : [];
    const q = snapTaskFilter.trim().toLowerCase();
    for (let i = 0; i < tasks.length; i += 1) {
      const t = tasks[i];
      if (!q || `${t.custom_name || ""} ${t.name || ""} ${t.save_path || ""} ${t.category || ""} ${(t.tags || []).join(" ")}`.toLowerCase().includes(q)) {
        snapSelectedHashes.add(t.hash);
      }
    }
    const listEl = document.getElementById("snapTaskList");
    if (listEl) {
      const chks = listEl.querySelectorAll("[data-snap-hash]");
      for (let i = 0; i < chks.length; i += 1) {
        const chk = chks[i];
        chk.checked = snapSelectedHashes.has(chk.getAttribute("data-snap-hash"));
      }
    }
  });
  document.getElementById("btnSnapSelectNone").addEventListener("click", () => {
    snapSelectedHashes.clear();
    const listEl = document.getElementById("snapTaskList");
    if (listEl) {
      const chks = listEl.querySelectorAll("[data-snap-hash]");
      for (let i = 0; i < chks.length; i += 1) {
        chks[i].checked = false;
      }
    }
  });
  document.getElementById("btnSnapDoRestore").addEventListener("click", () => {
    if (!currentSnapPreview) return;
    const btn = document.getElementById("btnSnapDoRestore");
    if (btn) btn.disabled = true;
    const remaps = snapPathRemaps
      .filter((r) => r.to_prefix && r.to_prefix.trim() && r.to_prefix.trim() !== r.from_prefix)
      .map((r) => ({ from_prefix: r.from_prefix, to_prefix: r.to_prefix.trim() }));
    sendIpc("restore_tasks_snapshot", {
      source_path: currentSnapPreview.source_path || null,
      selected_hashes: Array.from(snapSelectedHashes),
      duplicate_mode: document.getElementById("snapDupMode").value || "skip",
      start_mode: document.getElementById("snapStartMode").value || "paused",
      restore_fastresume: !!document.getElementById("snapRestoreFastresume").checked,
      restore_categories_tags: !!document.getElementById("snapRestoreCatTags").checked,
      path_remaps: remaps
    });
  });
  document.getElementById("btnCheckUpdates").addEventListener("click", () => { manualUpdateCheck = true; sendIpc("check_updates", {}); });
  const btnCheckUpdAbout = document.getElementById("btnCheckUpdatesAbout");
  if (btnCheckUpdAbout) btnCheckUpdAbout.addEventListener("click", () => { manualUpdateCheck = true; sendIpc("check_updates", {}); });
  const btnOpenData = document.getElementById("btnOpenDataDir");
  if (btnOpenData) btnOpenData.addEventListener("click", () => sendIpc("open_data_dir", {}));
  const btnResetSet = document.getElementById("btnResetSettings");
  if (btnResetSet) btnResetSet.addEventListener("click", () => openModal("resetSettingsModal"));
  const btnResetSetConf = document.getElementById("btnResetSettingsConfirm");
  if (btnResetSetConf) {
    btnResetSetConf.addEventListener("click", () => {
      closeModalAnimated("resetSettingsModal");
      sendIpc("reset_settings", {});
      window.__stormToast("success", tr("reset_settings_done"));
    });
  }
  document.querySelectorAll("[data-open-url]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const url = btn.getAttribute("data-open-url");
      if (url) sendIpc("open_url", { url });
    });
  });
  document.getElementById("btnSystemPresetCategories").addEventListener("click", createHomeCategoriesPreset);

  document.getElementById("btnExportSettings").addEventListener("click", () => {
    if (!appState || !appState.settings) return;
    const payload = JSON.stringify(appState.settings, null, 2);
    const blob = new Blob([payload], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `storm-torrent-settings-${String((appState && appState.version) || "3.2.8").replace(/^[vV]/, "")}.json`;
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
    closeModalAnimated("categoryModal");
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
    } else if (mode === "add_trackers") {
      const raw = (document.getElementById("renameTrackersTextarea") && document.getElementById("renameTrackersTextarea").value) || "";
      const urls = raw.split(/\r?\n|\s+/).map((s) => s.trim()).filter(Boolean);
      if (urls.length > 0 && hash) {
        sendIpc("add_trackers", { hash, urls });
      }
    } else if (mode === "rename_file") {
      const newPath = document.getElementById("renameInput").value.trim();
      const idxRaw = document.getElementById("renameFileIdx").value;
      const oldPath = document.getElementById("renameOldVal").value;
      if (newPath && hash) {
        const idx = parseInt(idxRaw, 10);
        if (Number.isFinite(idx)) {
          sendIpc("rename_file", { hash, index: idx, new_path: newPath });
        } else if (oldPath) {
          sendIpc("rename_file", { hash, old_path: oldPath, new_path: newPath });
        }
      }
    } else if (mode === "rename_folder") {
      const newPath = document.getElementById("renameInput").value.trim();
      const oldPath = document.getElementById("renameOldVal").value;
      if (newPath && oldPath && hash) {
        sendIpc("rename_folder", { hash, old_path: oldPath, new_path: newPath });
      }
    } else if (mode === "edit_tracker") {
      const newUrl = document.getElementById("renameInput").value.trim();
      const oldUrl = document.getElementById("renameOldVal").value;
      if (newUrl && oldUrl && hash) {
        sendIpc("edit_tracker", { hash, old_url: oldUrl, new_url: newUrl });
      }
    } else {
      const name = document.getElementById("renameInput").value.trim();
      if (name) sendIpc("rename_torrent", { hash, name });
    }
    closeModalAnimated("renameModal");
  });

  // Torrent Creator Modal wiring
  document.getElementById("btnPickCreateSourceFile").addEventListener("click", () => {
    sendIpc("pick_source_file", { target: "create_source_path" });
  });
  document.getElementById("btnPickCreateSourceFolder").addEventListener("click", () => {
    sendIpc("pick_source_folder", { target: "create_source_path" });
  });
  document.getElementById("createSourcePath").addEventListener("change", (e) => {
    const p = e.target.value.trim();
    if (p) sendIpc("inspect_create_source", { path: p });
    else renderCreateSourceInfo(null);
  });
  document.getElementById("btnPickCreateOutput").addEventListener("click", () => {
    const src = document.getElementById("createSourcePath").value.trim().replace(/[\\/]+$/, "");
    const base = src ? src.split(/[\\/]/).pop() : "archive";
    sendIpc("pick_save_torrent_file", { target: "create_output_path", default_name: `${base || "archive"}.torrent` });
  });
  document.getElementById("btnStartCreateTorrent").addEventListener("click", () => {
    const sourcePath = document.getElementById("createSourcePath").value.trim();
    const outputPath = document.getElementById("createOutputPath").value.trim();
    if (!sourcePath || !outputPath) {
      window.__stormToast("error", tr("toast_error"));
      return;
    }
    const pieceLength = parseInt(document.getElementById("createPieceLength").value, 10) || 0;
    const trackers = document.getElementById("createTrackers").value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    const webSeeds = document.getElementById("createWebSeeds").value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    const tags = document.getElementById("createTags").value.split(",").map((s) => s.trim()).filter(Boolean);
    sendIpc("create_torrent", {
      source_path: sourcePath,
      output_path: outputPath,
      name: null,
      piece_length: pieceLength,
      trackers,
      web_seeds: webSeeds,
      comment: document.getElementById("createComment").value.trim(),
      private: document.getElementById("createPrivate").checked,
      start_seeding: document.getElementById("createStartSeeding").checked,
      category: document.getElementById("createCategory").value || "",
      tags
    });
  });
  document.getElementById("btnCancelCreateTorrent").addEventListener("click", () => {
    if (appState && appState.create_torrent_progress && appState.create_torrent_progress.active) {
      sendIpc("cancel_create_torrent", {});
    } else {
      closeModalAnimated("createTorrentModal");
    }
  });

  // RSS Modal wiring
  document.getElementById("btnRssRefreshAll").addEventListener("click", () => {
    rssRefreshing = true;
    const refBtn = document.getElementById("btnRssRefreshAll");
    if (refBtn) refBtn.disabled = true;
    const stPill = document.getElementById("rssRefreshStatus");
    if (stPill) {
      stPill.textContent = tr("rssRefreshing", "Обновление...");
      stPill.classList.remove("hidden");
    }
    sendIpc("refresh_rss", {});
    setTimeout(() => {
      if (rssRefreshing) {
        rssRefreshing = false;
        if (refBtn) refBtn.disabled = false;
        if (stPill) stPill.classList.add("hidden");
      }
    }, 10000);
  });
  document.getElementById("btnRssAddFeed").addEventListener("click", () => {
    const url = document.getElementById("rssNewUrl").value.trim();
    if (!url) return;
    const name = document.getElementById("rssNewName").value.trim() || url;
    const interval = Math.max(1, parseInt(document.getElementById("rssNewInterval").value, 10) || 15);
    sendIpc("add_rss_feed", { name, url, poll_interval_mins: interval });
    document.getElementById("rssNewName").value = "";
    document.getElementById("rssNewUrl").value = "";
  });
  document.getElementById("rssFeedsList").addEventListener("change", (e) => {
    const chk = e.target.closest("[data-rss-toggle-feed]");
    if (!chk) return;
    sendIpc("toggle_rss_feed", { id: chk.getAttribute("data-rss-toggle-feed"), enabled: chk.checked });
  });
  document.getElementById("rssFeedsList").addEventListener("click", (e) => {
    const refBtn = e.target.closest("[data-rss-refresh-feed]");
    if (refBtn) {
      e.stopPropagation();
      sendIpc("refresh_rss", { id: refBtn.getAttribute("data-rss-refresh-feed") });
      return;
    }
    const delBtn = e.target.closest("[data-rss-remove-feed]");
    if (delBtn) {
      e.stopPropagation();
      const id = delBtn.getAttribute("data-rss-remove-feed");
      if (rssSelectedFeedId === id) rssSelectedFeedId = "";
      sendIpc("remove_rss_feed", { id });
      return;
    }
    if (e.target.closest(".rss-feed-toggle-label, [data-rss-toggle-feed]")) { e.stopPropagation(); return; }
    const card = e.target.closest("[data-rss-select-feed]");
    if (card) {
      rssSelectedFeedId = card.getAttribute("data-rss-select-feed") || "";
      renderRssModal();
    }
  });
  document.getElementById("btnRssTabItems").addEventListener("click", () => {
    rssActiveTab = "items";
    renderRssModal();
  });
  document.getElementById("btnRssTabRules").addEventListener("click", () => {
    rssActiveTab = "rules";
    renderRssModal();
  });
  document.getElementById("btnRssTabRecs").addEventListener("click", () => {
    rssActiveTab = "recommendations";
    renderRssModal();
    if (rssRecommendations.length === 0) {
      sendIpc("get_rss_recommendations", {});
    }
  });
  document.getElementById("rssRecsList").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-rss-subscribe-url]");
    if (!btn || btn.disabled) return;
    const url = btn.getAttribute("data-rss-subscribe-url") || "";
    const name = btn.getAttribute("data-rss-subscribe-name") || url;
    if (!url) return;
    sendIpc("add_rss_feed", { name, url, poll_interval_mins: 30 });
    btn.disabled = true;
    btn.textContent = tr("rssRecSubscribed", "Подписано");
    btn.classList.remove("btn-primary");
    btn.classList.add("btn-ghost");
    window.__stormToast("success", `${name} - ${tr("rssRecSubscribed", "Подписано")}`);
  });
  document.getElementById("rssItemFilter").addEventListener("input", (e) => {
    rssItemSearch = e.target.value || "";
    renderRssModal();
  });
  document.getElementById("rssItemsList").addEventListener("click", (e) => {
    const dlBtn = e.target.closest("[data-rss-download-guid]");
    if (!dlBtn) return;
    sendIpc("download_rss_item", {
      feed_id: dlBtn.getAttribute("data-rss-download-feed") || "",
      guid: dlBtn.getAttribute("data-rss-download-guid") || ""
    });
  });
  document.getElementById("rssRulesList").addEventListener("click", (e) => {
    const editBtn = e.target.closest("[data-rss-edit-rule]");
    if (editBtn) {
      const id = editBtn.getAttribute("data-rss-edit-rule");
      const found = ((rssStore && rssStore.rules) || []).find((r) => r.id === id);
      if (found) resetRssRuleForm(found);
      return;
    }
    const delBtn = e.target.closest("[data-rss-remove-rule]");
    if (delBtn) {
      const id = delBtn.getAttribute("data-rss-remove-rule");
      if (id) sendIpc("remove_rss_rule", { id });
    }
  });
  document.getElementById("btnRssNewRule").addEventListener("click", () => resetRssRuleForm(null));
  document.getElementById("btnBrowseRssRulePath").addEventListener("click", () => {
    sendIpc("browse_folder", { target: "rss_rule_save_path" });
  });
  document.getElementById("rssRuleForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const name = document.getElementById("rssRuleName").value.trim();
    if (!name) return;
    const feedIds = Array.from(document.querySelectorAll("#rssRuleFeedsWrap .rss-rule-feed-cb:checked")).map((c) => c.value);
    const tags = document.getElementById("rssRuleTags").value.split(",").map((s) => s.trim()).filter(Boolean);
    const rule = {
      id: document.getElementById("rssRuleId").value || "",
      name,
      enabled: document.getElementById("rssRuleEnabled").checked,
      feed_ids: feedIds,
      must_contain: document.getElementById("rssRuleMustContain").value.trim(),
      must_not_contain: document.getElementById("rssRuleMustNotContain").value.trim(),
      use_regex: document.getElementById("rssRuleUseRegex").checked,
      category: document.getElementById("rssRuleCategory").value || "",
      tags,
      save_path: document.getElementById("rssRuleSavePath").value.trim(),
      apply_1g1r: document.getElementById("rssRuleApply1g1r").checked,
      rom_mode: document.getElementById("rssRuleRomMode").value || "1g1r",
      paused: document.getElementById("rssRulePaused").checked,
      matched_count: 0
    };
    sendIpc("save_rss_rule", rule);
    resetRssRuleForm(null);
  });

  // Lifetime Stats Modal wiring & chart hover tooltip
  document.getElementById("statsPeriodBar").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-stats-period]");
    if (!btn) return;
    const days = parseInt(btn.getAttribute("data-stats-period"), 10);
    if (days === 7 || days === 14 || days === 30) {
      statsPeriodDays = days;
      statsDailyHoverIdx = -1;
      renderStatsModal();
    }
  });
  document.getElementById("btnResetLifetimeStats").addEventListener("click", () => {
    document.getElementById("statsResetConfirmRow").classList.remove("hidden");
  });
  document.getElementById("btnCancelResetStats").addEventListener("click", () => {
    document.getElementById("statsResetConfirmRow").classList.add("hidden");
  });
  document.getElementById("btnConfirmResetStats").addEventListener("click", () => {
    document.getElementById("statsResetConfirmRow").classList.add("hidden");
    sendIpc("reset_lifetime_stats", {});
  });
  (() => {
    const canvas = document.getElementById("statsDailyChart");
    if (!canvas) return;
    canvas.addEventListener("mousemove", (e) => {
      if (statsChartBarsMeta.length === 0) return;
      const rect = canvas.getBoundingClientRect();
      const x = e.clientX - rect.left;
      let hit = -1;
      for (let i = 0; i < statsChartBarsMeta.length; i += 1) {
        if (x >= statsChartBarsMeta[i].x0 && x <= statsChartBarsMeta[i].x1) {
          hit = i;
          break;
        }
      }
      if (hit !== statsDailyHoverIdx) {
        statsDailyHoverIdx = hit;
        drawStatsDailyChart(hit);
      }
      if (hit !== -1) {
        const it = statsChartBarsMeta[hit].item;
        showCanvasTooltip(
          e.clientX,
          e.clientY,
          `<strong>${escapeHtml(it.date)}</strong><br/>↓ ${escapeHtml(formatBytes(it.dl))} &nbsp; ↑ ${escapeHtml(formatBytes(it.ul))}`
        );
      } else {
        hideCanvasTooltip();
      }
    });
    canvas.addEventListener("mouseleave", () => {
      if (statsDailyHoverIdx !== -1) {
        statsDailyHoverIdx = -1;
        drawStatsDailyChart(-1);
      }
      hideCanvasTooltip();
    });
  })();

  document.getElementById("btnConfirmDelete").addEventListener("click", () => {
    const deleteFiles = document.getElementById("chkDeleteFiles").checked;
    sendIpc("delete", { hashes: pendingDeleteHashes, delete_files: deleteFiles });
    pendingDeleteHashes = [];
    closeModalAnimated("confirmDeleteModal");
  });

  document.querySelectorAll("[data-close-modal]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-close-modal");
      if (id === "addModal") {
        closeAddModal(false);
      } else if (id) {
        closeModalAnimated(id);
      }
    });
  });

  document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
    let downOnBackdrop = false;
    backdrop.addEventListener("pointerdown", (e) => {
      downOnBackdrop = (e.target === backdrop);
    });
    backdrop.addEventListener("click", (e) => {
      if (downOnBackdrop && e.target === backdrop) {
        if (backdrop.id === "addModal") closeAddModal(false);
        else closeModalAnimated(backdrop);
      }
      downOnBackdrop = false;
    });
  });

  // Drag & Drop .torrent files or magnet links (Law 71: ignore internal vfile DnD)
  function isExternalDropEvent(e) {
    if (addDragPayload) return false;
    const dt = e.dataTransfer;
    if (!dt) return false;
    const types = Array.from(dt.types || []);
    return types.includes("Files") || types.includes("text/uri-list") || types.includes("text/plain");
  }
  window.addEventListener("dragenter", (e) => {
    if (!isExternalDropEvent(e)) return;
    e.preventDefault();
    dragEnterDepth += 1;
    const ov = document.getElementById("dropOverlay");
    if (ov) ov.classList.remove("hidden");
  });
  window.addEventListener("dragover", (e) => {
    if (!isExternalDropEvent(e)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
  });
  window.addEventListener("dragleave", (e) => {
    if (!isExternalDropEvent(e)) return;
    e.preventDefault();
    dragEnterDepth = Math.max(0, dragEnterDepth - 1);
    if (dragEnterDepth === 0) {
      const ov = document.getElementById("dropOverlay");
      if (ov) ov.classList.add("hidden");
    }
  });
  window.addEventListener("drop", (e) => {
    if (addDragPayload) return;
    e.preventDefault();
    dragEnterDepth = 0;
    const ov = document.getElementById("dropOverlay");
    if (ov) ov.classList.add("hidden");
    const files = e.dataTransfer && e.dataTransfer.files;
    if (files && files.length > 0) {
      const torrentFiles = Array.from(files).filter((f) => /\.torrent$/i.test(f.name || ""));
      if (torrentFiles.length > 0) {
        torrentFiles.forEach((f, idx) => {
          if (idx === 0) handleTorrentFileObject(f);
          else setTimeout(() => handleTorrentFileObject(f), idx * 140);
        });
      } else {
        handleTorrentFileObject(files[0]);
      }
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

  function buildCmdPaletteEntries(query) {
    const q = String(query || "").trim().toLowerCase();
    const out = [];
    const pushItem = (label, cat, run) => {
      if (!q || label.toLowerCase().includes(q) || cat.toLowerCase().includes(q)) {
        out.push({ label, cat, run });
      }
    };
    const cNav = trEx("cmd_cat_nav", "Navigation");
    const cAct = trEx("cmd_cat_action", "Action");
    const cSet = trEx("cmd_cat_settings", "Settings");
    const cTor = trEx("cmd_cat_torrent", "Torrent");

    [
      ["all", "nav_all"],
      ["downloading", "nav_downloading"],
      ["seeding", "nav_seeding"],
      ["completed", "nav_completed"],
      ["paused", "nav_paused"],
      ["active", "nav_active"],
      ["error", "nav_errors"]
    ].forEach(([fid, key]) => {
      pushItem(trEx(key, fid), cNav, () => {
        activeFilter = fid;
        renderSidebar();
        renderToolbarState();
        renderTorrentsList();
        renderDetailsDrawer();
      });
    });

    pushItem(trEx("add_torrent", "Add Torrent"), cAct, () => sendIpc("pick_torrent_file", {}));
    pushItem(trEx("add_magnet", "Add Magnet"), cAct, () => openAddModal("magnet", ""));
    pushItem(trEx("tip_settings", "Settings"), cSet, () => openSettingsModal("appearance"));
    pushItem(trEx("stab_appearance", "Appearance"), cSet, () => openSettingsModal("appearance"));
    pushItem(trEx("stab_downloads", "Downloads"), cSet, () => openSettingsModal("downloads"));
    pushItem(trEx("stab_speed", "Speed"), cSet, () => openSettingsModal("speed"));
    pushItem(trEx("stab_network", "Network"), cSet, () => openSettingsModal("network"));
    pushItem(trEx("tip_guide", "User Guide"), cAct, () => openGuideModal());
    pushItem(trEx("reset_layout_sizes", "Reset Panel, Window and Column Sizes"), cAct, () => resetAllLayoutSizes());
    pushItem(trEx("compact_mode", "Compact Mode"), cAct, () => {
      const b = document.getElementById("btnCompact");
      if (b) b.click();
    });

    const torrents = (appState && Array.isArray(appState.torrents)) ? appState.torrents : [];
    for (let i = 0; i < torrents.length && out.length < 48; i += 1) {
      const t = torrents[i];
      if (!t || !t.name) continue;
      if (!q || t.name.toLowerCase().includes(q) || (t.category && t.category.toLowerCase().includes(q))) {
        pushItem(t.name, cTor, () => {
          activeFilter = "all";
          selectedHashes.clear();
          selectedHashes.add(t.hash);
          selectTorrentHash(t.hash);
          renderSidebar();
          renderTorrentsList();
          const dr = document.getElementById("detailsDrawer");
          if (dr) dr.classList.remove("collapsed");
          renderDetailsDrawer();
        });
      }
    }
    return out.slice(0, 32);
  }

  function renderCmdPaletteList() {
    const listEl = document.getElementById("cmdPaletteList");
    const inp = document.getElementById("cmdPaletteInput");
    if (!listEl || !inp) return;
    cmdPaletteItems = buildCmdPaletteEntries(inp.value);
    if (cmdPaletteSelectedIdx >= cmdPaletteItems.length) cmdPaletteSelectedIdx = 0;
    if (cmdPaletteItems.length === 0) {
      setSafeHtml(listEl, `<div class="hyp-cmd-empty">${escapeHtml(trEx("cmd_palette_empty", "No results found"))}</div>`);
      return;
    }
    setSafeHtml(listEl, cmdPaletteItems.map((it, idx) =>
      `<button class="hyp-cmd-item ${idx === cmdPaletteSelectedIdx ? "selected" : ""}" data-cmd-idx="${idx}" type="button"><span>${escapeHtml(it.label)}</span><span class="hyp-cmd-cat">${escapeHtml(it.cat)}</span></button>`
    ).join(""));
  }

  function openCmdPalette() {
    if (window.STORM_PRISM && window.STORM_PRISM.CommandPalette) {
      const cmds = buildPrismPaletteCommands();
      window.STORM_PRISM.CommandPalette.register(cmds);
      window.STORM_PRISM.CommandPalette.open(cmds);
      return;
    }
    const inp = document.getElementById("cmdPaletteInput");
    if (inp) inp.value = "";
    cmdPaletteSelectedIdx = 0;
    renderCmdPaletteList();
    openModal("cmdPaletteModal");
    if (inp) setTimeout(() => inp.focus(), 10);
  }

  const btnCmdPal = document.getElementById("btnCmdPalette");
  if (btnCmdPal) btnCmdPal.addEventListener("click", openCmdPalette);
  const cmdPalInp = document.getElementById("cmdPaletteInput");
  if (cmdPalInp) {
    cmdPalInp.addEventListener("input", () => {
      cmdPaletteSelectedIdx = 0;
      renderCmdPaletteList();
    });
    cmdPalInp.addEventListener("keydown", (ev) => {
      if (ev.key === "ArrowDown") {
        ev.preventDefault();
        if (cmdPaletteItems.length) {
          cmdPaletteSelectedIdx = (cmdPaletteSelectedIdx + 1) % cmdPaletteItems.length;
          renderCmdPaletteList();
        }
      } else if (ev.key === "ArrowUp") {
        ev.preventDefault();
        if (cmdPaletteItems.length) {
          cmdPaletteSelectedIdx = (cmdPaletteSelectedIdx - 1 + cmdPaletteItems.length) % cmdPaletteItems.length;
          renderCmdPaletteList();
        }
      } else if (ev.key === "Enter") {
        ev.preventDefault();
        const chosen = cmdPaletteItems[cmdPaletteSelectedIdx];
        closeModalAnimated("cmdPaletteModal");
        if (chosen && typeof chosen.run === "function") chosen.run();
      }
    });
  }
  const cmdPalList = document.getElementById("cmdPaletteList");
  if (cmdPalList) {
    cmdPalList.addEventListener("click", (ev) => {
      const btn = ev.target.closest("[data-cmd-idx]");
      if (!btn) return;
      const idx = Number(btn.getAttribute("data-cmd-idx"));
      const chosen = cmdPaletteItems[idx];
      closeModalAnimated("cmdPaletteModal");
      if (chosen && typeof chosen.run === "function") chosen.run();
    });
  }
  const cmdPalModal = document.getElementById("cmdPaletteModal");
  if (cmdPalModal) {
    cmdPalModal.addEventListener("mousedown", (ev) => {
      if (ev.target === cmdPalModal) closeModalAnimated("cmdPaletteModal");
    });
  }

  // Keyboard Shortcuts: Ctrl+O, Ctrl+A, Space, Delete, ESC
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      const cm = document.getElementById("cmdPaletteModal");
      if (cm && !cm.classList.contains("hidden")) closeModalAnimated("cmdPaletteModal");
      else openCmdPalette();
      return;
    }
    if (e.key === "F11" || e.code === "F11") {
      e.preventDefault();
      toggleWindowFullscreen();
      return;
    }
    if (e.key === "F1") {
      e.preventDefault();
      if (window.STORM_PRISM && window.STORM_PRISM.ContextHelp) window.STORM_PRISM.ContextHelp.show(tr("guide_sub", "Use Ctrl+K for Command Palette and Esc to close.")); 
      openGuideModal();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.code === "KeyB" && !isTypingTarget(e.target)) {
      e.preventDefault();
      const sbBtn = document.getElementById("btnToggleSidebar");
      if (sbBtn) sbBtn.click();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.code === "Comma") {
      e.preventDefault();
      openSettingsModal("appearance");
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.code === "KeyF") {
      e.preventDefault();
      const inp = document.getElementById("searchInput");
      if (inp) {
        inp.focus();
        inp.select();
      }
      return;
    }
    if (e.key === "Escape") {
      if (e._stormEscHandled) return;
      if (window.STORM_PRISM && window.STORM_PRISM.CommandPalette && window.STORM_PRISM.CommandPalette.isOpen()) { window.STORM_PRISM.CommandPalette.close(); return; }
      if (stormUniversalCtx && stormUniversalCtx.isOpen()) {
        stormUniversalCtx.close();
        return;
      }
      if (activeCenteredPopup) {
        closeCenteredPopupElement();
        return;
      }
      const openDrop = document.querySelector(".storm-dd.open, .tag-picker.open");
      const colPop = document.getElementById("colPickerPopover");
      const datMenu = document.getElementById("addDatMenu");
      const ctxMenu = document.getElementById("contextMenu");
      const dropOverlay = document.getElementById("dropOverlay");
      if (
        openDrop ||
        (colPop && !colPop.classList.contains("hidden")) ||
        (datMenu && !datMenu.classList.contains("hidden")) ||
        (ctxMenu && !ctxMenu.classList.contains("hidden")) ||
        inlineCatPopoverEl
      ) {
        closeContextMenu();
        closeAllCustomPopups();
        closeColumnPickerPopover();
        closeInlineCategoryPopover();
        return;
      }
      if (dropOverlay && !dropOverlay.classList.contains("hidden")) {
        dropOverlay.classList.add("hidden");
        return;
      }
      const topModal = getTopmostVisibleModal();
      if (topModal) {
        if (topModal.id === "addModal") closeAddModal(false);
        else closeModalAnimated(topModal);
        return;
      }
      if (isWindowFullscreen || document.fullscreenElement) {
        toggleWindowFullscreen(false);
        return;
      }
      return;
    }
    const topGuide = getTopmostVisibleModal();
    if (topGuide && topGuide.id === "guideModal" && window.STORM_GUIDE) {
      if (e.key === "ArrowRight") {
        e.preventDefault();
        window.STORM_GUIDE.step(1, document.getElementById("guideModalBody"), {
          tr: trEx,
          esc: escapeHtml,
          jump: (target) => {
            closeModalAnimated("guideModal");
            if (target === "add") openAddModal("magnet");
            else if (target === "stats") openStatsModal();
            else if (target === "settings") openSettingsModal("appearance");
          }
        });
        return;
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        window.STORM_GUIDE.step(-1, document.getElementById("guideModalBody"), {
          tr: trEx,
          esc: escapeHtml,
          jump: (target) => {
            closeModalAnimated("guideModal");
            if (target === "add") openAddModal("magnet");
            else if (target === "stats") openStatsModal();
            else if (target === "settings") openSettingsModal("appearance");
          }
        });
        return;
      }
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
      e.preventDefault();
      sendIpc("pick_torrent_file", {});
      return;
    }
    const active = document.activeElement;
    const inInput = active && (active.tagName === "INPUT" || active.tagName === "TEXTAREA" || active.tagName === "SELECT");
    if (inInput) return;

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a") {
      const list = lastFilteredTorrents.length > 0 ? lastFilteredTorrents : getFilteredTorrents();
      if (list.length > 0) {
        e.preventDefault();
        selectedHashes.clear();
        for (let i = 0; i < list.length; i += 1) {
          selectedHashes.add(list[i].hash);
        }
        selectTorrentHash(list[0].hash);
        lastClickedHash = list[0].hash;
        syncSelectionUiFast();
        const drawer = document.getElementById("detailsDrawer");
        if (drawer && !drawer.classList.contains("collapsed")) {
          renderDetailsDrawer();
        }
      }
      return;
    }

    const anyModalOpen = !!document.querySelector(".modal-backdrop:not(.hidden)");
    if (anyModalOpen) return;

    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const list = lastFilteredTorrents.length > 0 ? lastFilteredTorrents : getFilteredTorrents();
      if (list.length === 0) return;
      e.preventDefault();
      const curIdx = selectedHash && lastFilteredIndexByHash.has(selectedHash)
        ? lastFilteredIndexByHash.get(selectedHash)
        : list.findIndex((t) => t.hash === selectedHash);
      let nextIdx;
      if (curIdx === -1) {
        nextIdx = e.key === "ArrowDown" ? 0 : list.length - 1;
      } else {
        nextIdx = e.key === "ArrowDown"
          ? Math.min(list.length - 1, curIdx + 1)
          : Math.max(0, curIdx - 1);
      }
      const nextHash = list[nextIdx].hash;
      selectedHashes.clear();
      selectedHashes.add(nextHash);
      lastClickedHash = nextHash;
      selectTorrentHash(nextHash);
      ensureTorrentIndexVisible(nextIdx, nextHash);
      syncSelectionUiFast();
      const drawer = document.getElementById("detailsDrawer");
      if (drawer && !drawer.classList.contains("collapsed")) {
        renderDetailsDrawer();
      }
      return;
    }

    if (e.key === "Enter" && selectedHash) {
      e.preventDefault();
      const drawer = document.getElementById("detailsDrawer");
      if (drawer) drawer.classList.remove("collapsed");
      selectTorrentHash(selectedHash);
      renderDetailsDrawer();
      requestAnimationFrame(() => redrawVisibleCanvases());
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
      const drawer = document.getElementById("detailsDrawer");
      if (document.hidden || window.__stormUiHidden) {
        stopDetailTimer();
        return;
      }
      if (selectedHash && selectedHashes.size <= 1 && drawer && !drawer.classList.contains("collapsed")) {
        sendIpc("get_torrent_detail", { hash: selectedHash, include_files: activeDetailTab === "files" });
      }
    }, 2000);
  }

  window.__stormSetHidden = function (hidden) {
    window.__stormUiHidden = !!hidden;
    if (window.__stormUiHidden) {
      stopDetailTimer();
    } else {
      startDetailTimer();
      if (latestPendingState) flushPendingState();
      sendIpc("get_state", {});
      requestAnimationFrame(() => redrawVisibleCanvases());
    }
  };

  document.addEventListener("visibilitychange", () => {
    if (document.hidden || window.__stormUiHidden) {
      stopDetailTimer();
    } else {
      startDetailTimer();
      requestAnimationFrame(() => redrawVisibleCanvases());
    }
  });

  startDetailTimer();

  const btnResetLayoutSizesEl = document.getElementById("btnResetLayoutSizes");
  if (btnResetLayoutSizesEl) {
    btnResetLayoutSizesEl.addEventListener("click", () => resetAllLayoutSizes());
  }

  window.addEventListener("resize", () => {
    if (_resizeRafId) return;
    _resizeRafId = requestAnimationFrame(() => {
      _resizeRafId = 0;
      cachedCardsOffsetTop = -1;
      clampVisibleModals();
      syncWinMaxSnapRect();
      measuredCardHeight = 0;
      measuredTableRowHeight = 0;
      _lastSpeedChartFp = "";
      _lastPieceMapFp = "";
      if (appState) {
        renderHeaderAndKpis();
        renderDetailsDrawer();
        if (lastFilteredTorrents.length > VIRTUAL_THRESHOLD) {
          renderVirtualizedSliceOnly();
        }
      }
    });
  });

  // Initialize Custom Dropdowns, Tag Pickers, Resizable/Draggable Modals, Canvas Observers & Hover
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
  upgradeDropdown(document.getElementById("setMgmtMode"));
  upgradeDropdown(document.getElementById("setDefaultStopCondition"));
  upgradeDropdown(document.getElementById("setDefaultContentLayout"));
  upgradeDropdown(document.getElementById("setDefaultCategory"));
  upgradeDropdown(document.getElementById("setRomDefaultMode"));
  upgradeDropdown(document.getElementById("setRomDefaultPreset"));
  upgradeDropdown(document.getElementById("setViewMode"));
  upgradeDropdown(document.getElementById("setUiDensity"));
  upgradeDropdown(document.getElementById("setOnAllComplete"));
  upgradeDropdown(document.getElementById("setGameModeAction"));
  upgradeDropdown(document.getElementById("setBindInterface"));
  upgradeDropdown(document.getElementById("setProxyType"));
  upgradeDropdown(document.getElementById("createPieceLength"));
  upgradeDropdown(document.getElementById("createCategory"));
  upgradeDropdown(document.getElementById("rssRuleCategory"));
  upgradeDropdown(document.getElementById("rssRuleRomMode"));
  upgradeDropdown(document.getElementById("renameCategorySelect"));
  upgradeDropdown(document.getElementById("selDetailCategory"));
  upgradeDropdown(document.getElementById("setFloatingWidgetSize"));
  upgradeDropdown(document.getElementById("setMaxRequestWindow"));
  upgradeDropdown(document.getElementById("setWriteCacheMib"));
  upgradeDropdown(document.getElementById("setEncryptionMode"));
  upgradeDropdown(document.getElementById("snapDupMode"));
  upgradeDropdown(document.getElementById("snapStartMode"));

  addTagPicker = createTagPicker("addTagPicker");
  editTagPicker = createTagPicker("editTagPicker");
  setDefaultTagPicker = createTagPicker("setDefaultTagPicker", (tags) => updateSettingsPatch({ default_tags: tags }));
  initResizableDraggableModals();
  applySavedLayoutSizes();
  initSubTableResizers();
  syncAllRangeFills();
  initCanvasResizeObservers();
  bindChartHover(document.getElementById("speedChart"));
  bindChartHover(document.getElementById("detailSpeedChart"));
  bindPieceMapHover(document.getElementById("pieceMapCanvas"));

  // Immediate synchronous startup mount handshake (never blocked by hidden WebView2 rAF suspension!)
  sendIpc("ui_ready", {});
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => sendIpc("ui_ready", {}), { once: true });
  }
  requestAnimationFrame(() => {
    sendIpc("ui_ready", {});
    redrawVisibleCanvases();
    syncWinMaxSnapRect(true);
  });

  // Resilient startup bootstrap pull until initial state arrives
  [120, 400, 1000, 2200].forEach((delayMs) => {
    setTimeout(() => {
      if (!appState) {
        sendIpc("get_state", {});
      }
    }, delayMs);
  });

  // STORM PRISM: Modal Focus Trap, Keyboard List Navigation & Radial Energy Ripple
  document.addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      const topModal = getTopmostVisibleModal();
      if (topModal) {
        const focusables = focusableInModal(topModal.querySelector(".modal-card") || topModal);
        if (focusables.length > 0) {
          const first = focusables[0];
          const last = focusables[focusables.length - 1];
          if (e.shiftKey && (document.activeElement === first || !topModal.contains(document.activeElement))) {
            e.preventDefault();
            last.focus();
          } else if (!e.shiftKey && (document.activeElement === last || !topModal.contains(document.activeElement))) {
            e.preventDefault();
            first.focus();
          }
        }
      }
      return;
    }
    const row = document.activeElement && document.activeElement.closest && document.activeElement.closest("[data-hash]");
    if (!row || getTopmostVisibleModal()) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Home" || e.key === "End") {
      const items = Array.from(document.querySelectorAll("#torrentList [data-hash], #torrentTableBody [data-hash]"));
      const idx = items.indexOf(row);
      if (idx === -1 || !items.length) return;
      e.preventDefault();
      let nextIdx = idx;
      if (e.key === "ArrowDown") nextIdx = Math.min(items.length - 1, idx + 1);
      else if (e.key === "ArrowUp") nextIdx = Math.max(0, idx - 1);
      else if (e.key === "Home") nextIdx = 0;
      else if (e.key === "End") nextIdx = items.length - 1;
      const target = items[nextIdx];
      if (target) {
        target.focus({ preventScroll: false });
        target.click();
      }
    } else if (e.key === "Enter" || e.key === " ") {
      if (document.activeElement === row) {
        e.preventDefault();
        row.click();
      }
    }
  });

  document.addEventListener("pointerdown", (e) => {
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const btn = e.target && e.target.closest && e.target.closest(".btn-3d, .hv-btn");
    if (!btn || btn.disabled) return;
    const rect = btn.getBoundingClientRect();
    const size = Math.max(rect.width, rect.height) * 1.15;
    const rip = document.createElement("span");
    rip.className = "hv-ripple";
    rip.style.width = `${size}px`;
    rip.style.height = `${size}px`;
    rip.style.left = `${e.clientX - rect.left - size / 2}px`;
    rip.style.top = `${e.clientY - rect.top - size / 2}px`;
    btn.appendChild(rip);
    setTimeout(() => rip.remove(), 460);
  }, { passive: true });

  // STORM PRISM (5.0.0, Law 82 / G-UNIVERSAL-THEMED-CONTEXT-MENUS / DEF-034)
  // Universal 13-theme right-click context menu engine using flat multicolor var(--ico-*) SVGs
  const StormContextMenu = (function () {
    const ICON_KEY_MAP = {
      copy: "copy",
      paste: "file_doc",
      selectAll: "grid",
      refresh: "sync",
      theme: "palette",
      settings: "settings",
      hotkeys: "keys",
      fullscreen: "external",
      layout: "layout",
      add: "plus",
      table: "table",
      stats: "chart",
      info: "info",
      close: "close",
      trash: "trash"
    };
    function getCtxIcon(name) {
      return renderMonolithIcon(ICON_KEY_MAP[name] || "info", 16);
    }

    function createContextMenu(opts) {
      const cfg = opts || {};
      const hostEl = cfg.hostEl || document.body;
      let menuEl = hostEl.querySelector(":scope > .storm-ctx-menu");
      if (!menuEl) {
        menuEl = document.createElement("div");
        menuEl.className = "storm-ctx-menu";
        menuEl.setAttribute("role", "menu");
        menuEl.setAttribute("aria-label", trEx("ctx_menu_aria", "Context menu"));
        menuEl.hidden = true;
        hostEl.appendChild(menuEl);
      }
      let lastTriggerEl = null;

      function isOpen() {
        return !menuEl.hidden;
      }

      function getButtons() {
        return Array.from(menuEl.querySelectorAll("button.storm-ctx-item:not(:disabled)"));
      }

      function close() {
        if (menuEl.hidden) return;
        menuEl.hidden = true;
        setSafeHtml(menuEl, "");
        if (typeof cfg.onClose === "function") cfg.onClose();
        if (lastTriggerEl && typeof lastTriggerEl.focus === "function" && lastTriggerEl.isConnected) {
          try {
            lastTriggerEl.focus({ preventScroll: true });
          } catch (err) {
            console.warn("[StormContextMenu:focus]", err);
          }
        }
        lastTriggerEl = null;
      }

      function openAt(x, y, spec) {
        const payload = spec && Array.isArray(spec.items) ? spec : { header: "STORM PRISM", items: [] };
        menuEl.setAttribute("aria-label", trEx("ctx_menu_aria", "Context menu"));
        setSafeHtml(menuEl, "");
        if (payload.header) {
          const hd = document.createElement("div");
          hd.className = "storm-ctx-header";
          hd.textContent = String(payload.header);
          menuEl.appendChild(hd);
        }
        for (const it of payload.items) {
          if (!it) continue;
          if (it.sep) {
            const sp = document.createElement("div");
            sp.className = "storm-ctx-sep";
            sp.setAttribute("role", "separator");
            menuEl.appendChild(sp);
            continue;
          }
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = "storm-ctx-item" + (it.danger ? " is-danger" : "");
          btn.setAttribute("role", "menuitem");
          if (it.disabled) btn.disabled = true;
          const ico = document.createElement("span");
          ico.className = "storm-ctx-ico";
          setSafeHtml(ico, getCtxIcon(it.icon));
          const lbl = document.createElement("span");
          lbl.className = "storm-ctx-lbl";
          lbl.textContent = String(it.label || "");
          btn.appendChild(ico);
          btn.appendChild(lbl);
          if (it.kbd) {
            const kbd = document.createElement("span");
            kbd.className = "storm-ctx-kbd";
            kbd.textContent = String(it.kbd);
            btn.appendChild(kbd);
          }
          btn.addEventListener("click", (ev) => {
            ev.stopPropagation();
            close();
            if (typeof it.action === "function") {
              try {
                it.action();
              } catch (err) {
                console.warn("[StormContextMenu:action]", err);
              }
            }
          });
          menuEl.appendChild(btn);
        }
        menuEl.hidden = false;
        menuEl.style.left = "0px";
        menuEl.style.top = "0px";
        const r = menuEl.getBoundingClientRect();
        const vw = window.innerWidth;
        const vh = window.innerHeight;
        const clampedX = Math.max(8, Math.min(Math.round(x), Math.max(8, Math.round(vw - r.width - 8))));
        const clampedY = Math.max(8, Math.min(Math.round(y), Math.max(8, Math.round(vh - r.height - 8))));
        menuEl.style.left = clampedX + "px";
        menuEl.style.top = clampedY + "px";
        if (typeof cfg.onOpen === "function") cfg.onOpen(payload);
      }

      function handleContextMenu(e) {
        lastTriggerEl = document.activeElement;
        const resolved = typeof cfg.resolve === "function" ? cfg.resolve(e.target, e) : null;
        if (resolved && resolved.skip) return;
        if (!resolved || !Array.isArray(resolved.items) || !resolved.items.length) return;
        e.preventDefault();
        e.stopPropagation();
        const ptX = (e.clientX || e.clientY) ? e.clientX : Math.round(window.innerWidth * 0.25);
        const ptY = (e.clientX || e.clientY) ? e.clientY : Math.round(window.innerHeight * 0.25);
        openAt(ptX, ptY, resolved);
      }

      function handleKeyDown(e) {
        if (menuEl.hidden) return;
        if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          close();
          return;
        }
        const btns = getButtons();
        if (!btns.length) return;
        const idx = btns.indexOf(document.activeElement);
        if (e.key === "ArrowDown") {
          e.preventDefault();
          btns[(idx + 1 + btns.length) % btns.length].focus();
        } else if (e.key === "ArrowUp") {
          e.preventDefault();
          btns[(idx - 1 + btns.length) % btns.length].focus();
        } else if (e.key === "Home") {
          e.preventDefault();
          btns[0].focus();
        } else if (e.key === "End") {
          e.preventDefault();
          btns[btns.length - 1].focus();
        } else if (e.key === "Enter" || e.key === " ") {
          if (idx >= 0) {
            e.preventDefault();
            btns[idx].click();
          }
        }
      }

      function handleOutsidePointer(e) {
        if (!menuEl.hidden && !menuEl.contains(e.target)) close();
      }

      const listenTarget = cfg.listenTarget || document;
      listenTarget.addEventListener("contextmenu", handleContextMenu);
      document.addEventListener("mousedown", handleOutsidePointer, true);
      document.addEventListener("keydown", handleKeyDown, true);
      window.addEventListener("resize", close);
      window.addEventListener("blur", close);
      window.addEventListener("scroll", close, true);

      return {
        element: menuEl,
        isOpen,
        openAt,
        close,
        destroy: () => {
          listenTarget.removeEventListener("contextmenu", handleContextMenu);
          document.removeEventListener("mousedown", handleOutsidePointer, true);
          document.removeEventListener("keydown", handleKeyDown, true);
          window.removeEventListener("resize", close);
          window.removeEventListener("blur", close);
          window.removeEventListener("scroll", close, true);
        }
      };
    }

    return { getCtxIcon, ICONS: ICON_KEY_MAP, createContextMenu, bindUniversalContextMenus: createContextMenu };
  })();

  function cycleMonolithTheme() {
    const cur = String((appState && appState.settings && appState.settings.theme) || "midnight").toLowerCase();
    const list = THEMES.length ? THEMES.map((t) => String(t.id || t.key || "").toLowerCase()).filter(Boolean) : [
      "day", "night", "midnight", "dream", "elements", "gothic", "energy", "blade", "electro", "fantasy", "cyberpunk_2077", "warhammer_40k", "city"
    ];
    const idx = list.indexOf(cur);
    const next = list[(idx + 1 + list.length) % list.length] || "midnight";
    if (appState && appState.settings) {
      appState.settings.theme = next;
      applyAppearance(appState.settings);
    }
    updateSettingsPatch({ theme: next });
  }

  function resolveDesktopContextMenu(target) {
    const el = target && target.nodeType === 1 ? target : null;
    if (el && el.closest("#contextMenu")) return { skip: true };
    // Zone 1: Inputs / textareas / selects
    if (el && el.closest("input, textarea, select, [contenteditable='true']")) {
      const inp = el.closest("input, textarea, select, [contenteditable='true']");
      const writable = inp.tagName !== "SELECT" && !inp.readOnly && !inp.disabled;
      return {
        header: trEx("ctx_zone_input", "Input field"),
        items: [
          { label: trEx("ctx_copy_text", "Copy text"), icon: "copy", kbd: "Ctrl+C", action: () => copyToClipboard(inp.value || inp.textContent || "") },
          {
            label: trEx("ctx_paste", "Paste"),
            icon: "paste",
            kbd: "Ctrl+V",
            disabled: !writable,
            action: () => {
              if (!writable || !navigator.clipboard || !navigator.clipboard.readText) return;
              navigator.clipboard.readText().then((txt) => {
                if ("value" in inp && typeof txt === "string") {
                  inp.value = txt;
                  inp.dispatchEvent(new Event("input", { bubbles: true }));
                }
              }).catch((err) => {
                console.warn("[StormContextMenu:paste]", err);
              });
            }
          },
          { label: trEx("ctx_select_all", "Select all"), icon: "selectAll", kbd: "Ctrl+A", action: () => { if (typeof inp.select === "function") inp.select(); } },
          { sep: true },
          {
            label: trEx("ctx_clear_field", "Clear field"),
            icon: "trash",
            danger: true,
            disabled: !writable,
            action: () => {
              if ("value" in inp) {
                inp.value = "";
                inp.dispatchEvent(new Event("input", { bubbles: true }));
              }
            }
          }
        ]
      };
    }
    // Zone 2: Tables / table headers
    if (el && el.closest("thead, th, table, #detailModal table, .detail-table")) {
      const cell = el.closest("td, th");
      const row = el.closest("tr");
      return {
        header: trEx("ctx_zone_table", "Table"),
        items: [
          { label: trEx("ctx_copy_cell", "Copy cell"), icon: "copy", action: () => copyToClipboard(cell ? cell.innerText.trim() : "") },
          { label: trEx("ctx_copy_row", "Copy row"), icon: "table", action: () => copyToClipboard(row ? row.innerText.replace(/\s+/g, " ").trim() : "") },
          { sep: true },
          {
            label: trEx("table_columns_btn", "Columns"),
            icon: "layout",
            action: () => {
              const btn = document.getElementById("btnTableColumns");
              if (btn) btn.click();
            }
          },
          { label: trEx("ctx_refresh_view", "Refresh view"), icon: "refresh", kbd: "F5", action: () => renderAll() }
        ]
      };
    }
    // Zone 3: Navigation menus / sidebar / topbar / toolbar
    if (el && el.closest(".sidebar, .nav-item, .hyp-nav-bar, .hyp-nav-item, .titlebar, #btnToggleSidebar, .toolbar")) {
      return {
        header: trEx("ctx_zone_nav", "Navigation"),
        items: [
          { label: trEx("ctx_toggle_sidebar", "Toggle sidebar"), icon: "layout", kbd: "Ctrl+B", action: () => { const b = document.getElementById("btnToggleSidebar"); if (b) b.click(); } },
          { label: trEx("ctx_add_torrent", "Add torrent"), icon: "add", action: () => openAddModal("magnet") },
          { label: trEx("ctx_open_settings", "Open settings"), icon: "settings", kbd: "Ctrl+,", action: () => openSettingsModal("appearance") },
          { sep: true },
          { label: trEx("ctx_switch_theme", "Switch theme"), icon: "theme", action: () => cycleMonolithTheme() }
        ]
      };
    }
    // Zone 4: Tabs
    if (el && el.closest("[role='tab'], .details-tab, .detail-tab, .settings-tab, .stab-btn")) {
      return {
        header: trEx("ctx_zone_tab", "Tab"),
        items: [
          { label: trEx("ctx_open_settings", "Open settings"), icon: "settings", kbd: "Ctrl+,", action: () => openSettingsModal("appearance") },
          { label: trEx("ctx_open_stats", "Open statistics"), icon: "stats", action: () => openStatsModal() },
          { label: trEx("ctx_open_guide", "Open guide"), icon: "hotkeys", kbd: "F1", action: () => openGuideModal() },
          { sep: true },
          { label: trEx("ctx_refresh_view", "Refresh view"), icon: "refresh", kbd: "F5", action: () => renderAll() }
        ]
      };
    }
    // Zone 5: Settings & toggle cards
    if (el && el.closest("#settingsModal, .st-toggle-card, .hyp-switch-card, .settings-card")) {
      const card = el.closest(".st-toggle-card, .hyp-switch-card, .settings-card") || el;
      const labelTxt = String(card.innerText || card.textContent || "").replace(/\s+/g, " ").trim().slice(0, 160);
      return {
        header: trEx("ctx_zone_settings", "Settings"),
        items: [
          { label: trEx("ctx_copy_text", "Copy text"), icon: "copy", disabled: !labelTxt, action: () => copyToClipboard(labelTxt) },
          { label: trEx("ctx_switch_theme", "Switch theme"), icon: "theme", action: () => cycleMonolithTheme() },
          { label: trEx("ctx_hotkeys", "Hotkeys"), icon: "hotkeys", kbd: "F1", action: () => openGuideModal() },
          { sep: true },
          { label: trEx("ctx_reset_focus", "Clear focus"), icon: "close", kbd: "Esc", action: () => { if (document.activeElement && document.activeElement.blur) document.activeElement.blur(); } }
        ]
      };
    }
    // Zone 6: About & Workspace
    const isAbout = Boolean(el && el.closest("#aboutSysCard, .about-ack-card, .about-hero"));
    const sel = String(window.getSelection ? window.getSelection() : "").trim();
    return {
      header: isAbout ? trEx("ctx_zone_about", "About") : trEx("ctx_zone_workspace", "STORM PRISM"),
      items: [
        { label: trEx("ctx_copy_selection", "Copy selection"), icon: "copy", kbd: "Ctrl+C", disabled: !sel, action: () => copyToClipboard(sel) },
        { label: trEx("ctx_add_torrent", "Add torrent"), icon: "add", action: () => openAddModal("magnet") },
        { label: trEx("ctx_open_settings", "Open settings"), icon: "settings", kbd: "Ctrl+,", action: () => openSettingsModal("appearance") },
        { sep: true },
        { label: trEx("ctx_fullscreen", "Fullscreen"), icon: "fullscreen", kbd: "F11", action: () => toggleWindowFullscreen() },
        { label: trEx("ctx_hotkeys", "Hotkeys"), icon: "hotkeys", kbd: "F1", action: () => openGuideModal() }
      ]
    };
  }

  stormUniversalCtx = StormContextMenu.createContextMenu({
    hostEl: document.body,
    listenTarget: document,
    resolve: resolveDesktopContextMenu,
    onOpen: () => {
      closeContextMenu();
      syncWinMaxSnapRect(true);
    },
    onClose: () => {
      syncWinMaxSnapRect(true);
    }
  });

  window.StormContextMenu = StormContextMenu;
  window.StormMonolith = Object.assign(window.STORM_PRISM || {}, {
    DESIGN_SYSTEM_NAME: "STORM PRISM",
    DESIGN_SYSTEM_VERSION: "5.0.0",
    preset: "STORM PRISM",
    bindStylizedRange: syncRangeFill,
    updateLevelMeter: updateSpeedLedMeter,
    ContextMenu: StormContextMenu
  });
  if (window.STORM_PRISM) {
    if (window.StormModalStack && typeof window.StormModalStack.installGlobalEscapeListener === "function") window.StormModalStack.installGlobalEscapeListener();
    if (window.STORM_PRISM.CrashShield) window.STORM_PRISM.CrashShield.install();
    if (window.STORM_PRISM.EcoPerf) window.STORM_PRISM.EcoPerf.setTier("full");
    if (window.STORM_PRISM.Tooltip) window.STORM_PRISM.Tooltip.bind(document);
    if (window.STORM_PRISM.KeyboardNav) window.STORM_PRISM.KeyboardNav.ensureSkipLink("mainContent");
    if (window.STORM_PRISM.SiteShield && typeof window.STORM_PRISM.SiteShield.init === "function") {
      window.STORM_PRISM.SiteShield.init({ hostEl: document.documentElement, allowAppSave: false });
    }
    if (window.STORM_PRISM.CommandPalette) {
      window.STORM_PRISM.CommandPalette.register(buildPrismPaletteCommands());
    }
    if (window.STORM_PRISM.Skeleton && !appState) {
      const listEl = document.getElementById("torrentList");
      if (listEl && listEl.children.length === 0) {
        const sk = window.STORM_PRISM.Skeleton.create(4);
        sk.className = "storm-skeleton-wrap";
        listEl.appendChild(sk);
      }
    }
  }
  // Wire Law 84 legal footer buttons (Cookies / Privacy / Terms)
  document.addEventListener("click", (ev) => {
    const btn = ev.target && ev.target.closest && ev.target.closest(".storm-legal-footer [data-legal-action]");
    if (!btn) return;
    const action = btn.getAttribute("data-legal-action");
    if (action === "cookies") {
      if (window.StormCookieConsent && typeof window.StormCookieConsent.reopen === "function") {
        window.StormCookieConsent.reopen();
      } else if (window.StormCookieConsent && typeof window.StormCookieConsent.mount === "function") {
        window.StormCookieConsent.mount({ force: true });
      }
    } else if ((action === "privacy" || action === "terms") && window.StormLegalFooter && typeof window.StormLegalFooter.openBuiltInLegalModal === "function") {
      window.StormLegalFooter.openBuiltInLegalModal(document, action);
    }
  });

  let activeReseedHash = null;
  let activeReseedInfo = null;

  function formatTsShort(ts) {
    const n = Number(ts) || 0;
    if (!n) return tr("reseed_never", "не отправлялся");
    try {
      return new Date(n * 1000).toLocaleString();
    } catch (_err) {
      return String(n);
    }
  }

  function renderReseedModalData(info) {
    if (!info) return;
    activeReseedInfo = info;
    const nameEl = document.getElementById("reseedTorrentName");
    const statsEl = document.getElementById("reseedStatsMeta");
    const histEl = document.getElementById("reseedHistoryMeta");
    const emailChips = document.getElementById("reseedEmailChips");
    const urlChips = document.getElementById("reseedUrlChips");
    const toInp = document.getElementById("reseedToInput");
    const subjInp = document.getElementById("reseedSubjectInput");
    const bodyInp = document.getElementById("reseedBodyInput");
    const smtpBtn = document.getElementById("btnReseedSendSmtp");
    const banner = document.getElementById("reseedStatusBanner");

    if (nameEl) nameEl.textContent = info.name || info.hash || "-";
    if (statsEl) {
      const pct = Number(info.progress_pct || 0).toFixed(1);
      statsEl.textContent = `${pct}% | ${formatBytes(info.downloaded_bytes)} / ${formatBytes(info.size_bytes)} | Осталось: ${formatBytes(info.remaining_bytes)} | Сиды: ${info.seeds_connected || 0} (${info.seeds_total || 0}) | Пиры: ${info.peers_connected || 0} (${info.peers_total || 0})`;
    }
    if (histEl) {
      histEl.textContent = `${tr("reseed_last_signal", "Последний сигнал")}: ${formatTsShort(info.last_reseed_signal_ts)} | ${tr("reseed_last_email", "Последнее письмо")}: ${formatTsShort(info.last_reseed_email_ts)}`;
    }
    if (emailChips) {
      const emails = Array.isArray(info.detected_emails) ? info.detected_emails : [];
      if (emails.length === 0) {
        setSafeHtml(emailChips, `<span class="reseed-empty">${escapeHtml(tr("reseed_no_emails", "Email автора в метаданных не найден - введите вручную или используйте ссылку трекера"))}</span>`);
      } else {
        setSafeHtml(emailChips, emails.map((em) => `<button type="button" class="reseed-chip" data-pick-email="${escapeHtml(em)}">${escapeHtml(em)}</button>`).join(""));
      }
    }
    if (urlChips) {
      const urls = Array.isArray(info.detected_urls) ? info.detected_urls : [];
      if (urls.length === 0) {
        setSafeHtml(urlChips, `<span class="reseed-empty">${escapeHtml(tr("reseed_no_urls", "Ссылки на тему/трекер не найдены"))}</span>`);
      } else {
        setSafeHtml(urlChips, urls.map((u) => `<button type="button" class="reseed-chip is-link" data-open-reseed-url="${escapeHtml(u)}">${escapeHtml(u)}</button>`).join(""));
      }
    }
    if (toInp && (!toInp.value || toInp.dataset.forHash !== info.hash)) {
      toInp.value = info.suggested_to || "";
      toInp.dataset.forHash = info.hash || "";
    }
    if (subjInp) subjInp.value = info.subject || "";
    if (bodyInp) bodyInp.value = info.body || "";
    if (smtpBtn) smtpBtn.disabled = false;
    if (banner) {
      banner.textContent = info.smtp_configured ? "" : tr("reseed_smtp_missing_hint", "SMTP не настроен: вы можете подать сигнал трекерам/DHT, открыть почтовый клиент (mailto:) или указать SMTP в Настройках -> Автоматизация.");
      banner.className = "reseed-status-banner";
    }
  }

  function openReseedModal(hash) {
    if (!hash) return;
    activeReseedHash = hash;
    const t = ((appState && appState.torrents) || []).find((x) => x.hash === hash);
    if (t) {
      const pct = formatTorrentPctValue(t);
      renderReseedModalData({
        hash: t.hash,
        name: t.name,
        size_bytes: t.size_bytes,
        downloaded_bytes: t.downloaded_bytes,
        remaining_bytes: t.remaining_bytes ?? Math.max(0, (t.size_bytes || 0) - (t.downloaded_bytes || 0)),
        progress_pct: pct,
        seeds_connected: t.seeds_connected,
        seeds_total: t.seeds_total,
        peers_connected: t.peers_connected,
        peers_total: t.peers_total,
        detected_emails: [],
        detected_urls: [],
        suggested_to: (appState && appState.settings && appState.settings.reseed_default_email) || "",
        subject: `Просьба о сидировании: ${t.name} (${pct.toFixed(1)}%)`,
        body: `Здравствуйте!\n\nРаздача "${t.name}" не может завершиться (${pct.toFixed(1)}%, сидов: ${t.seeds_connected || 0}).\nInfo-hash: ${t.hash}\n${t.magnet_uri ? "Magnet: " + t.magnet_uri + "\n" : ""}\nПожалуйста, вернитесь на сидирование хотя бы на время. Спасибо!`,
        smtp_configured: !!(appState && appState.settings && appState.settings.smtp_host),
        last_reseed_signal_ts: t.last_reseed_signal_ts || 0,
        last_reseed_email_ts: t.last_reseed_email_ts || 0
      });
    }
    openModal("reseedModal");
    const lang = currentLang();
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      sendIpc("reseed_info", { hash, lang });
    } else {
      fetch(`/api/storm/reseed/info/${encodeURIComponent(hash)}?lang=${encodeURIComponent(lang)}`)
        .then((r) => (r.ok ? r.json() : null))
        .then((d) => { if (d && activeReseedHash === hash) renderReseedModalData(d); })
        .catch(() => {});
    }
  }

  function submitReseedAction(mode) {
    if (!activeReseedHash) return;
    const banner = document.getElementById("reseedStatusBanner");
    if (banner) {
      banner.textContent = "Отправка...";
      banner.className = "reseed-status-banner";
    }
    const payload = {
      hash: activeReseedHash,
      mode,
      to: (document.getElementById("reseedToInput")?.value || "").trim(),
      subject: (document.getElementById("reseedSubjectInput")?.value || "").trim(),
      body: document.getElementById("reseedBodyInput")?.value || "",
      force: true,
      lang: currentLang()
    };
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      sendIpc("request_reseed", payload);
    } else {
      fetch("/api/storm/reseed/request", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload)
      })
        .then((r) => r.json())
        .then((d) => window.__stormOnReseedResult && window.__stormOnReseedResult(d))
        .catch((err) => window.__stormOnReseedResult && window.__stormOnReseedResult({ ok: false, error: String(err) }));
    }
  }

  window.__stormOnReseedInfo = (info) => {
    if (info && (!activeReseedHash || info.hash === activeReseedHash)) {
      renderReseedModalData(info);
    }
  };
  window.__stormOnReseedResult = (res) => {
    const banner = document.getElementById("reseedStatusBanner");
    if (!banner) return;
    if (res && res.ok) {
      banner.textContent = res.message || "Готово";
      banner.className = "reseed-status-banner is-ok";
      const histEl = document.getElementById("reseedHistoryMeta");
      if (histEl) {
        histEl.textContent = `${tr("reseed_last_signal", "Последний сигнал")}: ${formatTsShort(res.last_reseed_signal_ts)} | ${tr("reseed_last_email", "Последнее письмо")}: ${formatTsShort(res.last_reseed_email_ts)}`;
      }
    } else {
      banner.textContent = (res && res.error) || "Ошибка отправки";
      banner.className = "reseed-status-banner is-err";
    }
  };
  window.__stormOnSmtpTestResult = (res) => {
    const fb = document.getElementById("smtpTestFeedback");
    if (!fb) return;
    if (res && res.ok) {
      fb.textContent = res.message || "OK";
      fb.className = "reseed-smtp-feedback is-ok";
    } else {
      fb.textContent = (res && res.error) || "Ошибка SMTP";
      fb.className = "reseed-smtp-feedback is-err";
    }
  };

  document.addEventListener("click", (ev) => {
    const emailChip = ev.target && ev.target.closest && ev.target.closest("[data-pick-email]");
    if (emailChip) {
      const toInp = document.getElementById("reseedToInput");
      if (toInp) toInp.value = emailChip.getAttribute("data-pick-email") || "";
      return;
    }
    const urlChip = ev.target && ev.target.closest && ev.target.closest("[data-open-reseed-url]");
    if (urlChip) {
      const url = urlChip.getAttribute("data-open-reseed-url") || "";
      if (url) {
        if (window.ipc && typeof window.ipc.postMessage === "function") sendIpc("open_url", { url });
        else window.open(url, "_blank", "noopener,noreferrer");
      }
      return;
    }
  });
  const btnRsOpenSet = document.getElementById("btnReseedOpenSettings");
  if (btnRsOpenSet) {
    btnRsOpenSet.addEventListener("click", () => {
      openSettingsModal("automation");
      setTimeout(() => {
        const box = document.getElementById("reseedSettingsBox");
        if (box && box.scrollIntoView) box.scrollIntoView({ behavior: "smooth", block: "center" });
      }, 120);
    });
  }
  const btnRsCopy = document.getElementById("btnReseedCopyBody");
  if (btnRsCopy) {
    btnRsCopy.addEventListener("click", () => {
      const txt = document.getElementById("reseedBodyInput")?.value || "";
      copyToClipboard(txt);
      const banner = document.getElementById("reseedStatusBanner");
      if (banner) {
        banner.textContent = tr("reseed_copied", "Текст просьбы скопирован");
        banner.className = "reseed-status-banner is-ok";
      }
    });
  }
  const btnRsMailto = document.getElementById("btnReseedMailto");
  if (btnRsMailto) {
    btnRsMailto.addEventListener("click", () => {
      const to = (document.getElementById("reseedToInput")?.value || "").trim();
      const subj = (document.getElementById("reseedSubjectInput")?.value || "").trim();
      const body = document.getElementById("reseedBodyInput")?.value || "";
      const mailto = `mailto:${encodeURIComponent(to).replace(/%40/g, "@")}?subject=${encodeURIComponent(subj)}&body=${encodeURIComponent(body)}`;
      submitReseedAction("signal");
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        sendIpc("open_url", { url: mailto });
      } else {
        window.location.href = mailto;
      }
    });
  }
  const btnRsSig = document.getElementById("btnReseedTrackerSignal");
  if (btnRsSig) btnRsSig.addEventListener("click", () => submitReseedAction("signal"));
  const btnRsSmtp = document.getElementById("btnReseedSendSmtp");
  if (btnRsSmtp) btnRsSmtp.addEventListener("click", () => submitReseedAction("both"));

  const setLangEl = document.getElementById("setLang");
  if (setLangEl) setLangEl.addEventListener("change", syncDesktopLangFlag);
  applyDesktopPrismIcons(document.body.getAttribute("data-icon-pack"));
  syncDesktopLangFlag();
  syncLiveDualStatus(true);
  renderAboutPrismExtras("3.2.8");

})();
