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
    { id: "prism_crystal_3d", key: "pack_prism_crystal_3d" },
    { id: "isometric_diorama_3d", key: "pack_isometric_diorama_3d" },
    { id: "candy_lacquer_studio", key: "pack_candy_lacquer_studio" },
    { id: "stained_glass_facets", key: "pack_stained_glass_facets" },
    { id: "cyber_hologram_tube", key: "pack_cyber_hologram_tube" },
    { id: "tactile_clay_soft3d", key: "pack_tactile_clay_soft3d" },
    { id: "horology_microgear", key: "pack_horology_microgear" },
    { id: "obsidian_plasma_core", key: "pack_obsidian_plasma_core" }
  ];
  function normalizeMobileIconPack(raw) {
    const v = String(raw || "prism_crystal_3d").trim().toLowerCase();
    return APPROVED_ICON_PACKS.some((p) => p.id === v) ? v : "prism_crystal_3d";
  }
  function renderPrismIcon(key, size, packId) {
    const pk = normalizeMobileIconPack(packId || document.body.getAttribute("data-icon-pack"));
    if (window.STORM_PRISM && window.STORM_PRISM.PrismIcons && typeof window.STORM_PRISM.PrismIcons.render === "function") {
      return window.STORM_PRISM.PrismIcons.render(key, size || 18, pk);
    }
    return "";
  }
  function applyMobilePrismIcons(packId) {
    const pk = normalizeMobileIconPack(packId || document.body.getAttribute("data-icon-pack"));
    const navMap = { torrents: "layers", add: "download", stats: "chart", settings: "settings" };
    document.querySelectorAll(".bottom-nav .nav-btn[data-tab]").forEach((btn) => {
      const k = navMap[btn.getAttribute("data-tab")];
      if (!k) return;
      const oldSvg = btn.querySelector("svg");
      const wrap = document.createElement("span");
      setSafeHtml(wrap, renderPrismIcon(k, 22, pk));
      if (oldSvg && wrap.firstChild) oldSvg.replaceWith(wrap.firstChild);
    });
    const pairMap = [["btn-mode-phone", "remote", 18], ["btn-mode-pc", "cpu", 18], ["btn-alt-speed", "sparkles", 20]];
    pairMap.forEach(([id, key, sz]) => {
      const btn = $(id);
      if (!btn) return;
      const oldSvg = btn.querySelector("svg");
      const w = document.createElement("span");
      setSafeHtml(w, renderPrismIcon(key, sz, pk));
      if (oldSvg && w.firstChild) oldSvg.replaceWith(w.firstChild);
    });
    const aboutHead = document.querySelector(".mobile-about-head");
    if (aboutHead) {
      let badge = aboutHead.querySelector(".storm-ico-prism-badge");
      if (!badge) {
        badge = document.createElement("span");
        badge.className = "storm-ico-prism-badge";
        aboutHead.appendChild(badge);
      }
      setSafeHtml(badge, renderPrismIcon("torrent", 22, pk));
    }
  }
  function syncMobileLangFlag() {
    const sel = $("set-language");
    if (!sel || !window.STORM_PRISM || !window.STORM_PRISM.LanguageFlags) return;
    const host = sel.closest(".field-label") || sel.parentElement;
    if (!host) return;
    let flagEl = host.querySelector(".storm-lang-flag-wrap");
    if (!flagEl) {
      flagEl = document.createElement("span");
      flagEl.className = "storm-lang-flag-wrap";
      const lbl = host.querySelector("span");
      if (lbl) lbl.insertAdjacentElement("afterend", flagEl);
      else host.insertBefore(flagEl, sel);
    }
    setSafeHtml(flagEl, window.STORM_PRISM.LanguageFlags.renderLanguageFlag(sel.value || "auto", 22, 15));
  }

  const MOBILE_I18N = {
    de: {
      login_subtitle: "Fernzugriff", login_mode_pass: "Passwort", login_mode_pin: "Schnell-PIN",
      login_pin_label: "Zugangs-PIN", login_btn: "Anmelden", login_failed: "Ungültige Zugangsdaten",
      logout_btn: "Abmelden", tab_torrents: "Torrents", tab_stats: "Statistik", stat_ram: "Prozess-RAM",
      choose_torrent_file: ".torrent-Datei wählen", clear_file: "Leeren",
      empty_mobile_desc: "Tippen Sie unten auf Hinzufügen für Magnet-Links oder .torrent-Dateien.",
      stream_btn: "Stream", download_btn: "Laden", no_files: "Metadaten werden noch geladen",
      no_trackers: "Keine Tracker", no_peers: "Keine verbundenen Peers", conn_offline: "OFFLINE",
      lifetime_stats_title: "Gesamtstatistik", stat_all_dl: "Gesamt geladen", stat_all_ul: "Gesamt gesendet",
      stat_all_ratio: "Gesamtratio", stat_completed: "Abgeschlossen", stat_peak_dl: "Spitze DL",
      stat_peak_ul: "Spitze UL", state_checking_pct: "Prüfung: {pct}%",
      state_forced_dl: "Erzwungener Download", state_forced_up: "Erzwungenes Seeding"
    },
    en: {
      login_subtitle: "Remote Control Access", login_mode_pass: "Password", login_mode_pin: "Quick PIN",
      login_pin_label: "Access PIN", login_btn: "Sign In", login_failed: "Invalid username, password, or PIN",
      logout_btn: "Sign Out", tab_torrents: "Torrents", tab_stats: "Stats", stat_ram: "Process RAM",
      choose_torrent_file: "Choose .torrent file", clear_file: "Clear",
      empty_mobile_desc: "Tap Add below to paste a magnet link or upload a .torrent file.",
      stream_btn: "Stream", download_btn: "Download", no_files: "Metadata is not resolved yet",
      no_trackers: "No trackers", no_peers: "No connected peers", conn_offline: "OFFLINE",
      lifetime_stats_title: "Lifetime Statistics", stat_all_dl: "All-Time DL", stat_all_ul: "All-Time UL",
      stat_all_ratio: "Overall Ratio", stat_completed: "Completed", stat_peak_dl: "Peak DL",
      stat_peak_ul: "Peak UL", state_checking_pct: "Checking: {pct}%",
      state_forced_dl: "Forced Download", state_forced_up: "Forced Seeding"
    },
    es: {
      login_subtitle: "Control Remoto", login_mode_pass: "Contraseña", login_mode_pin: "PIN rápido",
      login_pin_label: "PIN de acceso", login_btn: "Iniciar sesión", login_failed: "Credenciales incorrectas",
      logout_btn: "Cerrar sesión", tab_torrents: "Torrents", tab_stats: "Estadísticas", stat_ram: "RAM del proceso",
      choose_torrent_file: "Elegir archivo .torrent", clear_file: "Limpiar",
      empty_mobile_desc: "Toca Añadir abajo para pegar un enlace magnet o subir un archivo .torrent.",
      stream_btn: "Reproducir", download_btn: "Descargar", no_files: "Metadatos pendientes",
      no_trackers: "Sin rastreadores", no_peers: "Sin pares conectados", conn_offline: "DESCONECTADO",
      lifetime_stats_title: "Estadísticas totales", stat_all_dl: "Total descargado", stat_all_ul: "Total subido",
      stat_all_ratio: "Ratio global", stat_completed: "Completados", stat_peak_dl: "Pico DL",
      stat_peak_ul: "Pico UL", state_checking_pct: "Comprobando: {pct}%",
      state_forced_dl: "Descarga forzada", state_forced_up: "Siembra forzada"
    },
    fr: {
      login_subtitle: "Contrôle à distance", login_mode_pass: "Mot de passe", login_mode_pin: "Code PIN",
      login_pin_label: "Code PIN", login_btn: "Connexion", login_failed: "Identifiants invalides",
      logout_btn: "Déconnexion", tab_torrents: "Torrents", tab_stats: "Stats", stat_ram: "RAM du processus",
      choose_torrent_file: "Choisir un fichier .torrent", clear_file: "Effacer",
      empty_mobile_desc: "Appuyez sur Ajouter pour coller un lien magnet ou un fichier .torrent.",
      stream_btn: "Lire", download_btn: "Télécharger", no_files: "Métadonnées en attente",
      no_trackers: "Aucun tracker", no_peers: "Aucun pair connecté", conn_offline: "HORS LIGNE",
      lifetime_stats_title: "Statistiques globales", stat_all_dl: "Total téléchargé", stat_all_ul: "Total envoyé",
      stat_all_ratio: "Ratio global", stat_completed: "Terminés", stat_peak_dl: "Pic DL",
      stat_peak_ul: "Pic UL", state_checking_pct: "Vérification : {pct}%",
      state_forced_dl: "Téléchargement forcé", state_forced_up: "Partage forcé"
    },
    it: {
      login_subtitle: "Controllo remoto", login_mode_pass: "Password", login_mode_pin: "PIN rapido",
      login_pin_label: "PIN di accesso", login_btn: "Accedi", login_failed: "Credenziali non valide",
      logout_btn: "Esci", tab_torrents: "Torrent", tab_stats: "Statistiche", stat_ram: "RAM processo",
      choose_torrent_file: "Scegli file .torrent", clear_file: "Pulisci",
      empty_mobile_desc: "Tocca Aggiungi per incollare un link magnet o caricare un file .torrent.",
      stream_btn: "Stream", download_btn: "Scarica", no_files: "Metadati non ancora disponibili",
      no_trackers: "Nessun tracker", no_peers: "Nessun peer connesso", conn_offline: "OFFLINE",
      lifetime_stats_title: "Statistiche totali", stat_all_dl: "Totale scaricato", stat_all_ul: "Totale inviato",
      stat_all_ratio: "Ratio globale", stat_completed: "Completati", stat_peak_dl: "Picco DL",
      stat_peak_ul: "Picco UL", state_checking_pct: "Verifica: {pct}%",
      state_forced_dl: "Download forzato", state_forced_up: "Condivisione forzata"
    },
    "pt-BR": {
      login_subtitle: "Acesso remoto", login_mode_pass: "Senha", login_mode_pin: "PIN rápido",
      login_pin_label: "PIN de acesso", login_btn: "Entrar", login_failed: "Credenciais inválidas",
      logout_btn: "Sair", tab_torrents: "Torrents", tab_stats: "Estatísticas", stat_ram: "RAM do processo",
      choose_torrent_file: "Escolher arquivo .torrent", clear_file: "Limpar",
      empty_mobile_desc: "Toque em Adicionar para colar um link magnet ou enviar um arquivo .torrent.",
      stream_btn: "Assistir", download_btn: "Baixar", no_files: "Metadados ainda não obtidos",
      no_trackers: "Sem rastreadores", no_peers: "Sem pares conectados", conn_offline: "OFFLINE",
      lifetime_stats_title: "Estatísticas totais", stat_all_dl: "Total baixado", stat_all_ul: "Total enviado",
      stat_all_ratio: "Taxa geral", stat_completed: "Concluídos", stat_peak_dl: "Pico DL",
      stat_peak_ul: "Pico UL", state_checking_pct: "Verificando: {pct}%",
      state_forced_dl: "Download forçado", state_forced_up: "Envio forçado"
    },
    vi: {
      login_subtitle: "Điều khiển từ xa", login_mode_pass: "Mật khẩu", login_mode_pin: "PIN nhanh",
      login_pin_label: "Mã PIN", login_btn: "Đăng nhập", login_failed: "Thông tin đăng nhập không hợp lệ",
      logout_btn: "Đăng xuất", tab_torrents: "Torrent", tab_stats: "Thống kê", stat_ram: "RAM tiến trình",
      choose_torrent_file: "Chọn tệp .torrent", clear_file: "Xóa",
      empty_mobile_desc: "Nhấn Thêm bên dưới để dán liên kết magnet hoặc tải tệp .torrent.",
      stream_btn: "Phát", download_btn: "Tải về", no_files: "Chưa có siêu dữ liệu",
      no_trackers: "Không có tracker", no_peers: "Không có peer kết nối", conn_offline: "NGOẠI TUYẾN",
      lifetime_stats_title: "Thống kê toàn thời gian", stat_all_dl: "Tổng tải về", stat_all_ul: "Tổng tải lên",
      stat_all_ratio: "Tỷ lệ chung", stat_completed: "Đã hoàn tất", stat_peak_dl: "Đỉnh DL",
      stat_peak_ul: "Đỉnh UL", state_checking_pct: "Đang kiểm tra: {pct}%",
      state_forced_dl: "Bắt buộc tải về", state_forced_up: "Bắt buộc chia sẻ"
    },
    be: {
      login_subtitle: "Аддаленае кіраванне", login_mode_pass: "Пароль", login_mode_pin: "Хуткі PIN",
      login_pin_label: "PIN-код доступу", login_btn: "Увайсці", login_failed: "Няправільны лагін, пароль або PIN",
      logout_btn: "Выйсці", tab_torrents: "Торэнты", tab_stats: "Статыстыка", stat_ram: "Памяць працэсу",
      choose_torrent_file: "Выбраць .torrent файл", clear_file: "Ачысціць",
      empty_mobile_desc: "Адкрыйце ўкладку Дадаць для Magnet-спасылкі або файла .torrent.",
      stream_btn: "Глядзець", download_btn: "Спампаваць", no_files: "Метададзеныя яшчэ не атрыманы",
      no_trackers: "Трэкеры адсутнічаюць", no_peers: "Няма падключаных піраў", conn_offline: "АФЛАЙН",
      lifetime_stats_title: "Статыстыка за ўвесь час", stat_all_dl: "Усяго загружана", stat_all_ul: "Усяго аддадзена",
      stat_all_ratio: "Агульны рэйтынг", stat_completed: "Завершана", stat_peak_dl: "Пік загрузкі",
      stat_peak_ul: "Пік аддачы", state_checking_pct: "Праверка: {pct}%",
      state_forced_dl: "Прымусовая загрузка", state_forced_up: "Прымусовая раздача"
    },
    ru: {
      login_subtitle: "Удалённое управление", login_mode_pass: "Пароль", login_mode_pin: "Быстрый PIN",
      login_pin_label: "PIN-код доступа", login_btn: "Войти", login_failed: "Неверный логин, пароль или PIN",
      logout_btn: "Выйти", tab_torrents: "Торренты", tab_stats: "Статистика", stat_ram: "Память процесса",
      choose_torrent_file: "Выбрать .torrent файл", clear_file: "Очистить",
      empty_mobile_desc: "Откройте вкладку «Добавить» для Magnet-ссылки или файла .torrent.",
      stream_btn: "Смотреть", download_btn: "Скачать", no_files: "Метаданные ещё не получены",
      no_trackers: "Трекеры отсутствуют", no_peers: "Нет подключённых пиров", conn_offline: "ОФФЛАЙН",
      lifetime_stats_title: "Статистика за всё время", stat_all_dl: "Всего загружено", stat_all_ul: "Всего отдано",
      stat_all_ratio: "Общий рейтинг", stat_completed: "Завершено", stat_peak_dl: "Пик загрузки",
      stat_peak_ul: "Пик отдачи", state_checking_pct: "Проверка: {pct}%",
      state_forced_dl: "Принудительная загрузка", state_forced_up: "Принудительная раздача"
    },
    uk: {
      login_subtitle: "Віддалене керування", login_mode_pass: "Пароль", login_mode_pin: "Швидкий PIN",
      login_pin_label: "PIN-код доступу", login_btn: "Увійти", login_failed: "Невірний логін, пароль або PIN",
      logout_btn: "Вийти", tab_torrents: "Торенти", tab_stats: "Статистика", stat_ram: "Пам'ять процесу",
      choose_torrent_file: "Вибрати .torrent файл", clear_file: "Очистити",
      empty_mobile_desc: "Відкрийте вкладку Додати для Magnet-посилання або файлу .torrent.",
      stream_btn: "Дивитись", download_btn: "Завантажити", no_files: "Метадані ще не отримані",
      no_trackers: "Трекери відсутні", no_peers: "Немає підключених пірів", conn_offline: "ОФЛАЙН",
      lifetime_stats_title: "Статистика за весь час", stat_all_dl: "Всього завантажено", stat_all_ul: "Всього роздано",
      stat_all_ratio: "Загальний рейтинг", stat_completed: "Завершено", stat_peak_dl: "Пік завантаження",
      stat_peak_ul: "Пік віддачі", state_checking_pct: "Перевірка: {pct}%",
      state_forced_dl: "Примусове завантаження", state_forced_up: "Примусова роздача"
    },
    ur: {
      login_subtitle: "ریموٹ کنٹرول", login_mode_pass: "پاس ورڈ", login_mode_pin: "فوری PIN",
      login_pin_label: "رسائی PIN", login_btn: "لاگ ان", login_failed: "غلط صارف نام، پاس ورڈ یا PIN",
      logout_btn: "لاگ آؤٹ", tab_torrents: "ٹورینٹس", tab_stats: "شماریات", stat_ram: "پروسیس RAM",
      choose_torrent_file: ".torrent فائل منتخب کریں", clear_file: "صاف کریں",
      empty_mobile_desc: "magnet لنک یا .torrent فائل شامل کرنے کے لیے نیچے شامل کریں دبائیں۔",
      stream_btn: "چلائیں", download_btn: "ڈاؤن لوڈ", no_files: "میٹا ڈیٹا ابھی دستیاب نہیں",
      no_trackers: "کوئی ٹریکر نہیں", no_peers: "کوئی پیر منسلک نہیں", conn_offline: "آف لائن",
      lifetime_stats_title: "مکمل شماریات", stat_all_dl: "کل ڈاؤن لوڈ", stat_all_ul: "کل اپ لوڈ",
      stat_all_ratio: "مجموعی تناسب", stat_completed: "مکمل", stat_peak_dl: "زیادہ سے زیادہ DL",
      stat_peak_ul: "زیادہ سے زیادہ UL", state_checking_pct: "جانچ: {pct}%",
      state_forced_dl: "جبری ڈاؤن لوڈ", state_forced_up: "جبری سیڈنگ"
    },
    ar: {
      login_subtitle: "التحكم عن بعد", login_mode_pass: "كلمة المرور", login_mode_pin: "رمز PIN سريع",
      login_pin_label: "رمز PIN", login_btn: "تسجيل الدخول", login_failed: "بيانات الدخول غير صحيحة",
      logout_btn: "تسجيل الخروج", tab_torrents: "التورنت", tab_stats: "الإحصائيات", stat_ram: "ذاكرة العملية",
      choose_torrent_file: "اختر ملف .torrent", clear_file: "مسح",
      empty_mobile_desc: "اضغط إضافة أدناه للصق رابط magnet أو رفع ملف .torrent.",
      stream_btn: "تشغيل", download_btn: "تنزيل", no_files: "لم يتم جلب البيانات الوصفية بعد",
      no_trackers: "لا توجد متتبعات", no_peers: "لا يوجد نظراء متصلون", conn_offline: "غير متصل",
      lifetime_stats_title: "إحصائيات شاملة", stat_all_dl: "إجمالي التنزيل", stat_all_ul: "إجمالي الرفع",
      stat_all_ratio: "النسبة الإجمالية", stat_completed: "المكتملة", stat_peak_dl: "ذروة التنزيل",
      stat_peak_ul: "ذروة الرفع", state_checking_pct: "الفحص: {pct}%",
      state_forced_dl: "تنزيل إجباري", state_forced_up: "رفع إجباري"
    },
    hi: {
      login_subtitle: "रिमोट कंट्रोल", login_mode_pass: "पासवर्ड", login_mode_pin: "त्वरित PIN",
      login_pin_label: "पहुँच PIN", login_btn: "साइन इन", login_failed: "अमान्य लॉगिन जानकारी",
      logout_btn: "साइन आउट", tab_torrents: "टोरेंट", tab_stats: "आँकड़े", stat_ram: "प्रोसेस RAM",
      choose_torrent_file: ".torrent फ़ाइल चुनें", clear_file: "साफ़ करें",
      empty_mobile_desc: "Magnet लिंक या .torrent फ़ाइल जोड़ने के लिए नीचे जोड़ें दबाएँ।",
      stream_btn: "स्ट्रीम", download_btn: "डाउनलोड", no_files: "मेटाडेटा अभी उपलब्ध नहीं है",
      no_trackers: "कोई ट्रैकर नहीं", no_peers: "कोई पीयर जुड़ा नहीं", conn_offline: "ऑफ़लाइन",
      lifetime_stats_title: "कुल आँकड़े", stat_all_dl: "कुल डाउनलोड", stat_all_ul: "कुल अपलोड",
      stat_all_ratio: "कुल अनुपात", stat_completed: "पूर्ण", stat_peak_dl: "शीर्ष DL",
      stat_peak_ul: "शीर्ष UL", state_checking_pct: "जाँच: {pct}%",
      state_forced_dl: "अनिवार्य डाउनलोड", state_forced_up: "अनिवार्य सीडिंग"
    },
    bn: {
      login_subtitle: "রিমোট কন্ট্রোল", login_mode_pass: "পাসওয়ার্ড", login_mode_pin: "দ্রুত PIN",
      login_pin_label: "অ্যাক্সেস PIN", login_btn: "সাইন ইন", login_failed: "ভুল লগইন তথ্য",
      logout_btn: "সাইন আউট", tab_torrents: "টরেন্ট", tab_stats: "পরিসংখ্যান", stat_ram: "প্রসেস RAM",
      choose_torrent_file: ".torrent ফাইল নির্বাচন করুন", clear_file: "মুছুন",
      empty_mobile_desc: "Magnet লিংক বা .torrent ফাইল যোগ করতে নিচে যোগ করুন ট্যাপ করুন।",
      stream_btn: "স্ট্রিম", download_btn: "ডাউনলোড", no_files: "মেটাডেটা এখনো পাওয়া যায়নি",
      no_trackers: "কোনো ট্র্যাকার নেই", no_peers: "কোনো পিয়ার সংযুক্ত নেই", conn_offline: "অফলাইন",
      lifetime_stats_title: "মোট পরিসংখ্যান", stat_all_dl: "মোট ডাউনলোড", stat_all_ul: "মোট আপলোড",
      stat_all_ratio: "মোট অনুপাত", stat_completed: "সম্পন্ন", stat_peak_dl: "সর্বোচ্চ DL",
      stat_peak_ul: "সর্বোচ্চ UL", state_checking_pct: "যাচাই: {pct}%",
      state_forced_dl: "বাধ্যতামূলক ডাউনলোড", state_forced_up: "বাধ্যতামূলক সিডিং"
    },
    ja: {
      login_subtitle: "リモートアクセス", login_mode_pass: "パスワード", login_mode_pin: "クイックPIN",
      login_pin_label: "アクセスPIN", login_btn: "ログイン", login_failed: "認証情報が無効です",
      logout_btn: "ログアウト", tab_torrents: "トレント", tab_stats: "統計", stat_ram: "メモリ",
      choose_torrent_file: ".torrent ファイルを選択", clear_file: "クリア",
      empty_mobile_desc: "下の「追加」からMagnetリンクや.torrentファイルを追加できます。",
      stream_btn: "再生", download_btn: "保存", no_files: "メタデータ取得待ち",
      no_trackers: "トラッカーなし", no_peers: "接続ピアなし", conn_offline: "オフライン",
      lifetime_stats_title: "累計統計", stat_all_dl: "総ダウンロード", stat_all_ul: "総アップロード",
      stat_all_ratio: "総比率", stat_completed: "完了", stat_peak_dl: "最大 DL",
      stat_peak_ul: "最大 UL", state_checking_pct: "チェック中: {pct}%",
      state_forced_dl: "強制ダウンロード", state_forced_up: "強制シード"
    },
    zh: {
      login_subtitle: "远程控制访问", login_mode_pass: "密码", login_mode_pin: "快捷PIN",
      login_pin_label: "访问PIN", login_btn: "登录", login_failed: "用户名、密码或PIN错误",
      logout_btn: "退出登录", tab_torrents: "任务", tab_stats: "统计", stat_ram: "进程内存",
      choose_torrent_file: "选择 .torrent 文件", clear_file: "清除",
      empty_mobile_desc: "点击下方“添加”以粘贴磁力链接或上传 .torrent 文件。",
      stream_btn: "播放", download_btn: "下载", no_files: "尚未获取元数据",
      no_trackers: "无 Tracker", no_peers: "无已连接节点", conn_offline: "离线",
      lifetime_stats_title: "历史统计", stat_all_dl: "总下载", stat_all_ul: "总上传",
      stat_all_ratio: "总分享率", stat_completed: "已完成", stat_peak_dl: "峰值 DL",
      stat_peak_ul: "峰值 UL", state_checking_pct: "校验中: {pct}%",
      state_forced_dl: "强制下载", state_forced_up: "强制做种"
    }
  };

  const state = {
    appState: null,
    activeTab: "torrents",
    filter: "all",
    search: "",
    selectedHash: null,
    detailTab: "files",
    detailData: null,
    eventSource: null,
    pollTimer: null,
    detailTimer: null,
    authEnabled: false,
    loginMode: "password",
    pendingFile: null,
    inspectPreview: null,
    addBoolDefaultsApplied: false,
    addCatDefaultApplied: false,
    stormAnimId: null,
    settingsDirty: false,
    mode: "phone",
    isAndroidApp: Boolean(typeof window !== "undefined" && window.StormAndroid),
    remoteProfiles: [],
    activeProfile: null,
    pcModalTab: "lan",
    discoveredPcs: [],
    profilePingStatus: {},
    qrStream: null,
    qrScanRaf: null
  };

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
  function detectOsLangFromState() {
    const osRaw = (state.appState && state.appState.os_language) || (typeof navigator !== "undefined" ? navigator.language : "en") || "en";
    return normalizeLang(osRaw);
  }

  function normalizeLang(l) {
    if (typeof window.STORM_NORMALIZE_LANG === "function") return window.STORM_NORMALIZE_LANG(l);
    return String(l || "").trim() || "en";
  }

  function detectDefaultLang() {
    if (typeof window.STORM_DETECT_OS_LANG === "function") return window.STORM_DETECT_OS_LANG();
    return normalizeLang(navigator.language || "en");
  }

  const $ = (id) => document.getElementById(id);
  const mobileCardRefs = new WeakMap();
  let stormReducedMotionMq = null;
  let stormReducedMotionBound = false;
  let stormDrops = null;

  function tr(key, fallback) {
    const lang = normalizeLang(window.STORM_CURRENT_LANG || detectDefaultLang());
    if (typeof window.STORM_TR === "function") {
      const val = window.STORM_TR(key, lang);
      if (val && val !== key) return val;
    }
    const m = MOBILE_I18N[lang] || MOBILE_I18N.en;
    if (m[key]) return m[key];
    if (MOBILE_I18N.en[key]) return MOBILE_I18N.en[key];
    return fallback !== undefined ? fallback : key;
  }

  function mtr(key) {
    const lang = window.STORM_CURRENT_LANG || "en";
    const m = MOBILE_I18N[lang] || MOBILE_I18N.en;
    return m[key] || MOBILE_I18N.en[key] || key;
  }

  function inferMinervaErrorCode(errorCode, rawText) {
    const explicit = String(errorCode || "").trim().toLowerCase();
    if (explicit) return explicit;
    const raw = String(rawText || "").toLowerCase();
    if (!raw) return "network_error";
    if (raw.includes("10061") || raw.includes("connection refused") || raw.includes("refused")) return "connection_refused";
    if (raw.includes("timed out") || raw.includes("timeout")) return "timeout";
    if (raw.includes("dns") || raw.includes("failed to lookup") || raw.includes("no such host")) return "dns_error";
    if (raw.includes("csrf") || raw.includes("403")) return "csrf_error";
    if (raw.includes("invalid url") || raw.includes("relative url") || raw.includes("parse")) return "invalid_url";
    if (raw.includes("http ") || raw.includes("status ")) return "http_error";
    if (raw.includes("error sending request") || raw.includes("connect") || raw.includes("unreachable") || raw.includes("network")) return "network_error";
    return "network_error";
  }

  function formatMinervaError(errorCode, url, statusCode, rawFallback) {
    const cleanUrl = String(url || state.appState?.minerva?.url || state.appState?.settings?.minerva_url || "http://127.0.0.1:3800").trim();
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
    return tr(i18nKey)
      .replace(/\{url\}/g, cleanUrl)
      .replace(/\{status\}/g, statusStr)
      .replace(/\{code\}/g, statusStr);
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

  function escapeHtml(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function hexToRgb(hex) {
    const clean = String(hex || "#8B5CF6").replace("#", "");
    if (clean.length !== 6) return "139, 92, 246";
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) return "139, 92, 246";
    return `${r}, ${g}, ${b}`;
  }

  function formatBytes(bytes) {
    const n = Number(bytes) || 0;
    if (n < 1024) return `${n} ${tr("unit_bytes")}`;
    const units = ["unit_kb", "unit_mb", "unit_gb", "unit_tb"];
    let val = n;
    let idx = -1;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx += 1;
    }
    return `${val >= 100 ? val.toFixed(0) : val >= 10 ? val.toFixed(1) : val.toFixed(2)} ${tr(units[idx])}`;
  }

  function formatSpeed(bps) {
    return `${formatBytes(bps)}/s`;
  }

  function formatEta(secs) {
    if (secs === null || secs === undefined || secs >= 8640000) return "-";
    const s = Math.max(0, Math.floor(Number(secs)));
    if (s < 60) return `${s}s`;
    const m = Math.floor(s / 60);
    if (m < 60) return `${m}m ${s % 60}s`;
    const h = Math.floor(m / 60);
    if (h < 24) return `${h}h ${m % 60}m`;
    const d = Math.floor(h / 24);
    return `${d}d ${h % 24}h`;
  }

  function showToast(msg, isError = false, opts = null) {
    if (opts && typeof opts.onUndo === "function" && window.STORM_PRISM && window.STORM_PRISM.Toast && typeof window.STORM_PRISM.Toast.show === "function") {
      window.STORM_PRISM.Toast.show(msg, {
        onUndo: opts.onUndo,
        undoLabel: opts.undoLabel || tr("toast_undo", "Undo"),
        durationMs: opts.durationMs || 4200,
      });
      return;
    }
    const box = $("toast-container");
    if (!box) return;
    Array.from(box.children).forEach((child) => {
      if (child.textContent === msg) child.remove();
    });
    while (box.children.length >= 2) {
      box.firstElementChild.remove();
    }
    const el = document.createElement("div");
    el.className = `toast${isError ? " error" : ""}`;
    el.textContent = msg;
    box.appendChild(el);
    setTimeout(() => {
      el.remove();
    }, 2800);
  }

  function applyFont(fontId) {
    const fonts = window.STORM_FONTS || [];
    const norm = normalizeFontId(fontId);
    const entry = fonts.find((f) => f.id === norm) || fonts[0];
    const id = entry ? entry.id : norm;
    const fam = FONT_STACKS[id] || (entry && entry.family) || FONT_STACKS["Century Gothic"];
    document.documentElement.style.setProperty("--font-family", fam);
    renderSettingsPickers();
  }

  function normalizeMobileTheme(raw) {
    if (window.STORM_NORMALIZE_THEME) return window.STORM_NORMALIZE_THEME(raw);
    return String(raw || "day").trim().toLowerCase() || "midnight";
  }

  function mobileThemeCssClass(raw) {
    if (window.STORM_THEME_CSS_CLASS) return window.STORM_THEME_CSS_CLASS(raw);
    return `theme-${normalizeMobileTheme(raw).replace(/_/g, "-")}`;
  }

  function isLightMobileTheme(raw) {
    if (window.STORM_IS_LIGHT_THEME) return window.STORM_IS_LIGHT_THEME(raw);
    return ["day", "dream", "elements", "city"].includes(normalizeMobileTheme(raw));
  }

  let mobileUniversalCtx = null;
  function syncMobRangeFill(el) {
    if (!el || el.type !== "range") return;
    const min = el.min !== "" ? Number(el.min) : 0;
    const max = el.max !== "" ? Number(el.max) : 100;
    const val = el.value !== "" ? Number(el.value) : min;
    const pct = max > min ? Math.max(0, Math.min(100, ((val - min) / (max - min)) * 100)) : 0;
    const pctStr = `${pct.toFixed(2)}%`;
    el.style.setProperty("--range-pct", pctStr);
    el.style.setProperty("--st-pct", pctStr);
  }

  if (window.STORM_PRISM) { window.STORM_PRISM.bindStylizedRange = syncMobRangeFill; }
  window.StormMonolith = Object.assign(window.STORM_PRISM || {}, {
    DESIGN_SYSTEM_NAME: "STORM PRISM",
    DESIGN_SYSTEM_VERSION: "5.0.0",
    preset: "STORM PRISM",
    bindStylizedRange: syncMobRangeFill
  });

  function applyThemeAndAccent(theme, accent, fontId, extraSettings) {
    const body = document.body;
    const t = normalizeMobileTheme(theme || "midnight");
    const s = extraSettings || (state.appState && state.appState.settings) || {};
    const iconPack = normalizeMobileIconPack(s.icon_pack);
    const layoutView = ["flagship", "compact", "minimal", "cybergrid"].includes(s.layout_view)
      ? s.layout_view
      : "flagship";
    const reducedMotion = Boolean(s.reduced_motion);
    const rawGb = Number(s.glass_blur);
    const glassBlur = Math.max(0, Math.min(28, Number.isFinite(rawGb) ? Math.round(rawGb) : 18));
    const glassEnabled = s.glass_enabled !== false;
    const dotGridEnabled = s.dot_grid_enabled !== false;
    body.className = `${mobileThemeCssClass(t)}${reducedMotion ? " reduced-motion" : ""}${!glassEnabled ? " st-no-glass" : ""}${!dotGridEnabled ? " st-no-dots" : ""}`;
    body.setAttribute("data-theme-id", t);
    body.setAttribute("data-icon-pack", iconPack);
    body.setAttribute("data-layout-view", layoutView);

    const acc = accent || "#8B5CF6";
    const accRgb = hexToRgb(acc);
    const isLight = isLightMobileTheme(t);
    const btnGrad = resolveAccentButtonGradient(acc);
    document.documentElement.style.setProperty("--accent", acc);
    document.documentElement.style.setProperty("--accent-rgb", accRgb);
    document.documentElement.style.setProperty("--t-accent", acc);
    document.documentElement.style.setProperty("--t-accent-rgb", accRgb);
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
    metaScheme.setAttribute("content", isLight ? "only light" : "only dark");
    const metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) metaTheme.setAttribute("content", isLight ? "#f8fafd" : "#0b0e14");

    if (fontId) applyFont(fontId);

    // Sync active STORM PRISM theme, accent & language to Android native shell
    try {
      if (window.StormAndroid && typeof window.StormAndroid.syncTheme === "function") {
        const langCode = window.STORM_CURRENT_LANG || (s && s.language) || "en";
        window.StormAndroid.syncTheme(t, acc, String(langCode));
      }
    } catch (err) {
      console.warn("[StormAndroid:syncTheme]", err);
    }

    // DEF-012: zero background canvas shader loops by default
    stopStormCanvas();
    if (window.STORM_PRISM && window.STORM_PRISM.EcoPerf) {
      const effTier = reducedMotion ? "eco" : (glassBlur < 10 ? "balanced" : "full");
      window.STORM_PRISM.EcoPerf.setTier(effTier);
    }
    applyMobilePrismIcons(iconPack);
    renderSettingsPickers();
    renderMobileLivePreview();
    bindMobileLivePreviewHover();
  }

  function applyLanguage(lang) {
    const raw = lang || "auto";
    const norm = String(raw).trim().toLowerCase() === "auto" ? detectOsLangFromState() : normalizeLang(raw);
    window.STORM_CURRENT_LANG = norm;
    document.documentElement.lang = norm;
    document.documentElement.dir = (norm === "ar" || norm === "ur") ? "rtl" : "ltr";

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      if (!el.dataset.i18nFallback) el.dataset.i18nFallback = el.textContent || "";
      el.textContent = tr(el.getAttribute("data-i18n"), el.dataset.i18nFallback);
    });
    document.querySelectorAll("[data-m]").forEach((el) => {
      el.textContent = mtr(el.getAttribute("data-m"));
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      const k = el.getAttribute("data-i18n-title");
      if (k) {
        el.setAttribute("data-storm-tip", tr(k, el.getAttribute("data-storm-tip") || ""));
        el.removeAttribute("title");
      }
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((el) => {
      const k = el.getAttribute("data-i18n-aria");
      if (k) el.setAttribute("aria-label", tr(k, el.getAttribute("aria-label") || ""));
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const k = el.getAttribute("data-i18n-placeholder");
      if (k) el.placeholder = tr(k, el.placeholder || "");
    });
    syncMobileLangFlag();
    const searchEl = $("torrent-search");
    if (searchEl) searchEl.placeholder = tr("search_placeholder");
    const urlsEl = $("add-urls");
    if (urlsEl) urlsEl.placeholder = tr("add_magnet_placeholder");
    const saveEl = $("add-save-path");
    if (saveEl) saveEl.placeholder = tr("add_save_path");
    stormSyncAllSelects();
    updateModeSwitchUi();
    renderDiscoveredPcs();
    renderSavedProfiles();
    updateConnectionBadge(Boolean(state.appState));
    if (state.appState) {
      renderTorrents();
      renderStats(state.appState);
      renderMinervaStatus(state.appState.minerva);
      if (state.selectedHash && state.detailData) renderDetailSheet();
    }
  }

  function updateConnectionBadge(online) {
    const dot = $("conn-dot");
    const lbl = $("conn-label");
    if (dot) dot.classList.toggle("offline", !online);
    if (lbl) lbl.textContent = online ? tr("live_status") : mtr("conn_offline");
  }

  // Storm Canvas animation (for theme-storm)
  function drawMobileStormFrame(canvas, ctx, animate, dtScale) {
    const w = window.innerWidth || 390;
    const h = window.innerHeight || 844;
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    if (!stormDrops) {
      stormDrops = Array.from({ length: 48 }, () => ({
        x: Math.random(),
        y: Math.random(),
        len: 12 + Math.random() * 18,
        spd: 0.008 + Math.random() * 0.012
      }));
    }
    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = "rgba(148, 197, 255, 0.22)";
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    for (const d of stormDrops) {
      const px = d.x * w;
      const py = d.y * h;
      ctx.moveTo(px, py);
      ctx.lineTo(px - 3, py + d.len);
      if (animate) {
        const step = typeof dtScale === "number" && Number.isFinite(dtScale) ? Math.min(2.5, Math.max(0.2, dtScale)) : 1;
        d.y += d.spd * step;
        if (d.y > 1.05) {
          d.y = -0.05;
          d.x = Math.random();
        }
      }
    }
    ctx.stroke();
  }

  function startStormCanvas() {
    const canvas = $("storm-canvas");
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
          if (state.stormAnimId) {
            cancelAnimationFrame(state.stormAnimId);
            state.stormAnimId = null;
          }
          drawMobileStormFrame(canvas, ctx, false);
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
      if (state.stormAnimId) {
        cancelAnimationFrame(state.stormAnimId);
        state.stormAnimId = null;
      }
      drawMobileStormFrame(canvas, ctx, false);
      return;
    }

    if (state.stormAnimId) return;

    let lastTs = 0;
    function frame(ts) {
      if (!document.body.classList.contains("theme-storm")) {
        stopStormCanvas();
        return;
      }
      if (stormReducedMotionMq && stormReducedMotionMq.matches) {
        state.stormAnimId = null;
        drawMobileStormFrame(canvas, ctx, false, 1);
        return;
      }
      if (document.hidden) {
        lastTs = 0;
        state.stormAnimId = requestAnimationFrame(frame);
        return;
      }
      const dtMs = lastTs > 0 ? Math.min(64, Math.max(4, ts - lastTs)) : 16.667;
      lastTs = ts;
      drawMobileStormFrame(canvas, ctx, true, dtMs / 16.667);
      state.stormAnimId = requestAnimationFrame(frame);
    }
    state.stormAnimId = requestAnimationFrame(frame);
  }

  function stopStormCanvas() {
    if (state.stormAnimId) {
      cancelAnimationFrame(state.stormAnimId);
      state.stormAnimId = null;
    }
  }

  // ============================================================================
  // Standalone / Remote PC Mode Routing & Profile Hub
  // ============================================================================

  const PWA_PROFILES_KEY = "storm_remote_profiles_v1";
  const LAST_PROFILE_ID_KEY = "storm_remote_active_profile_v1";

  function isRemotePcMode() {
    return state.mode === "pc" && Boolean(state.activeProfile);
  }

  function resolveApiUrl(url) {
    if (typeof url !== "string") return url;
    if (/^https?:\/\//i.test(url) || url.startsWith("/api/remote/")) return url;
    if (!isRemotePcMode()) return url;
    const p = state.activeProfile;
    const rel = url.startsWith("/") ? url : `/${url}`;
    if (state.isAndroidApp && p.id) {
      return `/api/remote/proxy/${encodeURIComponent(p.id)}${rel}`;
    }
    const base = String(p.url || "").replace(/\/+$/, "");
    return base ? `${base}${rel}` : rel;
  }

  function resolveStreamUrl() {
    if (!isRemotePcMode()) return "/api/storm/stream";
    const p = state.activeProfile;
    if (state.isAndroidApp && p.id) {
      return `/api/remote/stream/${encodeURIComponent(p.id)}`;
    }
    const base = String(p.url || "").replace(/\/+$/, "");
    return base ? `${base}/api/storm/stream` : "/api/storm/stream";
  }

  function readPwaProfiles() {
    try {
      const raw = localStorage.getItem(PWA_PROFILES_KEY);
      const list = raw ? JSON.parse(raw) : [];
      return Array.isArray(list) ? list : [];
    } catch (_) {
      return [];
    }
  }

  function writePwaProfiles(list) {
    try {
      localStorage.setItem(PWA_PROFILES_KEY, JSON.stringify(list || []));
    } catch (err) { console.debug("[STORM]", err); }
  }

  function normalizeProfile(raw) {
    if (!raw || typeof raw !== "object") return null;
    const id = String(raw.id || raw.profile_id || "").trim() || `pc_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;
    const host = raw.lan_ip || raw.host || "";
    const port = raw.web_port || raw.port || 18090;
    const url = String(raw.url || raw.base_url || (host ? `http://${host}:${port}` : "")).replace(/\/+$/, "");
    const name = String(raw.name || raw.host_name || raw.hostname || url || "PC").trim();
    return {
      ...raw,
      id,
      name,
      url
    };
  }

  function updateModeSwitchUi() {
    const bar = $("mode-switch-bar");
    const btnPhone = $("btn-mode-phone");
    const btnPc = $("btn-mode-pc");
    const hintEl = $("mode-local-hint");
    const banner = $("pc-active-banner");
    const nameEl = $("pc-active-name");
    const isPc = isRemotePcMode();
    if (bar) bar.classList.toggle("is-pc", isPc);
    if (btnPhone) {
      btnPhone.classList.toggle("active", !isPc);
      btnPhone.setAttribute("aria-selected", String(!isPc));
    }
    if (btnPc) {
      btnPc.classList.toggle("active", isPc);
      btnPc.setAttribute("aria-selected", String(isPc));
    }
    if (hintEl) hintEl.classList.toggle("hidden", isPc);
    if (banner) banner.classList.toggle("hidden", !isPc);
    if (nameEl && isPc && state.activeProfile) {
      nameEl.textContent = state.activeProfile.name || state.activeProfile.host_name || state.activeProfile.url || "PC";
    }
  }

  async function loadRemoteProfiles() {
    if (state.isAndroidApp) {
      try {
        const res = await fetch("/api/remote/profiles", { credentials: "same-origin" });
        if (res.ok) {
          const data = await res.json();
          const rawList = Array.isArray(data) ? data : (data.profiles || []);
          state.remoteProfiles = rawList.map(normalizeProfile).filter(Boolean);
          const activeId = (data && (data.active_profile_id || data.active_id)) || state.activeProfile?.id || "";
          if (activeId) {
            const found = state.remoteProfiles.find((p) => p.id === activeId);
            if (found) state.activeProfile = found;
          }
          renderSavedProfiles();
          return state.remoteProfiles;
        }
      } catch (err) { console.debug("[STORM]", err); }
    }
    state.remoteProfiles = readPwaProfiles().map(normalizeProfile).filter(Boolean);
    if (state.activeProfile) {
      const match = state.remoteProfiles.find((p) => p.id === state.activeProfile.id);
      if (match) state.activeProfile = match;
    }
    renderSavedProfiles();
    return state.remoteProfiles;
  }

  async function activateMode(mode, profileOverride) {
    if (mode === "phone") {
      state.mode = "phone";
      closeDetailSheet();
      stopStreams();
      state.appState = null;
      state.settingsDirty = false;
      state.addCatDefaultApplied = false;
      showLoginOverlay(false);
      updateConnectionBadge(false);
      updateModeSwitchUi();
      const ok = await fetchFullState();
      if (ok) connectSse();
      return;
    }

    const targetProfile = profileOverride || state.activeProfile;
    if (!targetProfile) {
      updateModeSwitchUi();
      openPcConnectModal("lan");
      return;
    }

    state.activeProfile = targetProfile;
    state.mode = "pc";
    try {
      localStorage.setItem(LAST_PROFILE_ID_KEY, targetProfile.id);
    } catch (err) { console.debug("[STORM]", err); }
    closeDetailSheet();
    stopStreams();
    state.appState = null;
    state.settingsDirty = false;
    state.addCatDefaultApplied = false;
    showLoginOverlay(false);
    updateConnectionBadge(false);
    updateModeSwitchUi();
    const ok = await fetchFullState();
    if (ok) connectSse();
  }

  function showPcConnectError(msg) {
    const el = $("pc-connect-error");
    if (!el) return;
    if (!msg) {
      el.textContent = "";
      el.classList.add("hidden");
      return;
    }
    el.textContent = msg;
    el.classList.remove("hidden");
  }

  function switchPcTab(tab) {
    state.pcModalTab = tab;
    if (tab !== "qr") stopQrCamera();
    document.querySelectorAll(".pc-tab").forEach((b) => {
      const active = b.getAttribute("data-pctab") === tab;
      b.classList.toggle("active", active);
      b.setAttribute("aria-selected", String(active));
    });
    document.querySelectorAll(".pc-pane").forEach((p) => {
      p.classList.toggle("active", p.id === `pc-pane-${tab}`);
    });
    showPcConnectError("");
  }

  function openPcConnectModal(initialTab = "lan") {
    const modal = $("pcConnectModal");
    if (!modal) return;
    showPcConnectError("");
    modal.classList.remove("hidden");
    if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
      window.StormModalStack.push("pcConnectModal", () => closePcConnectModal());
    }
    switchPcTab(initialTab);
    loadRemoteProfiles();
    if (initialTab === "lan") {
      scanLanPcs();
    }
  }

  function closePcConnectModal() {
    stopQrCamera();
    const modal = $("pcConnectModal");
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove("pcConnectModal");
    }
    if (modal) modal.classList.add("hidden");
  }

  function renderDiscoveredPcs() {
    const listEl = $("pc-lan-list");
    if (!listEl) return;
    const pcs = state.discoveredPcs || [];
    if (pcs.length === 0) {
      setSafeHtml(listEl, "");
      return;
    }
    setSafeHtml(listEl, pcs.map((pc, idx) => {
      const hostName = pc.host_name || pc.name || pc.hostname || pc.lan_ip || "PC";
      const ip = pc.lan_ip || pc.ip || "";
      const port = pc.web_port || pc.port || 18090;
      const addr = ip ? `${ip}:${port}` : (pc.url || "");
      const ver = pc.version ? String(pc.version).replace(/^[vV]/, "") : "";
      const tsList = Array.isArray(pc.tailscale_ips) ? pc.tailscale_ips : (pc.tailscale_ip ? [pc.tailscale_ip] : []);
      const tags = [];
      if (ver) tags.push(`<span class="pc-tag mono">${escapeHtml(ver)}</span>`);
      for (const tip of tsList) {
        if (tip) tags.push(`<span class="pc-tag mono">VPN ${escapeHtml(tip)}</span>`);
      }
      if (pc.auth_required) {
        tags.push(`<span class="pc-tag">${escapeHtml(tr("pc_auth_code"))}</span>`);
      }
      return `
        <div class="pc-item-card" data-lan-idx="${idx}">
          <div class="pc-item-top">
            <div class="pc-item-meta">
              <div class="pc-item-name">${escapeHtml(hostName)}</div>
              <div class="pc-item-sub mono">${escapeHtml(addr)}</div>
              ${tags.length ? `<div class="pc-item-tags">${tags.join("")}</div>` : ""}
            </div>
            <button type="button" class="btn-3d btn-primary btn-sm js-lan-connect" data-lan-idx="${idx}">${escapeHtml(tr("pc_connect_btn"))}</button>
          </div>
          <div class="pc-inline-pin-row hidden" data-lan-pin-row="${idx}">
            <input type="text" inputmode="numeric" class="storm-input mono js-lan-pin-input" placeholder="${escapeHtml(tr("pc_code_label"))}" />
            <button type="button" class="btn-3d btn-emerald btn-sm js-lan-pin-submit" data-lan-idx="${idx}">${escapeHtml(tr("pc_connect_btn"))}</button>
          </div>
        </div>`;
    }).join(""));
  }

  async function scanLanPcs() {
    const statusEl = $("pc-lan-status");
    if (statusEl) {
      statusEl.textContent = tr("pc_lan_scanning");
      statusEl.classList.remove("hidden");
    }
    state.discoveredPcs = [];
    renderDiscoveredPcs();
    try {
      const res = await fetch("/api/remote/discover", { credentials: "same-origin" });
      if (!res.ok) {
        if (statusEl) {
          statusEl.textContent = tr("pc_lan_empty");
          statusEl.classList.remove("hidden");
        }
        return;
      }
      const data = await res.json();
      const items = Array.isArray(data)
        ? data
        : (data.hosts || data.peers || data.devices || data.pcs || data.results || []);
      state.discoveredPcs = items;
      if (items.length > 0) {
        const first = items[0];
        const firstIp = first.lan_ip || first.ip || "";
        const firstPort = first.web_port || first.port || 18090;
        const firstUrl = first.url || (firstIp ? `http://${firstIp}:${firstPort}` : "");
        const codeUrlInp = $("pc-code-url");
        if (codeUrlInp && !codeUrlInp.value.trim() && firstUrl) {
          codeUrlInp.value = firstUrl;
        }
        if (statusEl) statusEl.classList.add("hidden");
      } else if (statusEl) {
        statusEl.textContent = tr("pc_lan_empty");
        statusEl.classList.remove("hidden");
      }
      renderDiscoveredPcs();
    } catch (_) {
      if (statusEl) {
        statusEl.textContent = tr("pc_lan_empty");
        statusEl.classList.remove("hidden");
      }
    }
  }

  function renderSavedProfiles() {
    const listEl = $("pc-saved-list");
    const emptyEl = $("pc-saved-empty");
    if (!listEl || !emptyEl) return;
    const list = state.remoteProfiles || [];
    if (list.length === 0) {
      setSafeHtml(listEl, "");
      emptyEl.classList.remove("hidden");
      return;
    }
    emptyEl.classList.add("hidden");
    setSafeHtml(listEl, list.map((p) => {
      const isActive = state.activeProfile && state.activeProfile.id === p.id && state.mode === "pc";
      const ping = state.profilePingStatus[p.id];
      const badge = ping === "ok"
        ? `<span class="pc-tag ok">${escapeHtml(tr("pc_test_ok"))}</span>`
        : ping === "fail"
          ? `<span class="pc-tag fail">${escapeHtml(tr("pc_test_fail"))}</span>`
          : "";
      return `
        <div class="pc-item-card${isActive ? " is-active" : ""}" data-profile-id="${escapeHtml(p.id)}">
          <div class="pc-item-top">
            <div class="pc-item-meta">
              <div class="pc-item-name">${escapeHtml(p.name || "PC")}</div>
              <div class="pc-item-sub mono">${escapeHtml(p.url || "")}</div>
              ${badge ? `<div class="pc-item-tags">${badge}</div>` : ""}
            </div>
          </div>
          <div class="pc-item-actions">
            <button type="button" class="btn-3d btn-primary btn-sm js-profile-connect" data-id="${escapeHtml(p.id)}">${escapeHtml(tr("pc_connect_btn"))}</button>
            <button type="button" class="btn-3d btn-ghost btn-sm js-profile-ping" data-id="${escapeHtml(p.id)}">${escapeHtml(tr("webSeedTest", "Test"))}</button>
            <button type="button" class="btn-3d btn-danger btn-sm js-profile-delete" data-id="${escapeHtml(p.id)}">${escapeHtml(tr("btn_delete", "Delete"))}</button>
          </div>
        </div>`;
    }).join(""));
  }

  function parseQrPayload(raw) {
    const txt = String(raw || "").trim();
    const out = { qr_text: txt, url: "", code: "", pin: "", token: "", name: "" };
    if (!txt) return out;
    try {
      const normalized = txt.replace(/^stormtorrent:\/\/pair/i, "https://stormtorrent.pair/pair");
      const u = new URL(normalized);
      const q = u.searchParams;
      const hashStr = u.hash ? u.hash.slice(1) : "";
      const h = new URLSearchParams(hashStr);
      out.code = q.get("code") || h.get("code") || q.get("pair") || h.get("pair") || "";
      out.pin = q.get("pin") || h.get("pin") || out.code;
      out.token = q.get("token") || h.get("token") || "";
      out.name = q.get("name") || h.get("name") || "";
      const explicitUrl = q.get("url") || h.get("url") || q.get("endpoint") || "";
      if (explicitUrl) {
        out.url = explicitUrl;
      } else if (/^https?:/i.test(txt)) {
        out.url = `${u.protocol}//${u.host}`;
      } else {
        const host = q.get("host") || q.get("ip") || "";
        const port = q.get("port") || "18090";
        if (host) out.url = `http://${host}:${port}`;
      }
    } catch (_) {
      if (/^https?:\/\//i.test(txt)) out.url = txt;
    }
    return out;
  }

  async function submitRemoteConnect(payload) {
    showPcConnectError("");
    if (state.isAndroidApp) {
      try {
        const res = await fetch("/api/remote/connect", {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload)
        });
        const data = await res.json().catch(() => ({}));
        if (!res.ok || data.error) {
          showPcConnectError(data.error || tr("pc_test_fail"));
          return null;
        }
        const prof = normalizeProfile(data.profile || data);
        if (prof) {
          await loadRemoteProfiles();
          const saved = state.remoteProfiles.find((x) => x.id === prof.id) || prof;
          closePcConnectModal();
          await activateMode("pc", saved);
          showToast(tr("pc_test_ok"));
          return saved;
        }
      } catch (_) {
        showPcConnectError(tr("pc_test_fail"));
        return null;
      }
    }

    // Standalone Web PWA fallback (exchange pairing code via /api/storm/pair/redeem when provided)
    const parsedUrl = String(payload.url || payload.address || "").trim().replace(/\/+$/, "");
    if (!parsedUrl) {
      showPcConnectError(tr("pc_test_fail"));
      return null;
    }
    let resolvedToken = payload.token || "";
    let resolvedMode = payload.auth_mode || (payload.code || payload.pin ? "code" : "none");
    let resolvedName = payload.name || payload.host_name || parsedUrl;
    if (!resolvedToken && (payload.code || payload.pin)) {
      try {
        const rRes = await fetch(`${parsedUrl}/api/storm/pair/redeem`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            code: String(payload.code || payload.pin || "").trim(),
            device_name: "Web Browser PWA"
          })
        });
        if (rRes.ok) {
          const rData = await rRes.json();
          if (rData && rData.token) {
            resolvedToken = rData.token;
            resolvedMode = "token";
            if (!payload.name && rData.host_name) resolvedName = rData.host_name;
          }
        }
      } catch (err) { console.debug("[STORM]", err); }
    }
    const prof = normalizeProfile({
      id: `pwa_${Date.now()}`,
      name: resolvedName,
      url: parsedUrl,
      auth_mode: resolvedMode,
      token: resolvedToken || payload.code || payload.pin || ""
    });
    const list = readPwaProfiles().filter((x) => x.url !== prof.url);
    list.unshift(prof);
    writePwaProfiles(list);
    state.remoteProfiles = list;
    renderSavedProfiles();
    closePcConnectModal();
    await activateMode("pc", prof);
    return prof;
  }

  async function pingRemoteProfile(id) {
    const prof = state.remoteProfiles.find((x) => x.id === id);
    if (!prof) return;
    state.profilePingStatus[id] = "pending";
    let ok = false;
    try {
      if (state.isAndroidApp) {
        let res = await fetch(`/api/remote/profiles/${encodeURIComponent(id)}/test`, {
          method: "POST",
          credentials: "same-origin"
        });
        if (res.status === 404 || res.status === 405) {
          res = await fetch(`/api/remote/proxy/${encodeURIComponent(id)}/api/storm/info`, {
            credentials: "same-origin"
          });
        }
        ok = res.ok;
      } else if (prof.url) {
        const headers = prof.token ? { Authorization: `Bearer ${prof.token}` } : {};
        const res = await fetch(`${prof.url}/api/storm/info`, { headers });
        ok = res.ok;
      }
    } catch (_) {
      ok = false;
    }
    state.profilePingStatus[id] = ok ? "ok" : "fail";
    renderSavedProfiles();
    showToast(ok ? tr("pc_test_ok") : tr("pc_test_fail"), !ok);
  }

  async function deleteRemoteProfile(id) {
    if (state.isAndroidApp) {
      await fetch(`/api/remote/profiles/${encodeURIComponent(id)}`, {
        method: "DELETE",
        credentials: "same-origin"
      }).catch(() => {});
    } else {
      const next = readPwaProfiles().filter((p) => p.id !== id);
      writePwaProfiles(next);
    }
    delete state.profilePingStatus[id];
    const wasActive = state.activeProfile && state.activeProfile.id === id;
    if (wasActive) state.activeProfile = null;
    await loadRemoteProfiles();
    if (wasActive) {
      await activateMode("phone");
    }
  }

  function stopQrCamera() {
    if (state.qrScanRaf) {
      cancelAnimationFrame(state.qrScanRaf);
      state.qrScanRaf = null;
    }
    if (state.qrStream) {
      try {
        state.qrStream.getTracks().forEach((t) => t.stop());
      } catch (err) { console.debug("[STORM]", err); }
      state.qrStream = null;
    }
    const video = $("pc-qr-video");
    if (video) video.srcObject = null;
    const box = $("pc-qr-cam-box");
    if (box) box.classList.add("hidden");
  }

  async function startBrowserQrCamera() {
    if (window.StormAndroid && typeof window.StormAndroid.scanQr === "function") {
      window.StormAndroid.scanQr();
      return;
    }
    if (!navigator.mediaDevices || typeof navigator.mediaDevices.getUserMedia !== "function") {
      showPcConnectError(tr("pc_test_fail"));
      return;
    }
    try {
      stopQrCamera();
      const stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" } });
      state.qrStream = stream;
      const box = $("pc-qr-cam-box");
      const video = $("pc-qr-video");
      if (box) box.classList.remove("hidden");
      if (video) {
        video.srcObject = stream;
        await video.play().catch(() => {});
      }
      if (typeof window.BarcodeDetector === "function") {
        const detector = new window.BarcodeDetector({ formats: ["qr_code"] });
        const scanFrame = async () => {
          if (!state.qrStream || !video) return;
          try {
            if (video.readyState >= 2) {
              const codes = await detector.detect(video);
              if (codes && codes.length > 0 && codes[0].rawValue) {
                stopQrCamera();
                if (typeof window.__stormOnQrScanned === "function") {
                  window.__stormOnQrScanned(codes[0].rawValue);
                }
                return;
              }
            }
          } catch (err) { console.debug("[STORM]", err); }
          state.qrScanRaf = requestAnimationFrame(scanFrame);
        };
        state.qrScanRaf = requestAnimationFrame(scanFrame);
      }
    } catch (_) {
      stopQrCamera();
      showPcConnectError(tr("pc_test_fail"));
    }
  }

  async function handleQrGalleryPick() {
    if (window.StormAndroid && typeof window.StormAndroid.pickQrImage === "function") {
      window.StormAndroid.pickQrImage();
      return;
    }
    const inp = $("pc-qr-file-input");
    if (inp) inp.click();
  }

  window.__stormOnQrScanned = (text) => {
    const raw = String(text || "").trim();
    if (!raw) return;
    const modal = $("pcConnectModal");
    if (modal && modal.classList.contains("hidden")) {
      openPcConnectModal("qr");
    } else {
      switchPcTab("qr");
    }
    const inp = $("pc-qr-paste");
    if (inp) inp.value = raw;
    const parsed = parseQrPayload(raw);
    submitRemoteConnect({ method: "qr", ...parsed });
  };

  function openExitConfirmModal() {
    const modal = $("exitConfirmModal");
    if (modal) {
      modal.classList.remove("hidden");
      if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
        window.StormModalStack.push("exitConfirmModal", () => closeExitConfirmModal());
      }
    }
  }

  function closeExitConfirmModal() {
    const modal = $("exitConfirmModal");
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove("exitConfirmModal");
    }
    if (modal) modal.classList.add("hidden");
  }

  window.__stormAndroidExitConfirm = () => {
    openExitConfirmModal();
  };

  let mobileDrawerOpen = false;
  function setMobileDrawerOpen(open) {
    mobileDrawerOpen = !!open;
    document.body.classList.toggle("mobile-drawer-open", mobileDrawerOpen);
  }
  const mobileScrim = document.getElementById("sidebarScrim");
  if (mobileScrim) {
    mobileScrim.addEventListener("click", () => setMobileDrawerOpen(false));
  }
  window.__stormSafeInsets = (t, b, l, r) => {
    const rootStyle = document.documentElement.style;
    rootStyle.setProperty("--android-inset-top", `${Math.max(0, Number(t) || 0)}px`);
    rootStyle.setProperty("--android-inset-bottom", `${Math.max(0, Number(b) || 0)}px`);
    rootStyle.setProperty("--android-inset-left", `${Math.max(0, Number(l) || 0)}px`);
    rootStyle.setProperty("--android-inset-right", `${Math.max(0, Number(r) || 0)}px`);
  };
  window.__stormExternalUri = (uri) => {
    if (uri && typeof fetchFullState === "function") {
      fetchFullState();
    }
  };
  window.__stormOnBack = () => {
    if (mobileDrawerOpen) {
      setMobileDrawerOpen(false);
      return true;
    }
    return typeof window.__stormMobileBack === "function" ? window.__stormMobileBack() : false;
  };
  window.__stormMobileBack = () => {
    if (mobileUniversalCtx && mobileUniversalCtx.isOpen()) {
      mobileUniversalCtx.close();
      return true;
    }
    const sp = document.getElementById("stormSelectPortal");
    if (sp) {
      stormCloseSelectMenu();
      return true;
    }
    const exitMod = $("exitConfirmModal");
    if (exitMod && !exitMod.classList.contains("hidden")) {
      closeExitConfirmModal();
      return true;
    }
    const pcMod = $("pcConnectModal");
    if (pcMod && !pcMod.classList.contains("hidden")) {
      closePcConnectModal();
      return true;
    }
    const detBd = $("detail-backdrop");
    if (detBd && !detBd.classList.contains("hidden")) {
      closeDetailSheet();
      return true;
    }
    const loginOv = $("login-overlay");
    if (loginOv && !loginOv.classList.contains("hidden")) {
      showLoginOverlay(false);
      return true;
    }
    return false;
  };

  // ============================================================================
  // Auth & Connection Lifecycle
  // ============================================================================

  function showLoginOverlay(show) {
    $("login-overlay").classList.toggle("hidden", !show);
    if (show) {
      stopStreams();
      updateConnectionBadge(false);
    }
  }

  async function apiFetch(url, opts = {}) {
    const targetUrl = resolveApiUrl(url);
    const headers = new Headers(opts.headers || {});
    const crossOriginPwa = !state.isAndroidApp && isRemotePcMode() && /^https?:\/\//i.test(targetUrl);
    if (crossOriginPwa && state.activeProfile?.token && !headers.has("Authorization")) {
      headers.set("Authorization", `Bearer ${state.activeProfile.token}`);
    }
    const res = await fetch(targetUrl, {
      credentials: crossOriginPwa ? "omit" : "same-origin",
      ...opts,
      headers
    });
    if (res.status === 403) {
      state.authEnabled = true;
      $("btn-logout").classList.remove("hidden");
      showLoginOverlay(true);
      throw new Error("AUTH_REQUIRED");
    }
    return res;
  }

  async function bootstrap() {
    initStaticPickers();
    bindEvents();
    applyLanguage(detectDefaultLang());

    if (!state.isAndroidApp) {
      try {
        const probeRes = await fetch("/api/remote/profiles", { credentials: "same-origin" });
        if (probeRes.ok) {
          state.isAndroidApp = true;
          const data = await probeRes.json().catch(() => null);
          const rawList = Array.isArray(data) ? data : (data?.profiles || []);
          state.remoteProfiles = rawList.map(normalizeProfile).filter(Boolean);
          renderSavedProfiles();
        }
      } catch (err) { console.debug("[STORM]", err); }
    } else {
      loadRemoteProfiles();
    }

    updateModeSwitchUi();

    // Extract & immediately scrub #pin=... or #pair=... from URL hash so credentials never remain in URL/logs
    let hashPin = "";
    let hashPair = "";
    try {
      const rawHash = window.location.hash || "";
      if (rawHash) {
        const hashParams = new URLSearchParams(rawHash.startsWith("#") ? rawHash.slice(1) : rawHash);
        const pinParam = hashParams.get("pin");
        const pairParam = hashParams.get("pair");
        if (pinParam || pairParam) {
          if (pinParam) hashPin = pinParam.trim();
          if (pairParam) hashPair = pairParam.trim();
          if (window.history && typeof window.history.replaceState === "function") {
            window.history.replaceState(null, "", window.location.pathname + window.location.search);
          } else {
            window.location.hash = "";
          }
        }
      }
    } catch (err) { console.debug("[STORM]", err); }

    let hashAuthOk = false;
    if (hashPair) {
      try {
        const redeemRes = await fetch("/api/storm/pair/redeem", {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ code: hashPair, device_name: "Web Browser PWA" })
        });
        if (redeemRes.ok) {
          const redeemed = await redeemRes.json();
          if (redeemed && redeemed.token) {
            const selfUrl = window.location.origin;
            const prof = normalizeProfile({
              id: redeemed.device_id || `pwa_${Date.now()}`,
              name: redeemed.host_name || "STORM TORRENT PC",
              url: selfUrl,
              auth_mode: "token",
              token: redeemed.token
            });
            const list = readPwaProfiles().filter((x) => x.url !== prof.url);
            list.unshift(prof);
            writePwaProfiles(list);
            state.remoteProfiles = list;
            state.activeProfile = prof;
            hashAuthOk = true;
            showLoginOverlay(false);
          }
        }
      } catch (err) { console.debug("[STORM]", err); }
    }
    if (!hashAuthOk && hashPin) {
      try {
        const params = new URLSearchParams();
        params.set("pin", hashPin);
        const loginRes = await fetch("/api/v2/auth/login", {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/x-www-form-urlencoded" },
          body: params.toString()
        });
        const txt = (await loginRes.text()).trim();
        if (loginRes.ok && txt === "Ok.") {
          hashAuthOk = true;
          state.authEnabled = true;
          $("btn-logout").classList.remove("hidden");
          showLoginOverlay(false);
        }
      } catch (err) { console.debug("[STORM]", err); }
    }

    try {
      const infoRes = await fetch(resolveApiUrl("/api/storm/info"), { credentials: "same-origin" });
      if (infoRes.ok) {
        const info = await infoRes.json();
        document.title = "STORM TORRENT";
        if (info.version) {
          const cleanVer = String(info.version).replace(/^[vV]/, "");
          const hdrVer = $("header-ver");
          if (hdrVer) hdrVer.textContent = cleanVer;
          const lgnVer = $("login-version");
          if (lgnVer) lgnVer.textContent = cleanVer;
          const setVer = $("settings-version");
          if (setVer) setVer.textContent = cleanVer;
        }
        if (info.auth_required && !hashAuthOk) {
          state.authEnabled = true;
          $("btn-logout").classList.remove("hidden");
          showLoginOverlay(true);
          return;
        }
      }
    } catch (_) {
      // Proceed to state fetch
    }

    const ok = await fetchFullState();
    if (ok) {
      connectSse();
    }
  }

  async function fetchFullState() {
    try {
      const res = await apiFetch("/api/storm/state");
      if (!res.ok) return false;
      const data = await res.json();
      onStateUpdate(data);
      return true;
    } catch (e) {
      if (e.message !== "AUTH_REQUIRED") {
        updateConnectionBadge(false);
      }
      return false;
    }
  }

  function connectSse() {
    stopStreams();
    if (typeof EventSource === "undefined" || (!state.isAndroidApp && isRemotePcMode() && state.activeProfile?.token)) {
      startPollingFallback();
      return;
    }

    const es = new EventSource(resolveStreamUrl());
    state.eventSource = es;

    es.onopen = () => {
      updateConnectionBadge(true);
      if (state.pollTimer) {
        clearInterval(state.pollTimer);
        state.pollTimer = null;
      }
    };

    es.onmessage = (ev) => {
      try {
        const data = JSON.parse(ev.data);
        if (data && data.event === "action" && window.StormAndroid && typeof window.StormAndroid.onAction === "function") {
          window.StormAndroid.onAction(String(data.action || ""));
          return;
        }
        state._pendingSseData = data;
        if (!state._sseRaf) {
          state._sseRaf = requestAnimationFrame(() => {
            state._sseRaf = 0;
            const pending = state._pendingSseData;
            state._pendingSseData = null;
            if (pending) onStateUpdate(pending);
          });
        }
      } catch (err) { console.debug("[STORM:sse]", err); }
    };

    es.onerror = () => {
      updateConnectionBadge(false);
      es.close();
      state.eventSource = null;
      startPollingFallback();
    };
  }

  function startPollingFallback() {
    if (state.pollTimer) return;
    let ticks = 0;
    state.pollTimer = setInterval(async () => {
      ticks += 1;
      const ok = await fetchFullState();
      if (ok && ticks % 5 === 0 && typeof EventSource !== "undefined") {
        connectSse();
      }
    }, 2000);
  }

  function stopStreams() {
    if (state.eventSource) {
      state.eventSource.close();
      state.eventSource = null;
    }
    if (state.pollTimer) {
      clearInterval(state.pollTimer);
      state.pollTimer = null;
    }
  }

  function onStateUpdate(data) {
    const prevSettings = state.appState?.settings;
    state.appState = data;
    updateConnectionBadge(true);
    if (state.isAndroidApp && window.StormAndroid && typeof window.StormAndroid.setForegroundActive === "function") {
      const torrents = Array.isArray(data.torrents) ? data.torrents : [];
      const activeCount = torrents.filter((t) => t.state === "downloading" || t.state === "metadata" || (t.dl_speed_bps || 0) > 0 || (t.up_speed_bps || 0) > 0).length;
      const key = `${activeCount > 0}|${activeCount}`;
      if (state._lastFgKey !== key) {
        state._lastFgKey = key;
        const summary = activeCount > 0 ? `${activeCount} active - ${formatSpeed(data.total_dl_bps || 0)} / ${formatSpeed(data.total_up_bps || 0)}` : "";
        try { window.StormAndroid.setForegroundActive(activeCount > 0, summary); } catch (err) { console.debug("[STORM]", err); }
      }
    }

    if (data.settings) {
      const themeChanged = !prevSettings || prevSettings.theme !== data.settings.theme;
      const accentChanged = !prevSettings || prevSettings.accent !== data.settings.accent;
      const fontChanged = !prevSettings || prevSettings.font !== data.settings.font;
      const langChanged = !prevSettings || prevSettings.language !== data.settings.language;
      const monolithChanged = !prevSettings
        || prevSettings.icon_pack !== data.settings.icon_pack
        || prevSettings.layout_view !== data.settings.layout_view
        || prevSettings.reduced_motion !== data.settings.reduced_motion
        || prevSettings.glass_blur !== data.settings.glass_blur
        || prevSettings.glass_enabled !== data.settings.glass_enabled
        || prevSettings.dot_grid_enabled !== data.settings.dot_grid_enabled;

      if (themeChanged || accentChanged || fontChanged || monolithChanged) {
        applyThemeAndAccent(data.settings.theme, data.settings.accent, data.settings.font, data.settings);
      }
      if (langChanged) {
        applyLanguage(data.settings.language);
      }
      if (!state.settingsDirty) {
        syncSettingsInputs(data.settings);
      }
      if (data.settings.web_password_set || data.settings.web_pin_set) {
        state.authEnabled = true;
        $("btn-logout").classList.remove("hidden");
      }
    }

    $("hdr-dl").textContent = formatSpeed(data.total_dl_bps || 0);
    $("hdr-ul").textContent = formatSpeed(data.total_up_bps || 0);
    $("btn-alt-speed").classList.toggle("active", Boolean(data.settings?.alt_speed_enabled));

    populateCategories(data.categories || []);
    renderTorrents();
    renderStats(data);
    renderMinervaStatus(data.minerva);
  }

  // ============================================================================
  // Torrents List
  // ============================================================================

  function isTorrentChecking(t) {
    if (!t) return false;
    if (t.checking_progress != null && Number.isFinite(Number(t.checking_progress))) return true;
    const raw = String(t.state || "").toLowerCase();
    return raw === "checking" || raw === "checkingdl" || raw === "checkingup" || raw === "checkingresumedata";
  }

  function mapStateBucket(st, t) {
    if (t && isTorrentChecking(t)) return "checking";
    const raw = String(st || "").toLowerCase();
    switch (raw) {
      case "forceddl":
      case "forcedup":
        return "forced";
      case "downloading":
      case "stalleddl":
      case "metadl":
      case "queueddl":
        return "downloading";
      case "uploading":
      case "stalledup":
        return "seeding";
      case "checking":
      case "checkingdl":
      case "checkingup":
      case "checkingresumedata":
        return "checking";
      case "error":
        return "error";
      default:
        return "paused";
    }
  }

  function localizeTorrentState(st, t) {
    if (t && isTorrentChecking(t)) {
      if (t.checking_progress != null && Number.isFinite(Number(t.checking_progress))) {
        const pct = Math.min(100, Math.max(0, Number(t.checking_progress) * 100)).toFixed(1);
        return tr("stateCheckingPct", mtr("state_checking_pct")).replace("{pct}", pct);
      }
      return tr("state_checking");
    }
    const raw = String(st || "").toLowerCase();
    switch (raw) {
      case "forceddl":
        return tr("stateForcedDl", mtr("state_forced_dl"));
      case "forcedup":
        return tr("stateForcedUp", mtr("state_forced_up"));
      case "downloading":
      case "stalleddl":
        return tr("state_downloading");
      case "metadl":
        return tr("state_metadata");
      case "queueddl":
        return tr("state_queued");
      case "uploading":
      case "stalledup":
        return tr("state_seeding");
      case "checking":
      case "checkingdl":
      case "checkingup":
      case "checkingresumedata":
        return tr("state_checking");
      case "error":
        return tr("state_error");
      default:
        return tr("state_paused");
    }
  }

  function matchesFilter(t) {
    const q = state.search.trim().toLowerCase();
    if (q) {
      const hay = `${t.name} ${t.category} ${(t.tags || []).join(" ")}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    const raw = String(t.state || "").toLowerCase();
    const bucket = mapStateBucket(t.state, t);
    switch (state.filter) {
      case "downloading":
        return bucket === "downloading" || bucket === "checking" || raw === "forceddl";
      case "seeding":
        return bucket === "seeding" || raw === "forcedup";
      case "completed":
        return (t.progress || 0) >= 0.9999 || (t.completed_on || 0) > 0;
      case "paused":
        return bucket === "paused";
      default:
        return true;
    }
  }

  function buildMobileCardHtml(t, pct, ratio, badgeCls, fillCls, sizeLabel) {
    return `
      <div class="tc-top">
        <div class="tc-name" data-mf="name">${escapeHtml(t.name)}</div>
        <span class="${badgeCls}" data-mf="badge">${escapeHtml(localizeTorrentState(t.state, t))}</span>
      </div>
      <div class="progress-track">
        <div class="progress-fill${fillCls}" data-mf="fill" style="transform:scaleX(${ratio})"></div>
      </div>
      <div class="tc-meta tabular">
        <span data-mf="meta1">${pct}% - ${sizeLabel} - R ${Number(t.ratio || 0).toFixed(2)}</span>
        <span class="tc-speeds">
          <span class="dl" data-mf="dl">D ${formatSpeed(t.dl_speed_bps)}</span>
          <span class="ul" data-mf="ul">U ${formatSpeed(t.up_speed_bps)}</span>
        </span>
      </div>
      <div class="tc-meta tabular">
        <span data-mf="eta">${tr("col_eta")}: ${formatEta(t.eta_secs)}</span>
        <span data-mf="peers">${tr("col_seeds")}: ${t.seeds_connected} | ${tr("col_peers")}: ${t.peers_connected}</span>
      </div>`;
  }

  function getMobileCardRefs(card) {
    let refs = mobileCardRefs.get(card);
    if (!refs) {
      refs = {
        name: card.querySelector('[data-mf="name"]'),
        badge: card.querySelector('[data-mf="badge"]'),
        fill: card.querySelector('[data-mf="fill"]'),
        meta1: card.querySelector('[data-mf="meta1"]'),
        dl: card.querySelector('[data-mf="dl"]'),
        ul: card.querySelector('[data-mf="ul"]'),
        eta: card.querySelector('[data-mf="eta"]'),
        peers: card.querySelector('[data-mf="peers"]')
      };
      mobileCardRefs.set(card, refs);
    }
    return refs;
  }

  function patchMobileCard(card, t, pct, ratio, badgeCls, fillCls, sizeLabel) {
    const refs = getMobileCardRefs(card);
    const nameStr = String(t.name || "");
    if (refs.name && refs.name.textContent !== nameStr) refs.name.textContent = nameStr;

    const stateLabel = String(localizeTorrentState(t.state, t));
    if (refs.badge) {
      if (refs.badge.className !== badgeCls) refs.badge.className = badgeCls;
      if (refs.badge.textContent !== stateLabel) refs.badge.textContent = stateLabel;
    }

    if (refs.fill) {
      const wantFillCls = `progress-fill${fillCls}`;
      const wantTransform = `scaleX(${ratio})`;
      if (refs.fill.className !== wantFillCls) refs.fill.className = wantFillCls;
      if (refs.fill.style.transform !== wantTransform) refs.fill.style.transform = wantTransform;
    }

    const meta1Str = `${pct}% - ${sizeLabel} - R ${Number(t.ratio || 0).toFixed(2)}`;
    if (refs.meta1 && refs.meta1.textContent !== meta1Str) refs.meta1.textContent = meta1Str;

    const dlStr = `D ${formatSpeed(t.dl_speed_bps)}`;
    if (refs.dl && refs.dl.textContent !== dlStr) refs.dl.textContent = dlStr;

    const ulStr = `U ${formatSpeed(t.up_speed_bps)}`;
    if (refs.ul && refs.ul.textContent !== ulStr) refs.ul.textContent = ulStr;

    const etaStr = `${tr("col_eta")}: ${formatEta(t.eta_secs)}`;
    if (refs.eta && refs.eta.textContent !== etaStr) refs.eta.textContent = etaStr;

    const peersStr = `${tr("col_seeds")}: ${t.seeds_connected} | ${tr("col_peers")}: ${t.peers_connected}`;
    if (refs.peers && refs.peers.textContent !== peersStr) refs.peers.textContent = peersStr;
  }

  const MOB_VIRTUAL_THRESHOLD = 60;
  const MOB_CARD_EST_PX = 108;
  function renderTorrents() {
    const listEl = $("torrent-list");
    const emptyEl = $("empty-torrents");
    const all = state.appState?.torrents || [];
    const items = all.filter(matchesFilter);
    state._lastMobFiltered = items;

    if (items.length === 0) {
      setSafeHtml(listEl, "");
      listEl.style.paddingTop = "";
      listEl.style.paddingBottom = "";
      emptyEl.classList.remove("hidden");
      $("empty-title").textContent = all.length === 0 ? tr("empty_title") : tr("empty_filter_title");
      $("empty-desc").textContent = all.length === 0 ? mtr("empty_mobile_desc") : tr("empty_filter_desc");
      return;
    }

    emptyEl.classList.add("hidden");
    let sliceStart = 0;
    let sliceEnd = items.length;
    if (items.length > MOB_VIRTUAL_THRESHOLD) {
      const scroller = $("mainContent") || document.documentElement;
      const scrollY = scroller.scrollTop || window.scrollY || 0;
      const viewH = scroller.clientHeight || window.innerHeight || 720;
      sliceStart = Math.max(0, Math.floor(scrollY / MOB_CARD_EST_PX) - 6);
      sliceEnd = Math.min(items.length, sliceStart + Math.ceil(viewH / MOB_CARD_EST_PX) + 14);
      listEl.style.paddingTop = `${sliceStart * MOB_CARD_EST_PX}px`;
      listEl.style.paddingBottom = `${Math.max(0, (items.length - sliceEnd) * MOB_CARD_EST_PX)}px`;
    } else {
      listEl.style.paddingTop = "";
      listEl.style.paddingBottom = "";
    }
    const visItems = items.slice(sliceStart, sliceEnd);
    const desiredHashes = new Set(visItems.map((t) => t.hash));
    const existingByHash = new Map();
    const existingChildren = Array.from(listEl.children);
    for (let i = 0; i < existingChildren.length; i += 1) {
      const child = existingChildren[i];
      const h = child.getAttribute("data-hash");
      if (h && desiredHashes.has(h)) {
        existingByHash.set(h, child);
      } else {
        child.remove();
      }
    }

    for (let i = 0; i < visItems.length; i += 1) {
      const t = visItems[i];
      const pctNum = Math.min(100, Math.max(0, (t.progress || 0) * 100));
      const pct = pctNum.toFixed(1);
      const ratio = Math.max(0, Math.min(1, pctNum / 100)).toFixed(4);
      const bucket = mapStateBucket(t.state, t);
      const checking = isTorrentChecking(t);
      const badgeCls = bucket === "checking"
        ? "state-badge st-checking state-checking"
        : bucket === "forced"
          ? "state-badge st-forced state-forced"
          : `state-badge st-${bucket}`;
      const activeProg = bucket !== "error" && isActiveProgressState(t);
      const fillCls = (bucket === "error" ? " err" : pctNum >= 100 ? " done" : "") + (activeProg ? " is-active" : "");
      const sizeLabel = checking
        ? `${formatBytes(t.downloaded_bytes)} / ${formatBytes(t.size_bytes)}`
        : formatBytes(t.size_bytes);

      let card = existingByHash.get(t.hash);
      if (!card) {
        card = document.createElement("article");
        card.className = "torrent-card";
        card.setAttribute("data-hash", t.hash);
        setSafeHtml(card, buildMobileCardHtml(t, pct, ratio, badgeCls, fillCls, sizeLabel));
      } else {
        patchMobileCard(card, t, pct, ratio, badgeCls, fillCls, sizeLabel);
      }

      const curAtI = listEl.children[i];
      if (curAtI !== card) {
        listEl.insertBefore(card, curAtI || null);
      }
    }
  }

  // ============================================================================
  // Detail Bottom Sheet
  // ============================================================================

  function openDetailSheet(hash) {
    state.selectedHash = hash;
    state.detailTab = "files";
    $("delete-confirm-box").classList.add("hidden");
    stopMediaPlayer();
    document.querySelectorAll(".sheet-tab").forEach((b) => {
      const isActive = b.getAttribute("data-stab") === "files";
      b.classList.toggle("active", isActive);
      b.setAttribute("aria-selected", isActive ? "true" : "false");
    });
    const sb = $("sheet-body"); if (sb) sb.dataset.detailKey = "";
    $("detail-backdrop").classList.remove("hidden");
    if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
      window.StormModalStack.push("detail-backdrop", () => closeDetailSheet());
    }
    fetchDetail();
    if (state.detailTimer) clearInterval(state.detailTimer);
    state.detailTimer = setInterval(() => { if (!document.hidden && state.selectedHash) fetchDetail(); }, 2000);
  }

  function closeDetailSheet() {
    state.selectedHash = null;
    state.detailData = null;
    stopMediaPlayer();
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove("detail-backdrop");
    }
    $("detail-backdrop").classList.add("hidden");
    if (state.detailTimer) {
      clearInterval(state.detailTimer);
      state.detailTimer = null;
    }
  }

  async function fetchDetail() {
    if (!state.selectedHash) return;
    try {
      const res = await apiFetch(`/api/storm/detail/${encodeURIComponent(state.selectedHash)}`);
      if (!res.ok) {
        if (res.status === 404) closeDetailSheet();
        return;
      }
      state.detailData = await res.json();
      renderDetailSheet();
    } catch (err) { console.debug("[STORM]", err); }
  }

  function isStreamableMedia(name) {
    const ext = String(name || "").split(".").pop()?.toLowerCase() || "";
    if (["mp4", "m4v", "webm", "mov", "mkv"].includes(ext)) return "video";
    if (["mp3", "ogg", "oga", "opus", "wav", "m4a", "aac", "flac"].includes(ext)) return "audio";
    return null;
  }

  function stopMediaPlayer() {
    const box = $("media-player-box");
    const vid = $("media-video");
    const aud = $("media-audio");
    vid.pause();
    vid.removeAttribute("src");
    vid.classList.add("hidden");
    aud.pause();
    aud.removeAttribute("src");
    aud.classList.add("hidden");
    box.classList.add("hidden");
  }

  function playMediaStream(hash, idx, name, kind) {
    const url = resolveApiUrl(`/api/storm/stream-file/${encodeURIComponent(hash)}/${idx}`);
    const box = $("media-player-box");
    const vid = $("media-video");
    const aud = $("media-audio");
    $("media-player-title").textContent = name;
    box.classList.remove("hidden");
    if (kind === "video") {
      aud.pause();
      aud.classList.add("hidden");
      vid.classList.remove("hidden");
      vid.src = url;
      vid.play().catch(() => {});
    } else {
      vid.pause();
      vid.classList.add("hidden");
      aud.classList.remove("hidden");
      aud.src = url;
      aud.play().catch(() => {});
    }
  }

  function buildMobileDisplayPieceStates(pieceStates, progressFallback) {
    if (Array.isArray(pieceStates) && pieceStates.length > 0) {
      return pieceStates;
    }
    const bins = 120;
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

  function drawMobilePieceMap(canvas, pieceStates, progressFallback, mode) {
    if (!canvas) return;
    const states = buildMobileDisplayPieceStates(pieceStates, progressFallback);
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
    const total = states.length;
    if (total === 0) {
      ctx.restore();
      return;
    }
    const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#8B5CF6";
    const isLight = isLightMobileTheme(document.body.getAttribute("data-theme-id") || "day");
    const emptyColor = isLight ? "rgba(15, 23, 42, 0.12)" : "rgba(255, 255, 255, 0.09)";
    const activeColor = String(mode || "").toLowerCase().includes("checking") ? "#f59e0b" : "#38bdf8";
    const doneGrad = ctx.createLinearGradient(0, 0, cw, ch);
    doneGrad.addColorStop(0, accent);
    doneGrad.addColorStop(0.55, "#10b981");
    doneGrad.addColorStop(1, "#34d399");
    const segW = cw / total;
    const gap = segW > 3.2 ? 1 : 0.35;
    for (let i = 0; i < total; i += 1) {
      const val = states[i];
      ctx.fillStyle = val === 2 ? doneGrad : val === 1 ? activeColor : emptyColor;
      ctx.fillRect(i * segW, 1, Math.max(1, segW - gap), Math.max(2, ch - 2));
    }
    ctx.restore();
  }

  function renderDetailSheet() {
    const d = state.detailData;
    if (!d || !d.torrent) return;
    const liveT = (state.appState?.torrents || []).find((x) => x.hash === d.torrent.hash);
    const t = liveT ? Object.assign({}, d.torrent, liveT) : d.torrent;
    const pct = Math.min(100, Math.max(0, (t.progress || 0) * 100)).toFixed(1);

    $("sheet-name").textContent = t.name;
    $("sheet-sub").textContent = `${localizeTorrentState(t.state, t)} - ${pct}% - ${formatBytes(t.size_bytes)} - D ${formatSpeed(t.dl_speed_bps)} | U ${formatSpeed(t.up_speed_bps)}`;

    const body = $("sheet-body");
    const savedScrollTop = body.scrollTop;
    const activeEl = document.activeElement;
    const focusedIdx = (activeEl && activeEl.classList && activeEl.classList.contains("js-file-prio"))
      ? activeEl.getAttribute("data-idx")
      : null;
    if (state.detailTab === "files") {
      const files = d.files || [];
      if (files.length === 0) {
        if (body.dataset.detailKey !== "files:empty") {
          body.dataset.detailKey = "files:empty";
          setSafeHtml(body, `<div class="muted-note">${escapeHtml(mtr("no_files"))}</div>`);
        }
        return;
      }
      const structKey = `files:${t.hash}:${files.length}:${files.map((f) => f.index).join(",")}`;
      if (body.dataset.detailKey !== structKey) {
        body.dataset.detailKey = structKey;
        setSafeHtml(body, files
          .map((f) => {
            const fpct = Math.min(100, Math.max(0, (f.progress || 0) * 100)).toFixed(0);
            const streamUrl = resolveApiUrl(`/api/storm/stream-file/${encodeURIComponent(t.hash)}/${f.index}`);
            const mediaKind = isStreamableMedia(f.name);
            const mediaBtn = mediaKind
              ? `<button type="button" class="stream-btn js-stream-play" data-idx="${f.index}" data-name="${escapeHtml(f.name)}" data-kind="${mediaKind}">${escapeHtml(mtr("stream_btn"))}</button>`
              : "";
            return `
              <div class="detail-file-row" data-file-row="${f.index}">
                <input type="checkbox" class="js-file-prio" data-idx="${f.index}" ${f.included ? "checked" : ""} />
                <div class="detail-file-info">
                  <div class="detail-file-name">${escapeHtml(f.relative_path || f.name)}</div>
                  <div class="detail-file-sub tabular" data-file-sub="${f.index}">${formatBytes(f.size_bytes)} - ${fpct}%</div>
                </div>
                <div class="detail-file-btns">
                  ${mediaBtn}
                  <a class="stream-btn" href="${streamUrl}" download data-storm-download="1" target="_blank" rel="noopener">${escapeHtml(mtr("download_btn"))}</a>
                </div>
              </div>`;
          })
          .join(""));
        body.scrollTop = savedScrollTop;
        if (focusedIdx !== null) {
          const refChk = body.querySelector(`.js-file-prio[data-idx="${focusedIdx}"]`);
          if (refChk) refChk.focus({ preventScroll: true });
        }
      } else {
        for (let i = 0; i < files.length; i += 1) {
          const f = files[i];
          const fpct = Math.min(100, Math.max(0, (f.progress || 0) * 100)).toFixed(0);
          const subEl = body.querySelector(`[data-file-sub="${f.index}"]`);
          const nextSub = `${formatBytes(f.size_bytes)} - ${fpct}%`;
          if (subEl && subEl.textContent !== nextSub) subEl.textContent = nextSub;
          const chk = body.querySelector(`.js-file-prio[data-idx="${f.index}"]`);
          if (chk && document.activeElement !== chk && chk.checked !== !!f.included) {
            chk.checked = !!f.included;
          }
        }
      }
    } else if (state.detailTab === "trackers") {
      body.dataset.detailKey = "trackers";
      const trackers = d.trackers || [];
      if (trackers.length === 0) {
        setSafeHtml(body, `<div class="muted-note">${escapeHtml(mtr("no_trackers"))}</div>`);
        return;
      }
      setSafeHtml(body, trackers
        .map(
          (trItem) => `
          <div class="kv-row">
            <span class="kv-k">#${trItem.tier} (${escapeHtml(trItem.status)})</span>
            <span class="kv-v mono">${escapeHtml(trItem.url)}</span>
          </div>`
        )
        .join(""));
    } else if (state.detailTab === "peers") {
      body.dataset.detailKey = "peers";
      const peers = d.peers || [];
      if (peers.length === 0) {
        setSafeHtml(body, `<div class="muted-note">${escapeHtml(mtr("no_peers"))}</div>`);
        return;
      }
      setSafeHtml(body, peers
        .map(
          (p) => `
          <div class="kv-row tabular">
            <span class="kv-k mono">${escapeHtml(p.address)}</span>
            <span class="kv-v">${escapeHtml(p.client || p.state)} - D ${formatBytes(p.downloaded_bytes)}</span>
          </div>`
        )
        .join(""));
    } else {
      const piecesTotal = Number(t.pieces_count) || 0;
      const piecesDone = Number(t.pieces_completed) || 0;
      const pieceMode = d.piece_map_mode || (String(t.state || "").toLowerCase().includes("checking") ? "checking" : (Array.isArray(d.piece_states) && d.piece_states.length > 0 ? "exact" : "estimated"));
      const rows = [
        [tr("detail_info_hash"), t.hash],
        [tr("detail_save_path"), t.save_path],
        [tr("detail_total_size"), formatBytes(t.size_bytes)],
        [tr("detail_downloaded"), formatBytes(t.downloaded_bytes)],
        [tr("detail_uploaded"), formatBytes(t.uploaded_bytes)],
        [tr("meta_ratio"), Number(t.ratio || 0).toFixed(2)],
        [tr("detail_pieces"), `${piecesDone} / ${piecesTotal} (${formatBytes(t.piece_length)})`],
        [tr("detail_created_by"), d.created_by || "-"],
        [tr("detail_comment"), d.comment || "-"]
      ];
      body.dataset.detailKey = "info";
      setSafeHtml(body, `
        <div class="mobile-piece-map-wrap">
          <div class="mobile-piece-map-head">
            <span>${escapeHtml(tr("detail_pieces"))}</span>
            <span>${piecesDone} / ${piecesTotal} (${pct}%)</span>
          </div>
          <canvas id="mobile-piece-map-canvas" class="mobile-piece-map-canvas"></canvas>
        </div>` +
        rows
          .map(
            ([k, v]) => `
          <div class="kv-row">
            <span class="kv-k">${escapeHtml(k)}</span>
            <span class="kv-v">${escapeHtml(v)}</span>
          </div>`
          )
          .join(""));
      requestAnimationFrame(() => {
        drawMobilePieceMap($("mobile-piece-map-canvas"), d.piece_states, t.progress || 0, pieceMode);
      });
    }
  }

  async function sendStormAction(payload) {
    try {
      const res = await apiFetch("/api/storm/action", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload)
      });
      if (!res.ok) {
        const err = await res.json().catch(() => ({}));
        showToast(err.error || tr("toast_error"), true);
        return null;
      }
      const data = await res.json();
      await fetchFullState();
      if (state.selectedHash) await fetchDetail();
      return data;
    } catch (e) {
      if (e.message !== "AUTH_REQUIRED") showToast(tr("toast_error"), true);
      return null;
    }
  }

  // ============================================================================
  // Add Torrent + File Checklist Inspect
  // ============================================================================

  function stripSingleFileExtension(name) {
    const trimmed = String(name || "").trim();
    if (!trimmed) return "";
    const lower = trimmed.toLowerCase();
    for (const ext of [".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst"]) {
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
        if (/^part[0-9]+$/.test(partSeg) && stem.trim()) return stem;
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

  function populateCategories(categories) {
    const sel = $("add-category");
    if (!sel) return;
    const prev = sel.value;
    const opts = [`<option value="">${escapeHtml(tr("cat_none"))}</option>`];
    for (const c of categories) {
      opts.push(`<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`);
    }
    setSafeHtml(sel, opts.join(""));
    if (prev) {
      sel.value = prev;
    } else if (!state.addCatDefaultApplied && state.appState?.settings) {
      const defCat = state.appState.settings.default_category || "";
      if (defCat && categories.some((c) => c.name === defCat)) {
        sel.value = defCat;
      }
      state.addCatDefaultApplied = true;
    }
    stormSyncAllSelects();
  }

  async function handlePickedFile(file) {
    state.pendingFile = file || null;
    state.inspectPreview = null;
    $("inspect-box").classList.add("hidden");
    if (!file) {
      $("add-file-name").classList.add("hidden");
      $("add-file-clear").classList.add("hidden");
      return;
    }

    $("add-file-name").textContent = `${file.name} (${formatBytes(file.size)})`;
    $("add-file-name").classList.remove("hidden");
    $("add-file-clear").classList.remove("hidden");

    const fd = new FormData();
    fd.append("file", file);
    try {
      const res = await apiFetch("/api/storm/inspect", { method: "POST", body: fd });
      if (!res.ok) return;
      const preview = await res.json();
      state.inspectPreview = preview;
      renderInspectPreview(preview);
    } catch (err) { console.debug("[STORM]", err); }
  }

  function renderInspectPreview(preview) {
    if (!preview || !Array.isArray(preview.files)) return;
    const displayName = preview.files.length === 1 ? stripSingleFileExtension(preview.name) : preview.name;
    $("inspect-name").textContent = displayName || preview.name;
    $("inspect-meta").textContent = `${preview.files.length} files - ${formatBytes(preview.total_size_bytes)}`;
    setSafeHtml($("inspect-files"), preview.files
      .map(
        (f) => `
        <label class="inspect-file-row">
          <input type="checkbox" class="js-inspect-check" value="${f.index}" checked />
          <span class="inspect-file-name">${escapeHtml(f.relative_path || f.name)}</span>
          <span class="inspect-file-size tabular">${formatBytes(f.size_bytes)}</span>
        </label>`
      )
      .join(""));
    $("inspect-box").classList.remove("hidden");
  }

  async function submitAddTorrent() {
    const urlsRaw = $("add-urls").value.trim();
    const file = state.pendingFile;
    if (!urlsRaw && !file) {
      showToast(tr("toast_error"), true);
      return;
    }

    const savePath = $("add-save-path").value.trim();
    const category = $("add-category").value;
    const startNow = $("add-start-now").checked;
    const sequential = $("add-sequential").checked;
    const cfg = state.appState?.settings || {};
    const defTags = Array.isArray(cfg.default_tags) ? cfg.default_tags : [];
    const defFirstLast = cfg.first_last_piece_default !== false;
    const defSkipCheck = Boolean(cfg.default_skip_checking);
    const defLayout = cfg.default_content_layout || "subfolder";
    const defStop = cfg.default_stop_condition || "none";
    const defTopQueue = Boolean(cfg.default_add_to_top_of_queue);

    const btn = $("btn-submit-add");
    btn.disabled = true;

    try {
      let res;
      if (file) {
        const fd = new FormData();
        fd.append("file", file);
        if (urlsRaw) fd.append("urls", urlsRaw);
        if (savePath) fd.append("save_path", savePath);
        if (category) fd.append("category", category);
        if (defTags.length > 0) fd.append("tags", defTags.join(","));
        fd.append("paused", String(!startNow));
        fd.append("sequential", String(sequential));
        fd.append("first_last_piece", String(defFirstLast));
        fd.append("skip_checking", String(defSkipCheck));

        if (state.inspectPreview) {
          if (
            defLayout === "subfolder" &&
            Array.isArray(state.inspectPreview.files) &&
            state.inspectPreview.files.length === 1
          ) {
            const stripped = stripSingleFileExtension(state.inspectPreview.name);
            if (stripped) fd.append("rename", stripped);
          }
          const checked = Array.from(document.querySelectorAll(".js-inspect-check:checked")).map((c) =>
            Number(c.value)
          );
          fd.append("only_files", JSON.stringify(checked));
        }
        res = await apiFetch("/api/storm/add", { method: "POST", body: fd });
      } else {
        const urls = urlsRaw
          .split(/\r?\n/)
          .map((l) => l.trim())
          .filter(Boolean);
        res = await apiFetch("/api/storm/add", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            urls,
            save_path: savePath || null,
            category: category || null,
            tags: defTags,
            paused: !startNow,
            sequential,
            first_last_piece: defFirstLast,
            skip_checking: defSkipCheck,
            content_layout: defLayout,
            stop_condition: defStop,
            add_to_top_of_queue: defTopQueue
          })
        });
      }

      if (!res.ok) {
        const err = await res.json().catch(() => ({}));
        showToast(err.error || tr("toast_error"), true);
        return;
      }

      $("add-urls").value = "";
      $("add-file-input").value = "";
      await handlePickedFile(null);
      showToast(tr("toast_added"));
      switchTab("torrents");
      await fetchFullState();
    } catch (e) {
      if (e.message !== "AUTH_REQUIRED") showToast(tr("toast_error"), true);
    } finally {
      btn.disabled = false;
    }
  }

  // ============================================================================
  // Stats & Live Speed Chart
  // ============================================================================

  function renderStats(data) {
    $("st-dl-speed").textContent = formatSpeed(data.total_dl_bps || 0);
    $("st-ul-speed").textContent = formatSpeed(data.total_up_bps || 0);
    $("st-dl-data").textContent = formatBytes(data.session_downloaded_bytes || 0);
    $("st-ul-data").textContent = formatBytes(data.session_uploaded_bytes || 0);
    $("st-dht").textContent = String(data.dht_nodes || 0);
    $("st-port").textContent = String(data.listen_port || 0);
    $("st-ram").textContent = formatBytes(data.system?.process_memory_bytes || 0);
    $("st-disk").textContent = formatBytes(data.system?.disk_free_bytes || 0);

    const ls = data.lifetime_stats;
    const lifeCard = $("mobile-lifetime-card");
    if (lifeCard && ls) {
      const lifeDl = Number(ls.total_downloaded_bytes) || 0;
      const lifeUl = Number(ls.total_uploaded_bytes) || 0;
      const lifeRatio = lifeDl > 0 ? (lifeUl / lifeDl).toFixed(2) : "0.00";
      $("st-life-dl").textContent = formatBytes(lifeDl);
      $("st-life-ul").textContent = formatBytes(lifeUl);
      $("st-life-ratio").textContent = lifeRatio;
      $("st-life-completed").textContent = String(ls.total_completed || 0);
      $("st-life-peak-dl").textContent = formatSpeed(ls.peak_dl_bps || 0);
      $("st-life-peak-ul").textContent = formatSpeed(ls.peak_ul_bps || 0);
    }

    if (state.activeTab === "stats") {
      drawSpeedChart(data.speed_history || []);
    }
  }

  function drawSpeedChart(history) {
    const canvas = $("speed-chart");
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 10 || rect.height < 10) return;

    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.floor(rect.width * dpr);
    canvas.height = Math.floor(rect.height * dpr);
    const ctx = canvas.getContext("2d");
    ctx.scale(dpr, dpr);

    const w = rect.width;
    const h = rect.height;
    ctx.clearRect(0, 0, w, h);

    // Grid lines
    ctx.strokeStyle = "rgba(148, 163, 184, 0.14)";
    ctx.lineWidth = 1;
    for (let i = 1; i <= 3; i += 1) {
      const y = (h / 4) * i;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(w, y);
      ctx.stroke();
    }

    if (!history || history.length < 2) return;
    const points = history.slice(-60);
    let maxBps = 1024;
    for (const p of points) {
      if (p.dl_bps > maxBps) maxBps = p.dl_bps;
      if (p.up_bps > maxBps) maxBps = p.up_bps;
    }
    maxBps *= 1.12;

    const drawSeries = (key, color, fill) => {
      ctx.beginPath();
      points.forEach((p, i) => {
        const x = (i / (points.length - 1)) * w;
        const y = h - (Number(p[key] || 0) / maxBps) * (h - 16) - 4;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      });
      ctx.strokeStyle = color;
      ctx.lineWidth = 2.2;
      ctx.stroke();

      ctx.lineTo(w, h);
      ctx.lineTo(0, h);
      ctx.closePath();
      ctx.fillStyle = fill;
      ctx.fill();
    };

    drawSeries("up_bps", "#38bdf8", "rgba(56, 189, 248, 0.12)");
    drawSeries("dl_bps", "#10b981", "rgba(16, 185, 129, 0.16)");
  }

  // ============================================================================
  // Settings & STORM MINERVA
  // ============================================================================

  function stormCloseSelectMenu() {
    const old = document.getElementById("stormSelectPortal");
    if (old) old.remove();
    document.querySelectorAll(".storm-select-trigger.open").forEach((t) => t.classList.remove("open"));
  }

  function stormOpenSelectMenu(sel, trigger) {
    const wasOpen = trigger.classList.contains("open");
    stormCloseSelectMenu();
    if (wasOpen || sel.disabled) return;
    trigger.classList.add("open");

    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";

    const card = document.createElement("div");
    card.className = "ss-menu";
    card.setAttribute("role", "dialog");
    card.setAttribute("aria-modal", "true");

    let headTitle = tr("select_option_title", "Select Option");
    const row = sel.closest(".field-label, .field-block");
    if (row) {
      const lbl = row.querySelector("span, .field-head");
      if (lbl && lbl.textContent.trim()) headTitle = lbl.textContent.trim();
    }

    const head = document.createElement("div");
    head.className = "ss-head";
    const hTitle = document.createElement("span");
    hTitle.className = "ss-head-title";
    hTitle.textContent = headTitle;
    head.appendChild(hTitle);
    card.appendChild(head);

    const listWrap = document.createElement("div");
    listWrap.className = "ss-list";
    listWrap.setAttribute("role", "listbox");

    Array.from(sel.options || []).forEach((opt) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ss-item" + (opt.value === sel.value ? " active" : "");
      btn.disabled = opt.disabled;
      const sq = document.createElement("span");
      sq.className = "ss-mark";
      const lbl = document.createElement("span");
      lbl.className = "ss-label";
      lbl.textContent = opt.textContent || "";
      btn.appendChild(sq);
      btn.appendChild(lbl);
      btn.onclick = (ev) => {
        ev.stopPropagation();
        if (opt.disabled) return;
        sel.value = opt.value;
        const tLbl = trigger.querySelector(".ss-trig-label");
        if (tLbl) tLbl.textContent = opt.textContent || "";
        stormCloseSelectMenu();
        sel.dispatchEvent(new Event("change", { bubbles: true }));
      };
      listWrap.appendChild(btn);
    });

    card.appendChild(listWrap);
    portal.appendChild(card);

    let downOnPortal = false;
    portal.addEventListener("pointerdown", (ev) => { downOnPortal = (ev.target === portal); });
    portal.addEventListener("click", (ev) => {
      if (downOnPortal && ev.target === portal) stormCloseSelectMenu();
      downOnPortal = false;
    });
    document.body.appendChild(portal);

    const activeEl = listWrap.querySelector(".ss-item.active");
    if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
  }

  function stormSyncAllSelects(root) {
    (root || document).querySelectorAll("select.storm-select").forEach((sel) => {
      if (sel.dataset.ssEnhanced === "1") {
        const trig = sel.nextElementSibling;
        if (trig && trig.classList.contains("storm-select-trigger")) {
          const opt = sel.options[sel.selectedIndex] || sel.options[0];
          const lbl = trig.querySelector(".ss-trig-label");
          if (lbl) lbl.textContent = opt ? opt.textContent : "";
          trig.disabled = sel.disabled;
        }
        return;
      }
      sel.dataset.ssEnhanced = "1";
      const wrap = document.createElement("div");
      wrap.className = "storm-select-wrap";
      sel.parentNode.insertBefore(wrap, sel);
      wrap.appendChild(sel);
      sel.classList.add("storm-select-native");

      const trig = document.createElement("button");
      trig.type = "button";
      trig.className = "storm-select-trigger";
      trig.disabled = sel.disabled;
      const opt = sel.options[sel.selectedIndex] || sel.options[0];
      setSafeHtml(trig, `<span class="ss-trig-label">${escapeHtml(opt ? opt.textContent : "")}</span>
        <svg class="ss-chev" viewBox="0 0 24 24" fill="none" stroke="var(--ico-cyan)" stroke-width="2" stroke-linecap="round"><polyline points="6 9 12 15 18 9"/></svg>`);
      trig.addEventListener("click", (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        stormOpenSelectMenu(sel, trig);
      });
      wrap.appendChild(trig);
    });
  }

  function populateMobileLanguageSelect() {
    const langSel = $("set-language");
    if (!langSel || !window.STORM_LANGS) return;
    const autoBase = tr("lang_auto_os", "Auto (OS)");
    const osCode = detectOsLangFromState();
    const osPack = window.STORM_LANGS.find((l) => l.code === osCode);
    const autoLabel = osPack ? `${autoBase} - ${osPack.nativeName}` : autoBase;
    setSafeHtml(langSel, [`<option value="auto">${escapeHtml(autoLabel)}</option>`]
      .concat(window.STORM_LANGS.map((l) => `<option value="${escapeHtml(l.code)}">${escapeHtml(l.nativeName || l.label)}</option>`))
      .join(""));
  }

  function initStaticPickers() {
    populateMobileLanguageSelect();
    stormSyncAllSelects();
    renderSettingsPickers();
  }

  function renderMobileLivePreview(overrideKind, overrideVal) {
    const host = $("mobileLivePreviewHost");
    if (!host || !window.StormLivePreview) return;
    const s = (state.appState && state.appState.settings) || {};
    const accHex = String(s.accent || "#8B5CF6").trim().toLowerCase();
    const names = { "#8b5cf6":"violet","#06b6d4":"cyan","#3b82f6":"blue","#6366f1":"indigo","#14b8a6":"teal","#10b981":"emerald","#84cc16":"lime","#f59e0b":"amber","#f97316":"orange","#ef4444":"crimson","#f43f5e":"rose","#ec4899":"pink","#e2e8f0":"platinum" };
    const fontId = normalizeFontId(s.font);
    const fontMap = { "century-gothic":"Century Gothic","inter":"Inter Variable","plus-jakarta":"Plus Jakarta Sans","geist":"Geist Sans","manrope":"Manrope","outfit":"Outfit","montserrat":"Montserrat","rubik":"Rubik","orbitron":"Orbitron","jetbrains-mono":"JetBrains Mono","fira-code":"Fira Code" };
    const st = {
      theme: normalizeMobileTheme(document.body.getAttribute("data-theme-id") || s.theme || "midnight"),
      accent: names[accHex] || "default",
      font: fontMap[fontId] || "Century Gothic",
      scale: "1",
      structId: "s3",
      viewMode: document.body.getAttribute("data-layout-view") || s.layout_view || "flagship",
      iconPack: normalizeMobileIconPack(document.body.getAttribute("data-icon-pack") || s.icon_pack),
      lang: window.STORM_CURRENT_LANG || "ru"
    };
    if (overrideKind && overrideVal) {
      window.StormLivePreview.renderFocusedPreview(host, overrideKind, overrideVal, st);
    } else {
      window.StormLivePreview.renderStage(host, st, { isPreview: false });
    }
  }

  function bindMobileLivePreviewHover() {
    const names = { "#8b5cf6":"violet","#06b6d4":"cyan","#3b82f6":"blue","#6366f1":"indigo","#14b8a6":"teal","#10b981":"emerald","#84cc16":"lime","#f59e0b":"amber","#f97316":"orange","#ef4444":"crimson","#f43f5e":"rose","#ec4899":"pink","#e2e8f0":"platinum" };
    const fontMap = { "century-gothic":"Century Gothic","inter":"Inter Variable","plus-jakarta":"Plus Jakarta Sans","geist":"Geist Sans","manrope":"Manrope","outfit":"Outfit","montserrat":"Montserrat","rubik":"Rubik","orbitron":"Orbitron","jetbrains-mono":"JetBrains Mono","fira-code":"Fira Code" };
    [
      ["theme-grid", "[data-theme]", "theme", (el) => el.getAttribute("data-theme")],
      ["accent-grid", "[data-accent]", "accent", (el) => names[String(el.getAttribute("data-accent") || "").trim().toLowerCase()] || "default"],
      ["font-grid", "[data-font]", "font", (el) => fontMap[normalizeFontId(el.getAttribute("data-font"))] || el.getAttribute("data-font")],
      ["mob-icon-pack-grid", "[data-mob-pack]", "icon-pack", (el) => el.getAttribute("data-mob-pack")],
      ["mob-layout-view-grid", "[data-mob-view]", "view", (el) => el.getAttribute("data-mob-view")]
    ].forEach(([id, sel, kind, getter]) => {
      const box = $(id);
      if (!box || box.__stormLivePreviewBound) return;
      box.__stormLivePreviewBound = true;
      const onP = (ev) => {
        const b = ev.target && ev.target.closest ? ev.target.closest(sel) : null;
        if (b) { const v = getter(b); if (v) renderMobileLivePreview(kind, v); }
      };
      const onR = () => renderMobileLivePreview();
      box.addEventListener("pointerover", onP);
      box.addEventListener("focusin", onP);
      box.addEventListener("pointerleave", onR);
      box.addEventListener("focusout", onR);
    });
    const lSel = $("set-language");
    if (lSel && !lSel.__stormLivePreviewBound) {
      lSel.__stormLivePreviewBound = true;
      lSel.addEventListener("focusin", () => renderMobileLivePreview("lang", lSel.value === "auto" ? detectOsLangFromState() : lSel.value));
      lSel.addEventListener("change", () => renderMobileLivePreview("lang", lSel.value === "auto" ? detectOsLangFromState() : lSel.value));
      lSel.addEventListener("focusout", () => renderMobileLivePreview());
    }
  }

  function renderSettingsPickers() {
    const activeTheme = normalizeMobileTheme(
      document.body.getAttribute("data-theme-id") || state.appState?.settings?.theme || "midnight"
    );
    const activeAccent = (
      getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#8B5CF6"
    ).toUpperCase();
    const activeFont = normalizeFontId(state.appState?.settings?.font);
    const activePack = normalizeMobileIconPack(document.body.getAttribute("data-icon-pack") || state.appState?.settings?.icon_pack);
    const activeView = document.body.getAttribute("data-layout-view") || state.appState?.settings?.layout_view || "flagship";

    const tGrid = $("theme-grid");
    if (tGrid && window.STORM_THEMES) {
      setSafeHtml(tGrid, window.STORM_THEMES.map(
        (t) => `
        <button type="button" class="theme-btn${t.id === activeTheme ? " active" : ""}" data-theme="${escapeHtml(t.id)}">
          <i class="theme-swatch" style="background:${escapeHtml(t.swatch)}"></i>
          <span>${escapeHtml(t.name)}</span>
        </button>`
      ).join(""));
    }

    const pGrid = $("mob-icon-pack-grid");
    if (pGrid) {
      const packs = APPROVED_ICON_PACKS;
      setSafeHtml(pGrid, packs.map((pk) =>
        `<button type="button" class="hyp-opt-btn storm-ico-tile${pk.id === activePack ? " active" : ""}" data-mob-pack="${escapeHtml(pk.id)}">${renderPrismIcon("torrent", 22, pk.id)}<span>${escapeHtml(tr(pk.key, pk.id))}</span></button>`
      ).join(""));
      if (window.StormUniformIconGrid && typeof window.StormUniformIconGrid.sync === "function") {
        window.StormUniformIconGrid.sync(pGrid, { tileSelector: ".storm-ico-tile", labelSelector: "span" });
        if (typeof window.StormUniformIconGrid.observe === "function" && !pGrid.__stormGridObserved) {
          pGrid.__stormGridObserved = true;
          window.StormUniformIconGrid.observe(pGrid, { tileSelector: ".storm-ico-tile", labelSelector: "span" });
        }
      }
    }

    const vGrid = $("mob-layout-view-grid");
    if (vGrid) {
      const views = window.STORM_LAYOUT_VIEWS || [
        { id: "flagship", key: "view_flagship" },
        { id: "compact", key: "view_compact" },
        { id: "minimal", key: "view_minimal" },
        { id: "cybergrid", key: "view_cybergrid" }
      ];
      setSafeHtml(vGrid, views.map((vw) =>
        `<button type="button" class="hyp-opt-btn${vw.id === activeView ? " active" : ""}" data-mob-view="${escapeHtml(vw.id)}">${escapeHtml(tr(vw.key, vw.id))}</button>`
      ).join(""));
    }

    const rawGb = Number(state.appState?.settings?.glass_blur);
    const gbVal = Math.max(0, Math.min(28, Number.isFinite(rawGb) ? Math.round(rawGb) : 18));
    const gbRange = $("set-mob-glass-blur");
    if (gbRange) {
      gbRange.value = String(gbVal);
      syncMobRangeFill(gbRange);
    }
    const gbLbl = $("lbl-mob-glass-blur");
    if (gbLbl) gbLbl.textContent = `${gbVal} px`;
    const gSw = $("set-mob-glass-enabled");
    if (gSw) gSw.checked = state.appState?.settings?.glass_enabled !== false;
    const dSw = $("set-mob-dot-grid");
    if (dSw) dSw.checked = state.appState?.settings?.dot_grid_enabled !== false;

    const rmSw = $("set-mob-reduced-motion");
    if (rmSw) rmSw.checked = Boolean(state.appState?.settings?.reduced_motion || document.body.classList.contains("reduced-motion"));

    const aGrid = $("accent-grid");
    if (aGrid && window.STORM_ACCENTS) {
      setSafeHtml(aGrid, window.STORM_ACCENTS.map(
        (a) => `
        <button type="button" class="accent-btn${a.hex.toUpperCase() === activeAccent ? " active" : ""}"
          data-accent="${escapeHtml(a.hex)}" data-storm-tip="${escapeHtml(a.name)}"
          style="background:${escapeHtml(a.hex)}"></button>`
      ).join(""));
    }

    const fGrid = $("font-grid");
    if (fGrid && window.STORM_FONTS) {
      setSafeHtml(fGrid, window.STORM_FONTS.map((f) => {
        const fam = FONT_STACKS[f.id] || f.family;
        return `
        <button type="button" class="font-btn${f.id === activeFont ? " active" : ""}"
          data-font="${escapeHtml(f.id)}" style="font-family:${escapeHtml(fam)}">
          ${escapeHtml(f.name)}
        </button>`;
      }).join(""));
    }
  }

  function syncSettingsInputs(s) {
    if (!s) return;
    populateMobileLanguageSelect();
    const rawLang = s.language || "auto";
    $("set-language").value = String(rawLang).trim().toLowerCase() === "auto" ? "auto" : normalizeLang(rawLang);
    stormSyncAllSelects();
    if (state.appState && state.appState.version) {
      const sv = $("settings-version");
      if (sv) sv.textContent = String(state.appState.version).replace(/^[vV]/, "");
    }
    $("set-dl-limit").value = s.dl_limit_kib ?? 0;
    $("set-ul-limit").value = s.up_limit_kib ?? 0;
    $("set-alt-dl-limit").value = s.alt_dl_limit_kib ?? 1024;
    $("set-alt-ul-limit").value = s.alt_up_limit_kib ?? 256;
    $("set-alt-enabled").checked = Boolean(s.alt_speed_enabled);
    if (!state.addBoolDefaultsApplied) {
      $("add-start-now").checked = s.auto_start_torrents !== false;
      $("add-sequential").checked = Boolean(s.sequential_default);
      state.addBoolDefaultsApplied = true;
    }
  }

  async function saveSettingsPatch(patch, opts = {}) {
    if (!state.appState?.settings) return;
    const merged = { ...state.appState.settings, ...patch };
    try {
      const res = await apiFetch("/api/storm/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(merged)
      });
      if (!res.ok) {
        showToast(tr("toast_error"), true);
        return;
      }
      const data = await res.json();
      if (data.settings) {
        state.appState.settings = data.settings;
      }
      if (opts.clearDirty) {
        state.settingsDirty = false;
      }
      showToast(tr("toast_saved"));
    } catch (e) {
      if (e.message !== "AUTH_REQUIRED") showToast(tr("toast_error"), true);
    }
  }

  function renderMinervaStatus(minerva) {
    const badge = $("minerva-badge");
    const urlEl = $("minerva-url-text");
    const errBox = $("minerva-error-box");
    if (!badge || !minerva) return;
    const online = Boolean(minerva.connected || minerva.ok);
    const minUrl = minerva.url || minerva.minerva_url || state.appState?.settings?.minerva_url || "http://127.0.0.1:3800";
    badge.className = `status-pill ${online ? "online" : "offline"}`;
    badge.textContent = online ? tr("minerva_status_online") : tr("minerva_status_offline");
    if (urlEl) urlEl.textContent = minUrl;
    if (errBox) {
      if (online) {
        const verSuffix = minerva.version ? ` (${minerva.version})` : "";
        errBox.textContent = tr("minervaConnectedTo").replace(/\{url\}/g, minUrl) + verSuffix;
        errBox.className = "minerva-error-box is-ok";
      } else {
        const errCode = minerva.error_code || state.appState?.minerva_error_code || "";
        const rawErr = minerva.error || minerva.message || "";
        const statusCode = minerva.status_code ?? null;
        if (errCode || rawErr || statusCode != null) {
          errBox.textContent = formatMinervaError(errCode, minUrl, statusCode, rawErr);
          errBox.className = "minerva-error-box is-err";
        } else {
          errBox.textContent = "";
          errBox.className = "minerva-error-box hidden";
        }
      }
    }
  }

  // ============================================================================
  // Navigation & Event Wiring
  // ============================================================================

  function switchTab(tab) {
    state.activeTab = tab;
    document.querySelectorAll(".tab-view").forEach((v) => {
      v.classList.toggle("active", v.id === `view-${tab}`);
    });
    document.querySelectorAll(".nav-btn").forEach((b) => {
      const isActive = b.getAttribute("data-tab") === tab;
      b.classList.toggle("active", isActive);
      b.setAttribute("aria-selected", isActive ? "true" : "false");
    });
    if (tab === "stats" && state.appState) {
      requestAnimationFrame(() => drawSpeedChart(state.appState.speed_history || []));
    }
  }

  function bindEvents() {
    // Bottom nav
    document.querySelectorAll(".nav-btn").forEach((btn) => {
      btn.addEventListener("click", () => switchTab(btn.getAttribute("data-tab")));
    });

    // Header alt-speed toggle
    $("btn-alt-speed").addEventListener("click", () => {
      sendStormAction({ action: "toggle_alt_speed" });
    });

    // Search & filter chips
    $("torrent-search").addEventListener("input", (e) => {
      state.search = e.target.value;
      renderTorrents();
    });

    $("filter-strip").addEventListener("click", (e) => {
      const chip = e.target.closest(".filter-chip");
      if (!chip) return;
      state.filter = chip.getAttribute("data-filter") || "all";
      document.querySelectorAll(".filter-chip").forEach((c) => c.classList.remove("active"));
      chip.classList.add("active");
      renderTorrents();
    });

    // Tap torrent card
    $("torrent-list").addEventListener("click", (e) => {
      const card = e.target.closest(".torrent-card");
      if (!card) return;
      const hash = card.getAttribute("data-hash");
      if (hash) openDetailSheet(hash);
    });

    // Sheet close & tabs
    $("sheet-close").addEventListener("click", closeDetailSheet);
    {
      const bd = $("detail-backdrop");
      let downOnBd = false;
      bd.addEventListener("pointerdown", (e) => {
        downOnBd = (e.target === bd);
      });
      bd.addEventListener("click", (e) => {
        if (downOnBd && e.target === bd) closeDetailSheet();
        downOnBd = false;
      });
    }

    document.querySelectorAll(".sheet-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        state.detailTab = tab.getAttribute("data-stab");
        document.querySelectorAll(".sheet-tab").forEach((b) => {
          b.classList.remove("active");
          b.setAttribute("aria-selected", "false");
        });
        tab.classList.add("active");
        tab.setAttribute("aria-selected", "true");
        renderDetailSheet();
      });
    });

    // Sheet action buttons
    $("act-resume").addEventListener("click", () => {
      if (state.selectedHash) {
        const h = state.selectedHash;
        sendStormAction({ action: "resume", hashes: [h] });
        showToast(tr("toast_resumed", "Resumed"), false, {
          onUndo: () => sendStormAction({ action: "pause", hashes: [h] }),
          undoLabel: tr("toast_undo", "Undo"),
        });
      }
    });
    $("act-pause").addEventListener("click", () => {
      if (state.selectedHash) {
        const h = state.selectedHash;
        sendStormAction({ action: "pause", hashes: [h] });
        showToast(tr("toast_paused", "Paused"), false, {
          onUndo: () => sendStormAction({ action: "resume", hashes: [h] }),
          undoLabel: tr("toast_undo", "Undo"),
        });
      }
    });
    $("act-recheck").addEventListener("click", () => {
      if (state.selectedHash) sendStormAction({ action: "recheck", hashes: [state.selectedHash] });
    });
    $("act-delete").addEventListener("click", () => {
      $("delete-with-files").checked = false;
      $("delete-confirm-box").classList.remove("hidden");
    });
    $("delete-cancel").addEventListener("click", () => {
      $("delete-confirm-box").classList.add("hidden");
    });
    $("delete-confirm").addEventListener("click", async () => {
      if (!state.selectedHash) return;
      const delFiles = $("delete-with-files").checked;
      await sendStormAction({
        action: "delete",
        hashes: [state.selectedHash],
        delete_files: delFiles
      });
      closeDetailSheet();
      showToast(tr("toast_removed"));
    });

    $("media-player-close").addEventListener("click", stopMediaPlayer);

    // Sheet body delegated events (file priority checkbox & stream player)
    $("sheet-body").addEventListener("change", (e) => {
      const cb = e.target.closest(".js-file-prio");
      if (!cb || !state.selectedHash) return;
      const idx = Number(cb.getAttribute("data-idx"));
      const prio = cb.checked ? 1 : 0;
      sendStormAction({
        action: "file_prio",
        hash: state.selectedHash,
        file_ids: [idx],
        priority: prio
      });
    });

    $("sheet-body").addEventListener("click", (e) => {
      const btn = e.target.closest(".js-stream-play");
      if (!btn || !state.selectedHash) return;
      playMediaStream(
        state.selectedHash,
        Number(btn.getAttribute("data-idx")),
        btn.getAttribute("data-name") || "Media",
        btn.getAttribute("data-kind") || "video"
      );
    });

    // Add Torrent view
    $("add-file-input").addEventListener("change", (e) => {
      handlePickedFile(e.target.files?.[0] || null);
    });
    $("add-file-clear").addEventListener("click", () => {
      $("add-file-input").value = "";
      handlePickedFile(null);
    });
    $("inspect-all").addEventListener("click", () => {
      document.querySelectorAll(".js-inspect-check").forEach((c) => {
        c.checked = true;
      });
    });
    $("inspect-none").addEventListener("click", () => {
      document.querySelectorAll(".js-inspect-check").forEach((c) => {
        c.checked = false;
      });
    });
    $("btn-submit-add").addEventListener("click", submitAddTorrent);

    // Settings view
    $("set-language").addEventListener("change", (e) => {
      const lang = e.target.value;
      applyLanguage(lang);
      saveSettingsPatch({ language: lang });
    });

    $("theme-grid").addEventListener("click", (e) => {
      const btn = e.target.closest(".theme-btn");
      if (!btn) return;
      const theme = btn.getAttribute("data-theme");
      const accent = state.appState?.settings?.accent || "#8B5CF6";
      applyThemeAndAccent(theme, accent);
      saveSettingsPatch({ theme });
    });

    $("accent-grid").addEventListener("click", (e) => {
      const btn = e.target.closest(".accent-btn");
      if (!btn) return;
      const accent = btn.getAttribute("data-accent");
      const theme = state.appState?.settings?.theme || "midnight";
      applyThemeAndAccent(theme, accent);
      saveSettingsPatch({ accent });
    });

    const fGrid = $("font-grid");
    if (fGrid) {
      fGrid.addEventListener("click", (e) => {
        const btn = e.target.closest(".font-btn");
        if (!btn) return;
        const font = btn.getAttribute("data-font");
        if (!font) return;
        if (state.appState && state.appState.settings) {
          state.appState.settings.font = font;
        }
        applyFont(font);
        saveSettingsPatch({ font });
      });
    }

    $("mob-icon-pack-grid")?.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-mob-pack]");
      if (!btn) return;
      const icon_pack = btn.getAttribute("data-mob-pack");
      if (state.appState?.settings) state.appState.settings.icon_pack = icon_pack;
      document.body.setAttribute("data-icon-pack", icon_pack);
      renderSettingsPickers();
      saveSettingsPatch({ icon_pack });
    });

    $("mob-layout-view-grid")?.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-mob-view]");
      if (!btn) return;
      const layout_view = btn.getAttribute("data-mob-view");
      if (state.appState?.settings) state.appState.settings.layout_view = layout_view;
      document.body.setAttribute("data-layout-view", layout_view);
      renderSettingsPickers();
      saveSettingsPatch({ layout_view });
    });

    $("set-mob-glass-blur")?.addEventListener("input", (e) => {
      syncMobRangeFill(e.target);
      const glass_blur = Math.max(0, Math.min(28, Number.isFinite(Number(e.target.value)) ? Math.round(Number(e.target.value)) : 18));
      document.documentElement.style.setProperty("--st-glass-blur", `${glass_blur}px`);
      const lbl = $("lbl-mob-glass-blur");
      if (lbl) lbl.textContent = `${glass_blur} px`;
    });
    $("set-mob-glass-blur")?.addEventListener("change", (e) => {
      const glass_blur = Math.max(0, Math.min(28, Number.isFinite(Number(e.target.value)) ? Math.round(Number(e.target.value)) : 18));
      if (state.appState?.settings) state.appState.settings.glass_blur = glass_blur;
      document.documentElement.style.setProperty("--st-glass-blur", `${glass_blur}px`);
      const lbl = $("lbl-mob-glass-blur");
      if (lbl) lbl.textContent = `${glass_blur} px`;
      saveSettingsPatch({ glass_blur });
    });
    $("set-mob-glass-enabled")?.addEventListener("change", (e) => {
      const glass_enabled = Boolean(e.target.checked);
      if (state.appState?.settings) state.appState.settings.glass_enabled = glass_enabled;
      document.body.classList.toggle("st-no-glass", !glass_enabled);
      saveSettingsPatch({ glass_enabled });
    });
    $("set-mob-dot-grid")?.addEventListener("change", (e) => {
      const dot_grid_enabled = Boolean(e.target.checked);
      if (state.appState?.settings) state.appState.settings.dot_grid_enabled = dot_grid_enabled;
      document.body.classList.toggle("st-no-dots", !dot_grid_enabled);
      saveSettingsPatch({ dot_grid_enabled });
    });

    $("set-mob-reduced-motion")?.addEventListener("change", (e) => {
      const reduced_motion = Boolean(e.target.checked);
      if (state.appState?.settings) state.appState.settings.reduced_motion = reduced_motion;
      document.body.classList.toggle("reduced-motion", reduced_motion);
      saveSettingsPatch({ reduced_motion });
    });

    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        const tabBtn = document.querySelector('.bottom-nav .nav-btn[data-tab="torrents"]');
        if (tabBtn) tabBtn.click();
        const searchEl = $("torrent-search");
        if (searchEl) {
          searchEl.focus();
          searchEl.select();
        }
        return;
      }
      if (e.key !== "Escape" || e._stormEscHandled) return;
      const resetMod = $("mobileResetModal");
      if (resetMod && !resetMod.classList.contains("hidden")) {
        resetMod.classList.add("hidden");
        e.preventDefault();
        return;
      }
      const exitMod = $("exitConfirmModal");
      if (exitMod && !exitMod.classList.contains("hidden")) {
        exitMod.classList.add("hidden");
        e.preventDefault();
        return;
      }
      const pcMod = $("pcConnectModal");
      if (pcMod && !pcMod.classList.contains("hidden")) {
        closePcConnectModal();
        e.preventDefault();
        return;
      }
      const detBd = $("detail-backdrop");
      if (detBd && !detBd.classList.contains("hidden")) {
        closeDetailSheet();
        e.preventDefault();
        return;
      }
      if (window.__stormMobileBack && window.__stormMobileBack()) {
        e.preventDefault();
      }
    });

    // Mode Toggle Switch & PC Connect Modal
    $("btn-mode-phone")?.addEventListener("click", () => {
      if (state.mode !== "phone") activateMode("phone");
    });
    $("btn-mode-pc")?.addEventListener("click", () => {
      if (state.mode !== "pc") activateMode("pc");
    });
    $("btn-pc-switch")?.addEventListener("click", () => openPcConnectModal("lan"));
    $("btn-pc-disconnect")?.addEventListener("click", () => activateMode("phone"));

    $("pc-modal-foot-close")?.addEventListener("click", closePcConnectModal);
    {
      const pcBd = $("pcConnectModal");
      if (pcBd) {
        let downOnPcBd = false;
        pcBd.addEventListener("pointerdown", (e) => { downOnPcBd = (e.target === pcBd); });
        pcBd.addEventListener("click", (e) => {
          if (downOnPcBd && e.target === pcBd) closePcConnectModal();
          downOnPcBd = false;
        });
      }
    }

    document.querySelectorAll(".pc-tab").forEach((tabBtn) => {
      tabBtn.addEventListener("click", () => switchPcTab(tabBtn.getAttribute("data-pctab") || "lan"));
    });

    $("btn-pc-scan-lan")?.addEventListener("click", scanLanPcs);
    $("pc-lan-list")?.addEventListener("click", (e) => {
      const btn = e.target.closest(".js-lan-connect");
      if (btn) {
        const idx = Number(btn.getAttribute("data-lan-idx"));
        const pc = state.discoveredPcs[idx];
        if (!pc) return;
        const ip = pc.lan_ip || pc.ip || "";
        const port = pc.web_port || pc.port || 18090;
        const url = pc.url || (ip ? `http://${ip}:${port}` : "");
        if (pc.auth_required) {
          const pinRow = document.querySelector(`[data-lan-pin-row="${idx}"]`);
          if (pinRow) {
            pinRow.classList.remove("hidden");
            pinRow.querySelector(".js-lan-pin-input")?.focus();
          }
          return;
        }
        submitRemoteConnect({
          method: "lan",
          host_name: pc.host_name || pc.name || ip,
          lan_ip: ip,
          web_port: port,
          url,
          name: pc.host_name || pc.name || ip
        });
        return;
      }
      const subBtn = e.target.closest(".js-lan-pin-submit");
      if (subBtn) {
        const idx = Number(subBtn.getAttribute("data-lan-idx"));
        const pc = state.discoveredPcs[idx];
        if (!pc) return;
        const card = subBtn.closest(".pc-item-card");
        const pinVal = card?.querySelector(".js-lan-pin-input")?.value.trim() || "";
        const ip = pc.lan_ip || pc.ip || "";
        const port = pc.web_port || pc.port || 18090;
        const url = pc.url || (ip ? `http://${ip}:${port}` : "");
        submitRemoteConnect({
          method: "lan",
          host_name: pc.host_name || pc.name || ip,
          lan_ip: ip,
          web_port: port,
          url,
          code: pinVal,
          pin: pinVal,
          name: pc.host_name || pc.name || ip
        });
      }
    });

    $("btn-pc-qr-camera")?.addEventListener("click", startBrowserQrCamera);
    $("btn-pc-qr-cam-stop")?.addEventListener("click", stopQrCamera);
    $("btn-pc-qr-gallery")?.addEventListener("click", handleQrGalleryPick);
    $("pc-qr-file-input")?.addEventListener("change", async (e) => {
      const file = e.target.files?.[0];
      e.target.value = "";
      if (!file) return;
      if (typeof window.BarcodeDetector !== "function" || typeof createImageBitmap !== "function") {
        showPcConnectError(tr("pc_test_fail"));
        return;
      }
      try {
        const bmp = await createImageBitmap(file);
        const det = new window.BarcodeDetector({ formats: ["qr_code"] });
        const codes = await det.detect(bmp);
        if (codes && codes.length > 0 && codes[0].rawValue) {
          window.__stormOnQrScanned(codes[0].rawValue);
        } else {
          showPcConnectError(tr("pc_test_fail"));
        }
      } catch (_) {
        showPcConnectError(tr("pc_test_fail"));
      }
    });
    $("btn-pc-qr-connect")?.addEventListener("click", () => {
      const raw = $("pc-qr-paste")?.value.trim() || "";
      if (!raw) {
        showPcConnectError(tr("pc_test_fail"));
        return;
      }
      const parsed = parseQrPayload(raw);
      submitRemoteConnect({ method: "qr", ...parsed });
    });

    $("btn-pc-code-connect")?.addEventListener("click", () => {
      const url = $("pc-code-url")?.value.trim() || "";
      const code = $("pc-code-pin")?.value.trim() || "";
      const name = $("pc-code-name")?.value.trim() || "";
      if (!code) {
        showPcConnectError(tr("pc_test_fail"));
        return;
      }
      submitRemoteConnect({
        method: "pair_code",
        url,
        address: url,
        code,
        pin: code,
        name: name || url
      });
    });

    $("pc-manual-auth")?.addEventListener("change", (e) => {
      const mode = e.target.value;
      $("pc-manual-code-wrap")?.classList.toggle("hidden", mode !== "code");
      $("pc-manual-pass-wrap")?.classList.toggle("hidden", mode !== "password");
    });
    $("btn-pc-manual-connect")?.addEventListener("click", () => {
      const url = $("pc-manual-url")?.value.trim() || "";
      const name = $("pc-manual-name")?.value.trim() || "";
      const authMode = $("pc-manual-auth")?.value || "none";
      const code = $("pc-manual-code")?.value.trim() || "";
      const username = $("pc-manual-user")?.value.trim() || "";
      const password = $("pc-manual-pass")?.value || "";
      if (!url) {
        showPcConnectError(tr("pc_test_fail"));
        return;
      }
      submitRemoteConnect({
        method: "manual",
        url,
        name: name || url,
        auth_mode: authMode,
        code: authMode === "code" ? code : "",
        pin: authMode === "code" ? code : "",
        username: authMode === "password" ? username : "",
        password: authMode === "password" ? password : ""
      });
    });

    $("pc-saved-list")?.addEventListener("click", (e) => {
      const connBtn = e.target.closest(".js-profile-connect");
      if (connBtn) {
        const id = connBtn.getAttribute("data-id");
        const prof = state.remoteProfiles.find((x) => x.id === id);
        if (prof) {
          closePcConnectModal();
          activateMode("pc", prof);
        }
        return;
      }
      const pingBtn = e.target.closest(".js-profile-ping");
      if (pingBtn) {
        pingRemoteProfile(pingBtn.getAttribute("data-id"));
        return;
      }
      const delBtn = e.target.closest(".js-profile-delete");
      if (delBtn) {
        deleteRemoteProfile(delBtn.getAttribute("data-id"));
      }
    });

    // Exit Confirmation Modal
    $("btn-exit-cancel")?.addEventListener("click", closeExitConfirmModal);
    $("btn-exit-confirm")?.addEventListener("click", () => {
      closeExitConfirmModal();
      if (window.StormAndroid && typeof window.StormAndroid.confirmExit === "function") {
        window.StormAndroid.confirmExit();
      } else if (window.StormAndroid && typeof window.StormAndroid.exitApp === "function") {
        window.StormAndroid.exitApp();
      } else {
        window.close();
      }
    });
    {
      const exBd = $("exitConfirmModal");
      if (exBd) {
        let downOnExBd = false;
        exBd.addEventListener("pointerdown", (e) => { downOnExBd = (e.target === exBd); });
        exBd.addEventListener("click", (e) => {
          if (downOnExBd && e.target === exBd) closeExitConfirmModal();
          downOnExBd = false;
        });
      }
    }

    ["set-dl-limit", "set-ul-limit", "set-alt-dl-limit", "set-alt-ul-limit", "set-alt-enabled"].forEach(
      (id) => {
        $(id).addEventListener("input", () => {
          state.settingsDirty = true;
        });
      }
    );

    $("btn-save-settings").addEventListener("click", () => {
      saveSettingsPatch({
        dl_limit_kib: Math.max(0, Math.round(Number($("set-dl-limit").value) || 0)),
        up_limit_kib: Math.max(0, Math.round(Number($("set-ul-limit").value) || 0)),
        alt_dl_limit_kib: Math.max(0, Math.round(Number($("set-alt-dl-limit").value) || 0)),
        alt_up_limit_kib: Math.max(0, Math.round(Number($("set-alt-ul-limit").value) || 0)),
        alt_speed_enabled: $("set-alt-enabled").checked
      }, { clearDirty: true });
    });

    const resetModal = $("mobileResetModal");
    $("btn-reset-settings")?.addEventListener("click", () => {
      if (resetModal) resetModal.classList.remove("hidden");
    });
    $("btn-reset-cancel")?.addEventListener("click", () => {
      if (resetModal) resetModal.classList.add("hidden");
    });
    $("btn-reset-confirm")?.addEventListener("click", async () => {
      if (resetModal) resetModal.classList.add("hidden");
      try {
        const res = await apiFetch("/api/storm/reset-settings", { method: "POST" });
        if (!res.ok) { showToast(tr("toast_error"), true); return; }
        const data = await res.json();
        if (data.settings && state.appState) {
          state.appState.settings = data.settings;
          applyLanguage(data.settings.language);
          applyThemeAndAccent(data.settings.theme, data.settings.accent, data.settings.font, data.settings);
          syncSettingsInputs(data.settings);
          state.settingsDirty = false;
        }
        showToast(tr("reset_settings_done", "Settings reset to defaults"));
      } catch (e) {
        if (e.message !== "AUTH_REQUIRED") showToast(tr("toast_error"), true);
      }
    });

    $("btn-minerva-sync").addEventListener("click", async () => {
      try {
        const res = await apiFetch("/api/storm/minerva/sync", { method: "POST" });
        const payload = await res.json().catch(() => null);
        const minUrl = (payload && (payload.minerva_url || payload.url)) || state.appState?.settings?.minerva_url || "http://127.0.0.1:3800";
        if (!res.ok || (payload && !payload.connected && payload.ok === false)) {
          const errStatus = payload || {
            connected: false,
            url: minUrl,
            error_code: "http_error",
            status_code: res.status
          };
          if (state.appState) {
            state.appState.minerva = Object.assign({}, state.appState.minerva || {}, errStatus);
          }
          renderMinervaStatus(errStatus);
          showToast(formatMinervaError(errStatus.error_code, minUrl, errStatus.status_code ?? res.status, errStatus.error || errStatus.message), true);
          return;
        }
        const status = payload || { connected: true, url: minUrl };
        if (state.appState) {
          state.appState.minerva = Object.assign({}, state.appState.minerva || {}, status);
        }
        renderMinervaStatus(status);
        const okMsg = tr("minervaConnectedTo").replace(/\{url\}/g, minUrl) + (status.version ? ` (${status.version})` : "");
        showToast(okMsg || tr("toast_minerva_ok"));
      } catch (e) {
        if (e.message !== "AUTH_REQUIRED") {
          const minUrl = state.appState?.minerva?.url || state.appState?.settings?.minerva_url || "http://127.0.0.1:3800";
          const errMsg = formatMinervaError("network_error", minUrl, null, e && e.message);
          renderMinervaStatus({ connected: false, url: minUrl, error_code: "network_error", error: e && e.message });
          showToast(errMsg, true);
        }
      }
    });

    window.addEventListener("resize", () => {
      if (state.selectedHash && state.detailData && state.detailTab === "info") {
        const d = state.detailData;
        const liveT = (state.appState?.torrents || []).find((x) => x.hash === d.torrent?.hash);
        const t = liveT ? Object.assign({}, d.torrent || {}, liveT) : (d.torrent || {});
        const mode = d.piece_map_mode || (String(t.state || "").toLowerCase().includes("checking") ? "checking" : (Array.isArray(d.piece_states) && d.piece_states.length > 0 ? "exact" : "estimated"));
        drawMobilePieceMap($("mobile-piece-map-canvas"), d.piece_states, t.progress || 0, mode);
      }
    });

    // Login form
    document.querySelectorAll(".mode-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        state.loginMode = tab.getAttribute("data-mode");
        document.querySelectorAll(".mode-tab").forEach((t) => t.classList.remove("active"));
        tab.classList.add("active");
        $("login-pass-fields").classList.toggle("hidden", state.loginMode !== "password");
        $("login-pin-fields").classList.toggle("hidden", state.loginMode !== "pin");
        $("login-error").classList.add("hidden");
      });
    });

    $("login-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      const params = new URLSearchParams();
      if (state.loginMode === "pin") {
        params.set("pin", $("login-pin").value);
      } else {
        params.set("username", $("login-username").value);
        params.set("password", $("login-password").value);
      }

      try {
        const res = await fetch(resolveApiUrl("/api/v2/auth/login"), {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/x-www-form-urlencoded" },
          body: params.toString()
        });
        const text = (await res.text()).trim();
        if (res.ok && text === "Ok.") {
          $("login-error").classList.add("hidden");
          $("login-password").value = "";
          $("login-pin").value = "";
          showLoginOverlay(false);
          const ok = await fetchFullState();
          if (ok) connectSse();
        } else {
          $("login-error").textContent = mtr("login_failed");
          $("login-error").classList.remove("hidden");
        }
      } catch (_) {
        $("login-error").textContent = tr("toast_error");
        $("login-error").classList.remove("hidden");
      }
    });

    $("btn-logout").addEventListener("click", async () => {
      await fetch(resolveApiUrl("/api/v2/auth/logout"), { method: "POST", credentials: "same-origin" }).catch(() => {});
      showLoginOverlay(true);
    });
  }

  // STORM PRISM (5.0.0, Law 82 / G-UNIVERSAL-THEMED-CONTEXT-MENUS / DEF-034)
  const StormContextMenu = (function () {
    const ICONS = {
      copy: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" stroke="var(--ico-sky)" fill="var(--ico-sky)" fill-opacity="0.22"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" stroke="var(--ico-cyan)"/></svg>',
      paste: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2" stroke="var(--ico-emerald)" fill="var(--ico-emerald)" fill-opacity="0.22"/><rect x="8" y="2" width="8" height="4" rx="1" stroke="var(--ico-teal)"/></svg>',
      selectAll: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2" stroke="var(--ico-violet)" fill="var(--ico-violet)" fill-opacity="0.22"/><path d="M8 12h8M12 8v8" stroke="var(--ico-indigo)"/></svg>',
      refresh: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8" stroke="var(--ico-sky)"/><path d="M21 3v5h-5" stroke="var(--ico-cyan)"/></svg>',
      theme: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2a10 10 0 0 0 0 20c1.1 0 2-.9 2-2v-.5c0-.6.4-1 1-1h2a5 5 0 0 0 0-10H12" stroke="var(--ico-violet)" fill="var(--ico-violet)" fill-opacity="0.22"/><circle cx="13.5" cy="6.5" r="1" fill="var(--ico-pink)" stroke="none"/><circle cx="8.5" cy="7.5" r="1" fill="var(--ico-amber)" stroke="none"/><circle cx="6.5" cy="12.5" r="1" fill="var(--ico-emerald)" stroke="none"/></svg>',
      settings: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3" stroke="var(--ico-cyan)" fill="var(--ico-cyan)" fill-opacity="0.26"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1 1.51 1H21a2 2 0 1 1 0 4h-.09c-.74 0-1.25.4-1.51 1z" stroke="var(--ico-violet)" fill="var(--ico-violet)" fill-opacity="0.18"/></svg>',
      add: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9" stroke="var(--ico-emerald)" fill="var(--ico-emerald)" fill-opacity="0.22"/><path d="M12 8v8M8 12h8" stroke="var(--ico-teal)"/></svg>',
      stats: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="12.5" width="4" height="7" rx="1" stroke="var(--ico-sky)" fill="var(--ico-sky)" fill-opacity="0.24"/><rect x="10" y="4.5" width="4" height="15" rx="1" stroke="var(--ico-emerald)" fill="var(--ico-emerald)" fill-opacity="0.24"/><rect x="16" y="9" width="4" height="10.5" rx="1" stroke="var(--ico-violet)" fill="var(--ico-violet)" fill-opacity="0.24"/></svg>',
      play: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="6 4.5 18.6 12 6 19.5 6 4.5" stroke="var(--ico-emerald)" fill="var(--ico-emerald)" fill-opacity="0.24"/></svg>',
      pause: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4.5" width="4" height="15" rx="1.2" stroke="var(--ico-amber)" fill="var(--ico-amber)" fill-opacity="0.24"/><rect x="14" y="4.5" width="4" height="15" rx="1.2" stroke="var(--ico-orange)" fill="var(--ico-orange)" fill-opacity="0.24"/></svg>',
      info: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10" stroke="var(--ico-sky)" fill="var(--ico-sky)" fill-opacity="0.20"/><line x1="12" y1="16" x2="12" y2="12" stroke="var(--ico-cyan)"/><line x1="12" y1="8" x2="12.01" y2="8" stroke="var(--ico-cyan)"/></svg>',
      close: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="6" x2="6" y2="18" stroke="var(--ico-rose)"/><line x1="6" y1="6" x2="18" y2="18" stroke="var(--ico-orange)"/></svg>',
      trash: '<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6" stroke="var(--ico-orange)"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2" stroke="var(--ico-orange)"/><path d="M19 6l-1 13a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" stroke="var(--ico-rose)" fill="var(--ico-rose)" fill-opacity="0.22"/><path d="M10 10.5v6.5M14 10.5v6.5" stroke="var(--ico-rose)"/></svg>'
    };

    function safeCopy(text) {
      const val = String(text || "");
      if (!val) return;
      try {
        if (window.StormAndroid && typeof window.StormAndroid.copyText === "function") {
          window.StormAndroid.copyText(val);
        }
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(val).catch((err) => {
            console.warn("[StormContextMenu:copy]", err);
          });
        }
        showToast(tr("toast_copied", "Copied"));
      } catch (err) {
        console.warn("[StormContextMenu:copy]", err);
      }
    }

    function createContextMenu(opts) {
      const cfg = opts || {};
      const hostEl = cfg.hostEl || document.body;
      let menuEl = hostEl.querySelector(":scope > .storm-ctx-menu");
      if (!menuEl) {
        menuEl = document.createElement("div");
        menuEl.className = "storm-ctx-menu";
        menuEl.setAttribute("role", "menu");
        menuEl.setAttribute("aria-label", tr("ctx_menu_aria", "Context menu"));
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
        menuEl.setAttribute("aria-label", tr("ctx_menu_aria", "Context menu"));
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
          setSafeHtml(ico, ICONS[it.icon] || ICONS.info);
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
      }

      function handleContextMenu(e) {
        lastTriggerEl = document.activeElement;
        const resolved = typeof cfg.resolve === "function" ? cfg.resolve(e.target, e) : null;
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

    return { ICONS, safeCopy, createContextMenu, bindUniversalContextMenus: createContextMenu };
  })();

  function cycleMobileTheme() {
    const cur = normalizeMobileTheme((state.appState && state.appState.settings && state.appState.settings.theme) || "midnight");
    const list = (window.STORM_THEMES || []).map((t) => String(t.id || "").toLowerCase()).filter(Boolean);
    const themes = list.length ? list : [
      "day", "night", "midnight", "dream", "elements", "gothic", "energy", "blade", "electro", "fantasy", "cyberpunk_2077", "warhammer_40k", "city"
    ];
    const idx = themes.indexOf(cur);
    const next = themes[(idx + 1 + themes.length) % themes.length] || "day";
    const accent = (state.appState && state.appState.settings && state.appState.settings.accent) || "#8B5CF6";
    if (state.appState && state.appState.settings) state.appState.settings.theme = next;
    applyThemeAndAccent(next, accent);
    saveSettingsPatch({ theme: next });
  }

  function resolveMobileContextMenu(target) {
    const el = target && target.nodeType === 1 ? target : null;
    if (el && el.closest("input, textarea, select, [contenteditable='true']")) {
      const inp = el.closest("input, textarea, select, [contenteditable='true']");
      const writable = inp.tagName !== "SELECT" && !inp.readOnly && !inp.disabled;
      return {
        header: tr("ctx_zone_input", "Input field"),
        items: [
          { label: tr("ctx_copy_text", "Copy text"), icon: "copy", action: () => StormContextMenu.safeCopy(inp.value || inp.textContent || "") },
          {
            label: tr("ctx_paste", "Paste"),
            icon: "paste",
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
          { label: tr("ctx_select_all", "Select all"), icon: "selectAll", action: () => { if (typeof inp.select === "function") inp.select(); } },
          { sep: true },
          {
            label: tr("ctx_clear_field", "Clear field"),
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
    const tCard = el && el.closest(".torrent-card[data-hash]");
    if (tCard) {
      const hash = tCard.getAttribute("data-hash");
      const nameEl = tCard.querySelector(".tc-name, .t-name, .torrent-name");
      const nameTxt = nameEl ? nameEl.textContent.trim() : hash;
      return {
        header: tr("ctx_zone_table", "Torrent"),
        items: [
          { label: tr("ctx_open_stats", "Details"), icon: "info", action: () => openDetailSheet(hash) },
          { label: tr("resume_torrent", "Resume"), icon: "play", action: () => sendStormAction({ action: "resume", hashes: [hash] }) },
          { label: tr("pause_torrent", "Pause"), icon: "pause", action: () => sendStormAction({ action: "pause", hashes: [hash] }) },
          { sep: true },
          { label: tr("ctx_copy_text", "Copy text"), icon: "copy", action: () => StormContextMenu.safeCopy(nameTxt) }
        ]
      };
    }
    if (el && el.closest(".bottom-nav, .mode-switch-bar, .filter-strip, .nav-btn, .mode-pill, .sheet-tabs, .pc-tabs")) {
      return {
        header: tr("ctx_zone_nav", "Navigation"),
        items: [
          { label: tr("ctx_add_torrent", "Add torrent"), icon: "add", action: () => switchTab("add") },
          { label: tr("ctx_open_stats", "Open statistics"), icon: "stats", action: () => switchTab("stats") },
          { label: tr("ctx_open_settings", "Open settings"), icon: "settings", action: () => switchTab("settings") },
          { sep: true },
          { label: tr("ctx_switch_theme", "Switch theme"), icon: "theme", action: () => cycleMobileTheme() }
        ]
      };
    }
    if (el && el.closest("#view-settings, .st-toggle-card, .toggle-row")) {
      const row = el.closest(".st-toggle-card, .toggle-row") || el;
      const txt = String(row.innerText || row.textContent || "").replace(/\s+/g, " ").trim().slice(0, 140);
      return {
        header: tr("ctx_zone_settings", "Settings"),
        items: [
          { label: tr("ctx_copy_text", "Copy text"), icon: "copy", disabled: !txt, action: () => StormContextMenu.safeCopy(txt) },
          { label: tr("ctx_switch_theme", "Switch theme"), icon: "theme", action: () => cycleMobileTheme() },
          { sep: true },
          { label: tr("ctx_reset_focus", "Clear focus"), icon: "close", action: () => { if (document.activeElement && document.activeElement.blur) document.activeElement.blur(); } }
        ]
      };
    }
    const isAbout = Boolean(el && el.closest(".mobile-about-card"));
    const sel = String(window.getSelection ? window.getSelection() : "").trim();
    return {
      header: isAbout ? tr("ctx_zone_about", "About") : tr("ctx_zone_workspace", "STORM PRISM"),
      items: [
        { label: tr("ctx_copy_selection", "Copy selection"), icon: "copy", disabled: !sel, action: () => StormContextMenu.safeCopy(sel) },
        { label: tr("ctx_add_torrent", "Add torrent"), icon: "add", action: () => switchTab("add") },
        { label: tr("ctx_open_settings", "Open settings"), icon: "settings", action: () => switchTab("settings") },
        { sep: true },
        { label: tr("ctx_switch_theme", "Switch theme"), icon: "theme", action: () => cycleMobileTheme() },
        { label: tr("ctx_refresh_view", "Refresh view"), icon: "refresh", action: () => fetchFullState() }
      ]
    };
  }

  document.addEventListener("DOMContentLoaded", () => {
    if (window.STORM_PRISM) {
      if (window.StormModalStack && typeof window.StormModalStack.installGlobalEscapeListener === "function") window.StormModalStack.installGlobalEscapeListener();
      if (window.STORM_PRISM.CrashShield) window.STORM_PRISM.CrashShield.install();
      if (window.STORM_PRISM.EcoPerf) window.STORM_PRISM.EcoPerf.setTier("full");
      if (window.STORM_PRISM.Tooltip) window.STORM_PRISM.Tooltip.bind(document);
      if (window.STORM_PRISM.KeyboardNav) window.STORM_PRISM.KeyboardNav.ensureSkipLink("mainContent");
      if (window.STORM_PRISM.SiteShield && typeof window.STORM_PRISM.SiteShield.init === "function") {
        window.STORM_PRISM.SiteShield.init({ hostEl: document.documentElement, allowAppSave: false });
      }
    }
    const langSel = $("set-language");
    if (langSel) langSel.addEventListener("change", syncMobileLangFlag);
    const mainSc = $("mainContent");
    if (mainSc) {
      let scrollRaf = 0;
      mainSc.addEventListener("scroll", () => {
        if (state._lastMobFiltered && state._lastMobFiltered.length > MOB_VIRTUAL_THRESHOLD && !scrollRaf) {
          scrollRaf = requestAnimationFrame(() => { scrollRaf = 0; renderTorrents(); });
        }
      }, { passive: true });
    }
    document.addEventListener("visibilitychange", () => {
      if (document.hidden) {
        if (state.detailTimer) { clearInterval(state.detailTimer); state.detailTimer = null; }
      } else if (state.selectedHash) {
        fetchDetail();
        if (!state.detailTimer) {
          state.detailTimer = setInterval(() => { if (!document.hidden && state.selectedHash) fetchDetail(); }, 2000);
        }
      }
    });
    applyMobilePrismIcons(document.body.getAttribute("data-icon-pack"));
    mobileUniversalCtx = StormContextMenu.createContextMenu({
      hostEl: document.body,
      listenTarget: document,
      resolve: resolveMobileContextMenu
    });
    window.StormContextMenu = StormContextMenu;
    if (window.StormMonolith) window.StormMonolith.ContextMenu = StormContextMenu;
    bootstrap();
    syncMobileLangFlag();
  });
})();
