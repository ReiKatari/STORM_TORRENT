<p align="center">
  <img src="assets/icon.png" alt="STORM TORRENT" width="128" height="128"/>
</p>

<h1 align="center">STORM TORRENT</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-Native-8b5cf6?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/librqbit-Engine-06b6d4?style=for-the-badge" alt="librqbit"/>
  <img src="https://img.shields.io/badge/WebView2-Edge-3b82f6?style=for-the-badge" alt="WebView2"/>
  <img src="https://img.shields.io/badge/Axum-Tokio-10b981?style=for-the-badge" alt="Axum Tokio"/>
  <img src="https://img.shields.io/badge/MSE%2FPE-Encryption-f59e0b?style=for-the-badge" alt="MSE/PE Encryption"/>
  <img src="https://img.shields.io/badge/Windows-Desktop-6366f1?style=for-the-badge" alt="Windows"/>
  <img src="https://img.shields.io/badge/Mobile-PWA-fb7185?style=for-the-badge" alt="Mobile PWA"/>
  <img src="https://img.shields.io/badge/Languages-16-ec4899?style=for-the-badge" alt="16 Languages"/>
</p>

## Описание

**STORM TORRENT** - сверхлегкий, быстрый и современный BitTorrent-клиент для Windows, созданный на языке **Rust** в единой дизайн-системе экосистемы **STORM**. Программа сочетает минимальное потребление оперативной памяти и процессора на огромных библиотеках, шифрование протокола **MSE/PE**, интеллектуальную фильтрацию **1G1R / 1GAR / DAT**, двустороннюю интеграцию со **STORM MINERVA**, удаленное управление со смартфона через встроенный **Mobile PWA**, интерактивное руководство на 16 языках и единый установщик Windows.

<details>
<summary><strong>Скриншоты интерфейса</strong></summary>

<p align="center">
  <img src="assets/screenshots/01_main.png" alt="Главное окно STORM TORRENT" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/02_settings.png" alt="Настройки STORM TORRENT" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/03_add_1g1r.png" alt="Добавление торрента и фильтрация 1G1R" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/04_stats.png" alt="Статистика STORM TORRENT" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/05_guide.png" alt="Интерактивное руководство STORM TORRENT" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/06_mobile.png" alt="Мобильный интерфейс STORM TORRENT" width="320"/>
</p>

</details>

## Происхождение и форки

**STORM TORRENT** является оригинальной разработкой **STORM TEAM**, созданной с нуля на Rust поверх модифицированного движка **`librqbit`** (с глобальным двухуровневым кэшем записи, разреженным отслеживанием фрагментов, шифрованием протокола MSE/PE, глобальными лимитами подключений и оптимизацией для NTFS Storage Spaces). Архитектура интерфейса, темы оформления, акценты, шрифты, системный трей, окно обновлений и единый установщик строго следуют общим стандартам экосистемы **STORM**.

## Описание технологического стека

- **Ядро Rust + `librqbit`**: асинхронный рантайм **Tokio** (автомасштабирование рабочих и блокирующих потоков), глобальный двухуровневый кэш записи (`Ram` и потоковый `StripeBuf`), разреженный `ChunkTracker`, фиксированная таблица блокировок фрагментов, чистая Rust-реализация шифрования **MSE/PE** (768-bit DH + RC4-drop1024), LRU-лимит открытых файлов в `FlatFilesystemStorage` и векторизованная запись на NTFS.
- **Настольная оболочка Windows**: **`tao`** и **`wry`** (Microsoft Edge WebView2), чистые системные заголовки на панели задач и в трее, динамическое меню системного трея, плавающий Win32 мини-виджет с графиком скорости, прогресс на панели задач, уведомления Windows Toast и сквозной Drag-and-Drop с поддержкой UIPI.
- **Веб-сервер и удаленный доступ**: встроенный **Axum** с аутентификацией (сравнение в постоянном времени, защита от перебора HTTP 429, ограничение сессий, политика CORS и CSP), REST API (`/api/v2/*` и `/api/storm/*`), SSE-поток событий, локальный HTTP-стриминг медиа и **Mobile PWA** по QR-коду.
- **Безопасность и надежность**: шифрование локальных секретов средствами Windows DPAPI, проверка HTTPS-хостов, SHA-256 и цифровой подписи Authenticode перед запуском обновлений, отсутствие сторонних CDN-запросов и телеметрии, защита от zip-бомб, симлинков и инъекций команд, а также атомарная запись конфигураций.
- **Установщик**: единый однофайловый установщик на **.NET Windows Forms** (`STORM INSTALLER`) с поддержкой 16 языков (включая RTL), 9 тем, 13 акцентов, чистых путей установки, UAC, тихой установки (`/S`), снятия ограничения `MAX_PATH`, правил брандмауэра Windows и ассоциаций `.torrent` / `magnet:`.

## Ключевые возможности

- **Сверхнизкое потребление ОЗУ и высокая скорость**: единый глобальный бюджет кэша записи, выгрузка сырых `.torrent`-метаданных на диск, `spawn_blocking` для записи и SHA-1, ограничение полуоткрытых подключений (`SynSent`) для стабильной работы через VPN и роутеры, а также **Turbo-профиль** для каналов высокой пропускной способности.
- **Полный контроль протокола**: поддержка **DHT**, **PEX**, **LSD**, **uTP**, **UPnP**, **MSE/PE** (`prefer` / `allow` / `require` / `disable`), **Web Seeds**, автоподписки на списки трекеров, **Fast-Resume** без повторных проверок, **VPN Kill Switch** с привязкой к интерфейсу, прокси **SOCKS5 / HTTP** и **IP-блоклист**.
- **Мастер добавления и 1G1R / 1GAR / DAT**: двухколоночное окно добавления `.torrent` и magnet-ссылок с деревом каталогов, переименованием файлов и папок двойным кликом, созданием папок, множественным перетаскиванием файлов и 7-флаговой фильтрацией (`Beta`, `Proto`, `Demo`, `Sample`, `Unlicensed`, `Pirate`, `BIOS`) со сверкой по DAT и локальным папкам.
- **Снимки задач (`.stormtasks`) и резервное копирование**: полное сохранение и живое восстановление всех задач, категорий, тегов, `.torrent`-файлов и битовых карт `.bitv` с переназначением дисков (например, после переустановки Windows), плюс экспорт и импорт настроек в `.zip`.
- **Создатель торрентов, RSS и автоматизация**: параллельное создание `.torrent`-файлов с автоподбором размера фрагмента, **RSS-ленты** с рекомендациями и правилами автозагрузки, расписание скорости **7x24**, **Игровой режим (Game Mode)**, автоперемещение, автораспаковка архивов, **Disk Guard**, живая телеметрия **Disk I/O** и расширенная статистика за все время.
- **Единый интерфейс, 16 языков и инструкция**: **9 тем оформления**, **13 акцентов**, **10 шрифтов** (с полным многоскриптовым каскадом без внешних CDN), **16 обязательных языков** по алфавиту на родном языке с поддержкой **RTL** (`ar`, `ur`), переносимые вкладки, квадратные чекбоксы без галочек, стилизованные ползунки, центрированные модальные списки и меню, послойный `Escape`, единое окно обновления с переключением зеркал (`GitHub` / `STORM GAMES WORLD`) и встроенное интерактивное руководство (`F1`).

## Поддерживаемые платформы и форматы

- **Операционная система**: Windows (64-bit, Microsoft Edge WebView2 Runtime).
- **Мобильный клиент**: любой современный браузер (iOS / Android) через встроенный Mobile PWA в локальной сети.
- **Форматы и протоколы**: `.torrent`, `magnet:`, `.stormtasks`, `.zip` / `.7z` (автораспаковка), `DAT` (XML / ClrMamePro), `RSS` / `Atom`, `DHT`, `PEX`, `LSD`, `uTP`, `MSE/PE`, `UPnP`, `SOCKS5` / `HTTP`, `IP-блоклисты`, WebUI REST API.
- **Локализация**: 16 языков в алфавитном порядке на родном языке (автовыбор языка ОС, RTL для арабского и урду).

## Установка и запуск

- **Стандартная установка (Windows)**: скачайте файл `Setup.exe` со страницы релизов GitHub или STORM GAMES WORLD и запустите мастер установки. Путь по умолчанию: `C:\Program Files\STORM TORRENT` (при обновлении поверх предыдущие настройки, категории, теги и задачи сохраняются автоматически). Тихая установка поддерживается ключом `/S`.
- **Портативная версия**: скачайте архив `Portable.zip`, распакуйте в любую папку и запустите `STORM TORRENT.exe`. При наличии файла-маркера `.portable` все данные хранятся локально в каталоге `data/` без записей в реестр Windows.
- **Опции установщика**: ярлыки на рабочем столе и в меню «Пуск», ассоциации `.torrent` и `magnet:`, правила брандмауэра Windows, снятие ограничения длины пути Windows `MAX_PATH` и регистрация сертификата `STORM SERTIFICATE`.
- **Горячие клавиши**:
  - `F1` - открыть интерактивное руководство
  - `Ctrl+O` - добавить `.torrent`-файл
  - `Ctrl+V` - вставить `magnet:`-ссылку
  - `Space` - поставить на паузу или возобновить выбранные задачи
  - `Delete` - удалить выбранные задачи
  - `Ctrl+A` - выделить все видимые задачи
  - `Esc` - закрыть верхнее открытое окно или меню

## Сборка из исходного кода

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release -j 4
```

## Благодарности

- **Программы и идеи**: классические открытые торрент-клиенты и спецификация WebUI REST API - за вдохновение для привычных сценариев управления загрузками.
- **Протоколы и форматы**: BitTorrent (BEP-3, BEP-5, BEP-9, BEP-10, BEP-11, BEP-14, BEP-19, BEP-29), MSE/PE, ClrMamePro / No-Intro / Redump DAT и RSS / Atom.
- **Технологии и библиотеки**: **`librqbit`**, Rust, `tokio`, `axum`, `tower-http`, `tao`, `wry`, `reqwest`, `serde`, `qrcode`, `sysinfo`, `zip`, `regex`, .NET Windows Forms и Microsoft Edge WebView2.
- **Интеграции и сервисы**: **STORM MINERVA** - за двустороннюю синхронизацию и верификацию коллекций.
- **Дизайн-система и стандарты**: **STORM LIMITS**, **STORM READER** и единый стандарт оформления экосистемы **STORM**.

## Локализация и описание на 16 языках

<details>
<summary>Deutsch</summary>

<div>

**Ultraschneller, ressourcensparender BitTorrent-Client in Rust für Windows**

- Geringer RAM-Verbrauch durch globalen zweistufigen Schreibcache, dünnbesetztes Piece-Tracking und LRU-Dateilimit
- MSE/PE-Protokollverschlüsselung, globale Verbindungslimits, VPN Kill Switch, SOCKS5/HTTP-Proxy und IP-Blockliste
- 1G1R/1GAR/DAT-Filter, `.torrent`-Ersteller, RSS-Auto-Download, Zeitplan 7x24, Spielmodus und `.stormtasks`-Snapshots
- 9 Themen, 13 Akzente, 10 Schriftarten, 16 Sprachen (inkl. RTL), interaktive Anleitung (`F1`) und Mobile PWA

Starten Sie `Setup.exe` (`C:\Program Files\STORM TORRENT`) oder entpacken Sie `Portable.zip` (`.portable` und `data/`).

</div>

</details>

<details>
<summary>English</summary>

<div>

**Ultra-lightweight, high-throughput Rust BitTorrent client for Windows**

- Minimal RAM and handle usage via shared dual-tier write cache, sparse chunk tracking, and LRU file handles
- Pure-Rust MSE/PE protocol encryption, global peer/half-open caps, VPN Kill Switch, SOCKS5/HTTP proxy, and IP blocklist
- 1G1R/1GAR/DAT filtering, parallel `.torrent` creator, RSS rules, 7x24 schedule, Game Mode, and `.stormtasks` snapshots
- 9 themes, 13 accents, 10 offline font stacks, 16 languages (with RTL), interactive guide (`F1`), and Mobile PWA

Run `Setup.exe` (default `C:\Program Files\STORM TORRENT`) or extract `Portable.zip` with `.portable` and local `data/`.

</div>

</details>

<details>
<summary>Español</summary>

<div>

**Cliente BitTorrent ultraligero y veloz en Rust para Windows**

- Bajo consumo de RAM mediante caché global de escritura, seguimiento disperso de fragmentos y límite LRU de archivos
- Cifrado MSE/PE, límites globales de conexión, VPN Kill Switch, proxy SOCKS5/HTTP y lista de bloqueo IP
- Filtros 1G1R/1GAR/DAT, creador de `.torrent`, RSS automático, horario 7x24, modo juego e instantáneas `.stormtasks`
- 9 temas, 13 acentos, 10 fuentes, 16 idiomas (con RTL), guía interactiva (`F1`) y Mobile PWA

Ejecute `Setup.exe` (`C:\Program Files\STORM TORRENT`) o extraiga `Portable.zip` (`.portable` y `data/`).

</div>

</details>

<details>
<summary>Français</summary>

<div>

**Client BitTorrent ultra-léger et rapide en Rust pour Windows**

- Faible consommation mémoire grâce au cache global à deux niveaux, au suivi clairsemé et à la limite LRU de fichiers
- Chiffrement MSE/PE, limites globales de connexions, VPN Kill Switch, proxy SOCKS5/HTTP et liste de blocage IP
- Filtres 1G1R/1GAR/DAT, créateur `.torrent`, règles RSS, planning 7x24, mode jeu et instantanés `.stormtasks`
- 9 thèmes, 13 accents, 10 polices, 16 langues (dont RTL), guide interactif (`F1`) et Mobile PWA

Lancez `Setup.exe` (`C:\Program Files\STORM TORRENT`) ou extrayez `Portable.zip` (`.portable` et `data/`).

</div>

</details>

<details>
<summary>Italiano</summary>

<div>

**Client BitTorrent ultraleggero e veloce in Rust per Windows**

- Consumo minimo di RAM grazie alla cache globale a due livelli, tracciamento sparso e limite LRU dei file
- Crittografia MSE/PE, limiti globali di connessione, VPN Kill Switch, proxy SOCKS5/HTTP e blocco IP
- Filtri 1G1R/1GAR/DAT, creatore `.torrent`, RSS automatico, pianificazione 7x24, modalità gioco e snapshot `.stormtasks`
- 9 temi, 13 accenti, 10 font, 16 lingue (con RTL), guida interattiva (`F1`) e Mobile PWA

Avvia `Setup.exe` (`C:\Program Files\STORM TORRENT`) oppure estrai `Portable.zip` (`.portable` e `data/`).

</div>

</details>

<details>
<summary>Português (Brasil)</summary>

<div>

**Cliente BitTorrent ultraleve e rápido em Rust para Windows**

- Baixo uso de RAM com cache global de escrita em dois níveis, rastreamento esparso e limite LRU de arquivos
- Criptografia MSE/PE, limites globais de conexão, VPN Kill Switch, proxy SOCKS5/HTTP e bloqueio de IP
- Filtros 1G1R/1GAR/DAT, criador de `.torrent`, RSS automático, agenda 7x24, modo jogo e snapshots `.stormtasks`
- 9 temas, 13 destaques, 10 fontes, 16 idiomas (com RTL), guia interativo (`F1`) e Mobile PWA

Execute `Setup.exe` (`C:\Program Files\STORM TORRENT`) ou extraia `Portable.zip` (`.portable` e `data/`).

</div>

</details>

<details>
<summary>Tiếng Việt</summary>

<div>

**Ứng dụng BitTorrent siêu nhẹ và tốc độ cao viết bằng Rust cho Windows**

- Tiết kiệm RAM tối đa nhờ bộ đệm ghi toàn cục hai tầng, theo dõi phân mảnh thưa và giới hạn tệp LRU
- Mã hóa giao thức MSE/PE, giới hạn kết nối toàn cục, VPN Kill Switch, proxy SOCKS5/HTTP và chặn IP
- Bộ lọc 1G1R/1GAR/DAT, trình tạo `.torrent`, RSS tự động, lịch 7x24, chế độ chơi game và bản chụp `.stormtasks`
- 9 giao diện, 13 màu nhấn, 10 phông chữ, 16 ngôn ngữ (hỗ trợ RTL), hướng dẫn tương tác (`F1`) và Mobile PWA

Chạy `Setup.exe` (`C:\Program Files\STORM TORRENT`) hoặc giải nén `Portable.zip` (`.portable` và `data/`).

</div>

</details>

<details>
<summary>Беларуская</summary>

<div>

**Звышлёгкі і хуткі BitTorrent-кліент на Rust для Windows**

- Мінімальнае спажыванне АЗП дзякуючы глабальнаму двухузроўневаму кэшу запісу, разрэджанаму ўліку фрагментаў і LRU-ліміту файлаў
- Шыфраванне пратакола MSE/PE, глабальныя ліміты злучэнняў, VPN Kill Switch, проксі SOCKS5/HTTP і IP-блокліст
- Фільтры 1G1R/1GAR/DAT, стваральнік `.torrent`, RSS-аўтазагрузка, расклад 7x24, гульнявы рэжым і здымкі `.stormtasks`
- 9 тэм, 13 акцэнтаў, 10 шрыфтоў, 16 моў (укл. RTL), інтэрактыўная інструкцыя (`F1`) і Mobile PWA

Запусціце `Setup.exe` (`C:\Program Files\STORM TORRENT`) або распакуйце `Portable.zip` (`.portable` і `data/`).

</div>

</details>

<details>
<summary>Русский</summary>

<div>

**Сверхлегкий и быстрый BitTorrent-клиент на Rust для Windows**

- Минимальное потребление ОЗУ благодаря глобальному двухуровневому кэшу записи, разреженному отслеживанию фрагментов и LRU-лимиту файлов
- Шифрование протокола MSE/PE, глобальные лимиты соединений, VPN Kill Switch, прокси SOCKS5/HTTP и IP-блоклист
- Фильтры 1G1R/1GAR/DAT, создатель `.torrent`, RSS-автозагрузка, расписание 7x24, игровой режим и снимки `.stormtasks`
- 9 тем, 13 акцентов, 10 шрифтов, 16 языков (вкл. RTL), интерактивная инструкция (`F1`) и Mobile PWA

Запустите `Setup.exe` (`C:\Program Files\STORM TORRENT`) или распакуйте `Portable.zip` (`.portable` и `data/`).

</div>

</details>

<details>
<summary>Українська</summary>

<div>

**Надлегкий і швидкий BitTorrent-клієнт на Rust для Windows**

- Мінімальне споживання ОЗП завдяки глобальному дворівневому кешу запису, розрідженому відстеженню фрагментів і LRU-ліміту файлів
- Шифрування протоколу MSE/PE, глобальні ліміти з'єднань, VPN Kill Switch, проксі SOCKS5/HTTP та IP-блокліст
- Фільтри 1G1R/1GAR/DAT, створення `.torrent`, RSS-автозавантаження, розклад 7x24, ігровий режим і знімки `.stormtasks`
- 9 тем, 13 акцентів, 10 шрифтів, 16 мов (укл. RTL), інтерактивна інструкція (`F1`) і Mobile PWA

Запустіть `Setup.exe` (`C:\Program Files\STORM TORRENT`) або розпакуйте `Portable.zip` (`.portable` і `data/`).

</div>

</details>

<details>
<summary>اردو</summary>

<div>

**ونڈوز کے لیے Rust میں تیار کردہ نہایت ہلکا اور تیز BitTorrent کلائنٹ**

- عالمی دو سطحی رائیٹ کیش، sparse چنک ٹریکنگ اور LRU فائل ہینڈل حد کی بدولت کم ترین RAM استعمال
- MSE/PE انکرپشن، عالمی کنکشن حدود، VPN Kill Switch، SOCKS5/HTTP پراکسی اور IP بلاک لسٹ
- 1G1R/1GAR/DAT فلٹرز، `.torrent` تخلیق کار، RSS قوانین، 7x24 شیڈول، گیم موڈ اور `.stormtasks` سنیپ شاٹس
- 9 تھیمز، 13 رنگ، 10 فونٹس، 16 زبانیں (RTL سمیت)، انٹرایکٹو گائیڈ (`F1`) اور Mobile PWA

`Setup.exe` (`C:\Program Files\STORM TORRENT`) چلائیں یا `Portable.zip` نکال کر `.portable` اور `data/` کے ساتھ استعمال کریں۔

</div>

</details>

<details>
<summary>العربية</summary>

<div>

**عميل BitTorrent فائق الخفة والسرعة بلغة Rust لنظام Windows**

- استهلاك منخفض جدا للذاكرة عبر ذاكرة كتابة مؤقتة عالمية من مستويين وتتبع متناثر للأجزاء وحد LRU للملفات
- تشفير MSE/PE وحدود اتصال عالمية وVPN Kill Switch ووكيل SOCKS5/HTTP وقائمة حظر IP
- مرشحات 1G1R/1GAR/DAT ومنشئ `.torrent` وقواعد RSS وجدول 7x24 ووضع الألعاب ولقطات `.stormtasks`
- 9 سمات و13 لونا مميزا و10 خطوط و16 لغة (مع RTL) ودليل تفاعلي (`F1`) وMobile PWA

شغل `Setup.exe` (`C:\Program Files\STORM TORRENT`) أو فك ضغط `Portable.zip` مع `.portable` و`data/`.

</div>

</details>

<details>
<summary>हिन्दी</summary>

<div>

**Windows के लिए Rust में निर्मित अति-हल्का और तेज़ BitTorrent क्लाइंट**

- ग्लोबल टू-टियर राइट कैश, स्पार्स चंक ट्रैकिंग और LRU फ़ाइल लिमिट के साथ न्यूनतम RAM उपयोग
- MSE/PE एन्क्रिप्शन, ग्लोबल कनेक्शन सीमाएँ, VPN Kill Switch, SOCKS5/HTTP प्रॉक्सी और IP ब्लॉकलिस्ट
- 1G1R/1GAR/DAT फ़िल्टर, `.torrent` निर्माता, RSS नियम, 7x24 शेड्यूल, गेम मोड और `.stormtasks` स्नैपशॉट
- 9 थीम, 13 एक्सेंट, 10 फ़ॉन्ट, 16 भाषाएँ (RTL सहित), इंटरैक्टिव गाइड (`F1`) और Mobile PWA

`Setup.exe` (`C:\Program Files\STORM TORRENT`) चलाएँ या `Portable.zip` को `.portable` और `data/` के साथ एक्सट्रैक्ट करें।

</div>

</details>

<details>
<summary>বাংলা</summary>

<div>

**Windows-এর জন্য Rust-এ তৈরি অত্যন্ত হালকা ও দ্রুত BitTorrent ক্লায়েন্ট**

- গ্লোবাল দুই-স্তরের রাইট ক্যাশ, স্পার্স চাঙ্ক ট্র্যাকিং এবং LRU ফাইল সীমার মাধ্যমে সর্বনিম্ন RAM ব্যবহার
- MSE/PE এনক্রিপশন, গ্লোবাল সংযোগ সীমা, VPN Kill Switch, SOCKS5/HTTP প্রক্সি ও IP ব্লকলিস্ট
- 1G1R/1GAR/DAT ফিল্টার, `.torrent` নির্মাতা, RSS নিয়ম, 7x24 সময়সূচি, গেম মোড ও `.stormtasks` স্ন্যাপশট
- 9টি থিম, 13টি অ্যাকসেন্ট, 10টি ফন্ট, 16টি ভাষা (RTL সহ), ইন্টারেক্টিভ গাইড (`F1`) ও Mobile PWA

`Setup.exe` (`C:\Program Files\STORM TORRENT`) চালান অথবা `.portable` ও `data/` সহ `Portable.zip` এক্সট্র্যাক্ট করুন।

</div>

</details>

<details>
<summary>日本語</summary>

<div>

**Windows 向けの超軽量・高速な Rust 製 BitTorrent クライアント**

- グローバル二層ライトキャッシュ、スパースチャンク管理、LRU ファイル制限による省メモリ設計
- MSE/PE プロトコル暗号化、グローバル接続上限、VPN Kill Switch、SOCKS5/HTTP プロキシ、IP ブロックリスト
- 1G1R/1GAR/DAT フィルタ、`.torrent` 作成、RSS 自動ダウンロード、7x24 スケジュール、ゲームモード、`.stormtasks` スナップショット
- 9 テーマ、13 アクセント、10 フォント、16 言語 (RTL 対応)、対話型ガイド (`F1`)、Mobile PWA

`Setup.exe` (`C:\Program Files\STORM TORRENT`) を実行するか、`.portable` と `data/` を含む `Portable.zip` を展開してください。

</div>

</details>

<details>
<summary>简体中文</summary>

<div>

**专为 Windows 打造的超轻量、高速 Rust BitTorrent 客户端**

- 全局双层写入缓存、稀疏分片跟踪与 LRU 文件句柄上限，大幅降低内存占用
- 纯 Rust MSE/PE 协议加密、全局连接上限、VPN Kill Switch、SOCKS5/HTTP 代理与 IP 拦截列表
- 1G1R/1GAR/DAT 过滤、`.torrent` 创建器、RSS 自动规则、7x24 计划任务、游戏模式与 `.stormtasks` 快照
- 9 套主题、13 种强调色、10 种字体、16 种语言（支持 RTL）、交互式指南 (`F1`) 与 Mobile PWA

运行 `Setup.exe`（默认 `C:\Program Files\STORM TORRENT`）或解压带有 `.portable` 与 `data/` 的 `Portable.zip`。

</div>

</details>
