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
  <img src="https://img.shields.io/badge/Android-APK-22c55e?style=for-the-badge&logo=android&logoColor=white" alt="Android APK"/>
  <img src="https://img.shields.io/badge/Mobile-PWA-fb7185?style=for-the-badge" alt="Mobile PWA"/>
  <img src="https://img.shields.io/badge/Languages-16-ec4899?style=for-the-badge" alt="16 Languages"/>
</p>

## Описание

**STORM TORRENT** - сверхлегкий, быстрый и современный BitTorrent-клиент для **Windows** и **Android**, созданный на языке **Rust** в единой дизайн-системе **STORM PRISM** (`5.0.0`, тема по умолчанию **STORM MIDNIGHT**, внешняя иконка `studio_sculpture_3d` (Студийная 3D-скульптура) и 5 наборов `StormPrismIcons` STORM MONOLITH (`studio_3d` по умолчанию)). Программа сочетает мгновенную виртуализированную работу со списками на тысячи раздач, минимальное потребление оперативной памяти и процессора, шифрование протокола **MSE/PE**, интеллектуальную фильтрацию **1G1R / 1GAR / DAT**, двустороннюю интеграцию со **STORM MINERVA**, полностью автономное мобильное приложение **Android APK** с отдельным переключателем **«Телефон / Управление ПК»** (4 способа подключения к компьютеру), встроенный **Mobile PWA**, интерактивное руководство на 16 языках и единый установщик Windows.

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
  &nbsp;&nbsp;
  <img src="assets/screenshots/07_mobile_pc_link.png" alt="Управление ПК и 4 способа подключения в мобильной версии STORM TORRENT" width="320"/>
</p>

</details>

## Происхождение и форки

**STORM TORRENT** является оригинальной разработкой **STORM TEAM**, созданной с нуля на Rust поверх модифицированного движка **`librqbit`** (с глобальным двухуровневым кэшем записи, разреженным отслеживанием фрагментов, шифрованием протокола MSE/PE, глобальными лимитами подключений и оптимизацией для NTFS Storage Spaces). Архитектура интерфейса, темы оформления, акценты, шрифты, системный трей, окно обновлений, нативное Android-приложение и единый установщик строго следуют общим стандартам экосистемы **STORM**.

## Описание технологического стека

- **Кроссплатформенное ядро Rust + `librqbit`**: единая библиотека `storm_torrent_core` (`rlib` + `cdylib` для JNI на Android), асинхронный рантайм **Tokio**, глобальный двухуровневый кэш записи (`Ram` и потоковый `StripeBuf`), разреженный `ChunkTracker`, кэш метаданных файлов, фиксированная таблица блокировок фрагментов, чистая Rust-реализация шифрования **MSE/PE** (768-bit DH + RC4-drop1024), LRU-лимит открытых файлов в `FlatFilesystemStorage` и векторизованная запись на NTFS.
- **Настольная оболочка Windows**: **`tao`** и **`wry`** (Microsoft Edge WebView2), виртуализированная таблица и список карточек без задержек при массовом выделении тысяч строк, чистые системные заголовки на панели задач и в трее, динамическое меню системного трея, плавающий Win32 мини-виджет с графиком скорости, прогресс на панели задач, уведомления Windows Toast и сквозной Drag-and-Drop с поддержкой UIPI.
- **Нативное приложение Android**: оболочка на **Kotlin** с встроенным Rust-ядром через JNI (`arm64-v8a` и `armeabi-v7a`, выравнивание ELF `16 KB`), фоновый сервис `dataSync`, полноэкранный режим с защищенным возвратом, перехват `magnet:` и `.torrent`, сканер QR-кодов на **Camera2 + ZXing**, загрузка в `/storage/emulated/0/STORM TORRENT`, работа с `MulticastLock` для автопоиска в локальной сети и поддержка игрового режима (включая **Samsung Game Booster**).
- **Веб-сервер, автопоиск и сопряжение с ПК**: встроенный **Axum** с Bearer-токенами (SHA-256 + сравнение в постоянном времени, защита от перебора HTTP 429, ограничение сессий, политика CORS и CSP), UDP-автообнаружение в локальной сети (порт `51414`), REST API (`/api/v2/*`, `/api/storm/*`, `/api/remote/*`), SSE-поток событий, локальный HTTP-стриминг медиа и **Mobile PWA**.
- **Безопасность и надежность**: шифрование локальных секретов средствами Windows DPAPI (и защищенного ключа приложения на Android), проверка HTTPS-хостов, SHA-256 и цифровой подписи Authenticode перед запуском обновлений, отсутствие сторонних CDN-запросов и телеметрии, защита от zip-бомб, симлинков и инъекций команд, а также атомарная запись конфигураций.
- **Установщик Windows**: единый однофайловый установщик на **.NET Windows Forms** (`STORM INSTALLER`) с поддержкой 16 языков (включая RTL), 13 тем (**STORM PRISM** `5.0.0`, по умолчанию **STORM MIDNIGHT**), 13 акцентов, оптической сетки `22x22 px`, чистых путей установки, UAC, тихой установки (`/S` и `--silent --auto --update`), снятия ограничения `MAX_PATH`, правил брандмауэра Windows и ассоциаций `.torrent` / `magnet:`.

## Ключевые возможности

- **Мгновенное выделение 1 500+ строк и виртуализация**: O(1)-синхронизация выделения в таблице и карточках, виртуализация DOM при больших библиотеках, отсутствие тяжелых размытий и анимационных тормозов, асинхронное чтение деталей задачи вне потока UI и мгновенный `Ctrl+A` / `Shift+Click`.
- **Свободный Android APK + переключатель «Управление ПК»**: на смартфоне приложение работает полностью автономно с собственным движком Rust и не требует включенного компьютера. Переключатель **«Телефон / Управление ПК»** переводит интерфейс в пульт управления домашним ПК с сохранением профилей и 4 способами подключения: **автопоиск LAN (UDP 51414)**, **сканирование QR-кода** (камера Camera2 + ZXing, галерея или вставка URI), **6-значный код сопряжения (PIN)** и **ручной ввод IP / URL / Tailscale / VPN / HTTPS**.
- **Сверхнизкое потребление ОЗУ и высокая скорость**: единый глобальный бюджет кэша записи (и щадящий мобильный профиль на Android), выгрузка сырых `.torrent`-метаданных на диск, `spawn_blocking` для записи и SHA-1, ограничение полуоткрытых подключений (`SynSent`) для стабильной работы через VPN и роутеры, а также **Turbo-профиль** для каналов высокой пропускной способности.
- **Полный контроль протокола**: поддержка **DHT**, **PEX**, **LSD**, **uTP**, **UPnP**, **MSE/PE** (`prefer` / `allow` / `require` / `disable`), **Web Seeds**, автоподписки на списки трекеров, **Fast-Resume** без повторных проверок, **VPN Kill Switch** с привязкой к интерфейсу, прокси **SOCKS5 / HTTP** и **IP-блоклист**.
- **Мастер добавления и 1G1R / 1GAR / DAT**: двухколоночное окно добавления `.torrent` и magnet-ссылок с деревом каталогов, переименованием файлов и папок двойным кликом, созданием папок, множественным перетаскиванием файлов и 7-флаговой фильтрацией (`Beta`, `Proto`, `Demo`, `Sample`, `Unlicensed`, `Pirate`, `BIOS`) со сверкой по DAT и локальным папкам.
- **Снимки задач (`.stormtasks`) и резервное копирование**: полное сохранение и живое восстановление всех задач, категорий, тегов, `.torrent`-файлов и битовых карт `.bitv` с переназначением дисков (например, после переустановки Windows), плюс экспорт и импорт настроек в `.zip`.
- **Создатель торрентов, RSS и автоматизация**: параллельное создание `.torrent`-файлов с автоподбором размера фрагмента, **RSS-ленты** с рекомендациями и правилами автозагрузки, расписание скорости **7x24**, **Игровой режим (Game Mode)**, автоперемещение, автораспаковка архивов, **Disk Guard**, живая телеметрия **Disk I/O** и расширенная статистика за все время.
- **Единый интерфейс, 16 языков и инструкция**: **13 тем оформления (STORM PRISM `5.0.0`, по умолчанию STORM MIDNIGHT)**, **13 акцентов**, **11 шрифтов** (с полным многоскриптовым каскадом без внешних CDN), **5 наборов иконок `StormPrismIcons` STORM MONOLITH** (по умолчанию `studio_3d`), внешняя иконка **`studio_sculpture_3d`** (Студийная 3D-скульптура), живой предпросмотр **`StormLivePreview`** при наведении и фокусе, строгий LIFO-стек **`StormModalStack`** для `Escape`, **16 обязательных языков** по алфавиту на родном языке с поддержкой **RTL** (`ar`, `ur`), переносимые вкладки, квадратные чекбоксы без галочек, стилизованные ползунки, центрированные модальные списки и меню, единое окно обновления с переключением зеркал (`GitHub` / `STORM GAMES WORLD`) и встроенное интерактивное руководство (`F1`).

## Поддерживаемые платформы и форматы

- **Операционные системы**: Windows (64-bit, Microsoft Edge WebView2 Runtime) и Android (`arm64-v8a` / `armeabi-v7a`, совместимость со страницами памяти `16 KB`).
- **Мобильный веб-клиент**: любой современный браузер (iOS / Android) через встроенный Mobile PWA в локальной сети.
- **Форматы и протоколы**: `.torrent`, `magnet:`, `.stormtasks`, `.zip` / `.7z` (автораспаковка), `DAT` (XML / ClrMamePro), `RSS` / `Atom`, `DHT`, `PEX`, `LSD`, `uTP`, `MSE/PE`, `UPnP`, `SOCKS5` / `HTTP`, `IP-блоклисты`, `UDP Discovery (51414)`, WebUI REST API и Bearer-токены сопряжения.
- **Локализация**: 16 языков в алфавитном порядке на родном языке (автовыбор языка ОС, RTL для арабского и урду).

## Установка и запуск

- **Стандартная установка (Windows)**: скачайте файл `Setup.exe` со страницы релизов GitHub или STORM GAMES WORLD и запустите мастер установки. Путь по умолчанию: `C:\Program Files\STORM TORRENT` (при обновлении поверх предыдущие настройки, категории, теги и задачи сохраняются автоматически). Тихая установка поддерживается ключом `/S`.
- **Портативная версия (Windows)**: скачайте архив `Portable.zip`, распакуйте в любую папку и запустите `STORM TORRENT.exe`. При наличии файла-маркера `.portable` все данные хранятся локально в каталоге `data/` без записей в реестр Windows.
- **Установка на Android (APK)**: скачайте подписанный файл `APK` со страницы релизов GitHub или STORM GAMES WORLD и установите на смартфон или планшет (разрешив установку из выбранного источника). Приложение полностью автономно, сохраняет загрузки в `/storage/emulated/0/STORM TORRENT`, перехватывает ссылки `magnet:` и файлы `.torrent`, а при необходимости подключается к ПК через переключатель **«Управление ПК»**.
- **Опции установщика Windows**: ярлыки на рабочем столе и в меню «Пуск», ассоциации `.torrent` и `magnet:`, правила брандмауэра Windows, снятие ограничения длины пути Windows `MAX_PATH` и регистрация сертификата `STORM SERTIFICATE`.
- **Горячие клавиши (Windows)**:
  - `F1` - открыть интерактивное руководство
  - `F11` - переключить полноэкранный режим
  - `Ctrl+K` - открыть палитру команд
  - `Ctrl+O` - добавить `.torrent`-файл
  - `Ctrl+V` - вставить `magnet:`-ссылку
  - `Space` - поставить на паузу или возобновить выбранные задачи
  - `Delete` - удалить выбранные задачи
  - `Ctrl+A` - выделить все видимые задачи
  - `Esc` - закрыть верхнее открытое окно или меню (LIFO)

## Сборка из исходного кода

```powershell
# Windows
$env:CARGO_BUILD_JOBS = "4"
cargo build --release -j 4

# Android (arm64-v8a / armeabi-v7a, 16 KB page alignment)
$env:RUSTFLAGS = "-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --lib --release --target aarch64-linux-android -j 4
cargo build --lib --release --target armv7-linux-androideabi -j 4
cd android
.\gradlew.bat :app:assembleRelease
```

## Благодарности

- **Программы и идеи**: классические открытые торрент-клиенты и спецификация WebUI REST API - за вдохновение для привычных сценариев управления загрузками.
- **Протоколы и форматы**: BitTorrent (BEP-3, BEP-5, BEP-9, BEP-10, BEP-11, BEP-14, BEP-19, BEP-29), MSE/PE, ClrMamePro / No-Intro / Redump DAT и RSS / Atom.
- **Технологии и библиотеки**: **`librqbit`**, Rust, `tokio`, `axum`, `tower-http`, `tao`, `wry`, `reqwest`, `serde`, `qrcode`, `sysinfo`, `zip`, `regex`, `jni`, Android Camera2, **ZXing**, .NET Windows Forms и Microsoft Edge WebView2.
- **Интеграции и сервисы**: **STORM MINERVA** - за двустороннюю синхронизацию и верификацию коллекций.
- **Дизайн-система и стандарты**: **STORM LIMITS**, **STORM READER** и единый стандарт оформления экосистемы **STORM**.

## Локализация и описание на 16 языках

<details>
<summary>Deutsch</summary>

<div>

**Ultraschneller BitTorrent-Client in Rust für Windows und Android**

- Verzögerungsfreie Mehrfachauswahl und Virtualisierung für 1.500+ Einträge bei minimalem RAM-Verbrauch
- Eigenständige Android-APK mit Rust-Engine (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, 16-KB-Alignment)
- Umschalter „Telefon / PC-Steuerung“ mit 4 Verbindungswegen: LAN-Autosuchedienst (UDP 51414), QR-Code, 6-stelliger PIN und IP/URL/Tailscale/VPN
- MSE/PE-Verschlüsselung, 1G1R/1GAR/DAT-Filter, `.torrent`-Ersteller, RSS, Zeitplan 7x24, Spielmodus, `.stormtasks`-Snapshots, 16 Sprachen (inkl. RTL)

Installieren Sie `Setup.exe` (Windows), entpacken Sie `Portable.zip` oder installieren Sie die signierte Android-`APK`.

</div>

</details>

<details>
<summary>English</summary>

<div>

**Ultra-lightweight Rust BitTorrent client for Windows and Android**

- Zero-lag virtualized multi-row selection for 1,500+ torrents with minimal RAM and CPU footprint
- Standalone native Android APK with embedded Rust engine (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, 16 KB aligned)
- Dedicated "Phone / PC Control" toggle with 4 link methods: LAN UDP 51414 discovery, QR scanner, 6-digit pairing code, and manual IP/URL/Tailscale/VPN
- MSE/PE encryption, 1G1R/1GAR/DAT filters, `.torrent` creator, RSS rules, 7x24 schedule, Game Mode, `.stormtasks` snapshots, 16 languages (with RTL)

Run `Setup.exe` on Windows, extract `Portable.zip`, or install the signed Android `APK`.

</div>

</details>

<details>
<summary>Español</summary>

<div>

**Cliente BitTorrent ultraligero en Rust para Windows y Android**

- Selección múltiple instantánea y virtualización para más de 1.500 tareas con mínimo consumo de RAM
- APK nativa independiente de Android con motor Rust integrado (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, alineación de 16 KB)
- Interruptor «Teléfono / Control del PC» con 4 métodos: detección LAN UDP 51414, escáner QR, código PIN de 6 dígitos e IP/URL/Tailscale/VPN
- Cifrado MSE/PE, filtros 1G1R/1GAR/DAT, creador de `.torrent`, RSS, horario 7x24, modo juego, instantáneas `.stormtasks` y 16 idiomas (con RTL)

Ejecute `Setup.exe` en Windows, extraiga `Portable.zip` o instale la `APK` firmada de Android.

</div>

</details>

<details>
<summary>Français</summary>

<div>

**Client BitTorrent ultra-léger en Rust pour Windows et Android**

- Sélection multiple fluide et virtualisation pour plus de 1 500 torrents avec une empreinte RAM minimale
- APK Android native autonome avec moteur Rust intégré (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, alignement 16 Ko)
- Sélecteur « Téléphone / Contrôle PC » avec 4 méthodes : découverte LAN UDP 51414, scan QR, code PIN à 6 chiffres et IP/URL/Tailscale/VPN
- Chiffrement MSE/PE, filtres 1G1R/1GAR/DAT, créateur `.torrent`, RSS, planning 7x24, mode jeu, instantanés `.stormtasks` et 16 langues (dont RTL)

Lancez `Setup.exe` sous Windows, extrayez `Portable.zip` ou installez l'`APK` Android signée.

</div>

</details>

<details>
<summary>Italiano</summary>

<div>

**Client BitTorrent ultraleggero in Rust per Windows e Android**

- Selezione multipla istantanea e virtualizzazione per oltre 1.500 torrent con consumo minimo di RAM
- APK Android nativa autonoma con motore Rust integrato (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, allineamento 16 KB)
- Selettore «Telefono / Controllo PC» con 4 metodi: ricerca LAN UDP 51414, scanner QR, codice PIN a 6 cifre e IP/URL/Tailscale/VPN
- Crittografia MSE/PE, filtri 1G1R/1GAR/DAT, creatore `.torrent`, RSS, pianificazione 7x24, modalità gioco, snapshot `.stormtasks` e 16 lingue (con RTL)

Avvia `Setup.exe` su Windows, estrai `Portable.zip` oppure installa l'`APK` Android firmata.

</div>

</details>

<details>
<summary>Português (Brasil)</summary>

<div>

**Cliente BitTorrent ultraleve em Rust para Windows e Android**

- Seleção múltipla instantânea e virtualização para mais de 1.500 tarefas com consumo mínimo de RAM
- APK Android nativa independente com motor Rust integrado (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, alinhamento de 16 KB)
- Alternador «Telefone / Controle do PC» com 4 métodos: descoberta LAN UDP 51414, leitor QR, código PIN de 6 dígitos e IP/URL/Tailscale/VPN
- Criptografia MSE/PE, filtros 1G1R/1GAR/DAT, criador `.torrent`, RSS, agenda 7x24, modo jogo, snapshots `.stormtasks` e 16 idiomas (com RTL)

Execute `Setup.exe` no Windows, extraia `Portable.zip` ou instale a `APK` Android assinada.

</div>

</details>

<details>
<summary>Tiếng Việt</summary>

<div>

**Ứng dụng BitTorrent siêu nhẹ bằng Rust cho Windows và Android**

- Chọn nhiều dòng tức thì và ảo hóa danh sách hơn 1.500 torrent với mức dùng RAM tối thiểu
- APK Android độc lập có nhân Rust tích hợp (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, căn chỉnh 16 KB)
- Công tắc «Điện thoại / Điều khiển PC» với 4 cách kết nối: dò LAN UDP 51414, quét QR, mã ghép đôi 6 số và IP/URL/Tailscale/VPN
- Mã hóa MSE/PE, bộ lọc 1G1R/1GAR/DAT, trình tạo `.torrent`, RSS, lịch 7x24, chế độ chơi game, `.stormtasks` và 16 ngôn ngữ (có RTL)

Chạy `Setup.exe` trên Windows, giải nén `Portable.zip` hoặc cài đặt `APK` Android đã ký.

</div>

</details>

<details>
<summary>Беларуская</summary>

<div>

**Звышлёгкі BitTorrent-кліент на Rust для Windows і Android**

- Імгненнае множнае вылучэнне і віртуалізацыя для 1 500+ раздач пры мінімальным спажыванні АЗП
- Аўтаномны APK для Android з убудаваным рухавіком Rust (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, выраўноўванне 16 КБ)
- Перамыкач «Тэлефон / Кіраванне ПК» з 4 спосабамі сувязі: аўтапошук LAN UDP 51414, QR-сканер, 6-значны PIN-код і IP/URL/Tailscale/VPN
- Шыфраванне MSE/PE, фільтры 1G1R/1GAR/DAT, стваральнік `.torrent`, RSS, расклад 7x24, гульнявы рэжым, `.stormtasks` і 16 моў (укл. RTL)

Запусціце `Setup.exe` на Windows, распакуйце `Portable.zip` або ўсталюйце падпісаны Android `APK`.

</div>

</details>

<details>
<summary>Русский</summary>

<div>

**Сверхлегкий BitTorrent-клиент на Rust для Windows и Android**

- Мгновенное множественное выделение и виртуализация для 1 500+ раздач при минимальном потреблении ОЗУ
- Автономный APK для Android со встроенным движком Rust (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, выравнивание 16 КБ)
- Переключатель «Телефон / Управление ПК» с 4 способами связи: автопоиск LAN UDP 51414, QR-сканер, 6-значный PIN-код и IP/URL/Tailscale/VPN
- Шифрование MSE/PE, фильтры 1G1R/1GAR/DAT, создатель `.torrent`, RSS, расписание 7x24, игровой режим, `.stormtasks` и 16 языков (вкл. RTL)

Запустите `Setup.exe` на Windows, распакуйте `Portable.zip` или установите подписанный Android `APK`.

</div>

</details>

<details>
<summary>Українська</summary>

<div>

**Надлегкий BitTorrent-клієнт на Rust для Windows та Android**

- Миттєве множинне виділення та віртуалізація для 1 500+ роздач із мінімальним споживанням ОЗП
- Автономний APK для Android із вбудованим рушієм Rust (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, вирівнювання 16 КБ)
- Перемикач «Телефон / Керування ПК» з 4 способами зв'язку: автопошук LAN UDP 51414, QR-сканер, 6-значний PIN-код та IP/URL/Tailscale/VPN
- Шифрування MSE/PE, фільтри 1G1R/1GAR/DAT, створення `.torrent`, RSS, розклад 7x24, ігровий режим, `.stormtasks` та 16 мов (укл. RTL)

Запустіть `Setup.exe` на Windows, розпакуйце `Portable.zip` або встановіть підписаний Android `APK`.

</div>

</details>

<details>
<summary>اردو</summary>

<div dir="rtl">

**ونڈوز اور اینڈرائیڈ کے لیے Rust میں تیار کردہ نہایت ہلکا BitTorrent کلائنٹ**

- کم ترین RAM استعمال کے ساتھ 1,500+ ٹورینٹس کا فوری ملٹی سلیکشن اور ورچوئلائزیشن
- بلٹ ان Rust انجن والی آزاد Android APK (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, 16 KB الائنمنٹ)
- 4 کنکشن طریقوں والا «فون / پی سی کنٹرول» سوئچ: LAN UDP 51414 تلاش، QR اسکینر، 6 ہندسوں کا PIN اور IP/URL/Tailscale/VPN
- MSE/PE انکرپشن، 1G1R/1GAR/DAT فلٹرز، `.torrent` تخلیق کار، RSS، 7x24 شیڈول، گیم موڈ، `.stormtasks` اور 16 زبانیں (RTL سمیت)

ونڈوز پر `Setup.exe` چلائیں، `Portable.zip` نکالیں یا دستخط شدہ Android `APK` انسٹال کریں۔

</div>

</details>

<details>
<summary>العربية</summary>

<div dir="rtl">

**عميل BitTorrent فائق الخفة بلغة Rust لنظامي Windows وAndroid**

- تحديد متعدد فوري وإدارة افتراضية لأكثر من 1,500 ملف تورنت بأقل استهلاك للذاكرة
- تطبيق Android APK مستقل بمحرك Rust مدمج (`/storage/emulated/0/STORM TORRENT` و`magnet:`/`.torrent` ومحاذاة 16 KB)
- مفتاح «الهاتف / التحكم بالكمبيوتر» بـ4 طرق اتصال: اكتشاف LAN عبر UDP 51414، ماسح QR، رمز إقران من 6 أرقام وIP/URL/Tailscale/VPN
- تشفير MSE/PE ومرشحات 1G1R/1GAR/DAT ومنشئ `.torrent` وقواعد RSS وجدول 7x24 ووضع الألعاب ولقطات `.stormtasks` و16 لغة (مع RTL)

شغل `Setup.exe` على Windows أو فك ضغط `Portable.zip` أو ثبت ملف `APK` الموقع لنظام Android.

</div>

</details>

<details>
<summary>हिन्दी</summary>

<div>

**Windows और Android के लिए Rust में बना अति-हल्का BitTorrent क्लाइंट**

- न्यूनतम RAM उपयोग के साथ 1,500+ टोरेंट के लिए तुरंत मल्टी-सेलेक्शन और वर्चुअलाइज़ेशन
- एम्बेडेड Rust इंजन के साथ स्वतंत्र Android APK (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, 16 KB अलाइनमेंट)
- 4 कनेक्शन तरीकों वाला «फ़ोन / पीसी नियंत्रण» स्विच: LAN UDP 51414 खोज, QR स्कैनर, 6 अंकों का PIN और IP/URL/Tailscale/VPN
- MSE/PE एन्क्रिप्शन, 1G1R/1GAR/DAT फ़िल्टर, `.torrent` निर्माता, RSS, 7x24 शेड्यूल, गेम मोड, `.stormtasks` और 16 भाषाएँ (RTL सहित)

Windows पर `Setup.exe` चलाएँ, `Portable.zip` एक्सट्रैक्ट करें या हस्ताक्षरित Android `APK` इंस्टॉल करें।

</div>

</details>

<details>
<summary>বাংলা</summary>

<div>

**Windows ও Android-এর জন্য Rust-এ তৈরি অত্যন্ত হালকা BitTorrent ক্লায়েন্ট**

- সর্বনিম্ন RAM ব্যবহারে ১,৫০০+ টরেন্টে তাৎক্ষণিক মাল্টি-সিলেকশন ও ভার্চুয়ালাইজেশন
- এম্বেডেড Rust ইঞ্জিনসহ স্বয়ংসম্পূর্ণ Android APK (`/storage/emulated/0/STORM TORRENT`, `magnet:`/`.torrent`, 16 KB অ্যালাইনমেন্ট)
- ৪টি সংযোগ পদ্ধতির «ফোন / পিসি নিয়ন্ত্রণ» সুইচ: LAN UDP 51414 আবিষ্কার, QR স্ক্যানার, ৬ সংখ্যার PIN ও IP/URL/Tailscale/VPN
- MSE/PE এনক্রিপশন, 1G1R/1GAR/DAT ফিল্টার, `.torrent` নির্মাতা, RSS, 7x24 সময়সূচি, গেম মোড, `.stormtasks` ও ১৬টি ভাষা (RTL সহ)

Windows-এ `Setup.exe` চালান, `Portable.zip` এক্সট্র্যাক্ট করুন অথবা স্বাক্ষরিত Android `APK` ইনস্টল করুন।

</div>

</details>

<details>
<summary>日本語</summary>

<div>

**Windows と Android 向けの超軽量 Rust 製 BitTorrent クライアント**

- 最小限の RAM 使用量で 1,500 件以上のトレントを遅延なく複数選択・仮想スクロール
- Rust エンジン内蔵の独立 Android APK (`/storage/emulated/0/STORM TORRENT`、`magnet:`/`.torrent`、16 KB ページ対応)
- 4 方式の「電話 / PC 操作」切替スイッチ: LAN UDP 51414 自動検出、QR スキャン、6 桁 PIN、IP/URL/Tailscale/VPN 手動入力
- MSE/PE 暗号化、1G1R/1GAR/DAT フィルタ、`.torrent` 作成、RSS、7x24 スケジュール、ゲームモード、`.stormtasks`、16 言語 (RTL 対応)

Windows では `Setup.exe` または `Portable.zip` を使用し、Android では署名済み `APK` をインストールしてください。

</div>

</details>

<details>
<summary>简体中文</summary>

<div>

**专为 Windows 与 Android 打造的超轻量 Rust BitTorrent 客户端**

- 极低内存占用，支持 1,500+ 任务的零卡顿虚拟化列表与极速多选
- 内置 Rust 引擎的独立 Android APK（`/storage/emulated/0/STORM TORRENT`、`magnet:`/`.torrent`、16 KB 页面对齐）
- 「手机 / 控制电脑」独立切换开关，支持 4 种连接方式：局域网 UDP 51414 自动发现、QR 扫码、6 位配对码以及 IP/URL/Tailscale/VPN
- MSE/PE 加密、1G1R/1GAR/DAT 过滤、`.torrent` 创建器、RSS 规则、7x24 计划任务、游戏模式、`.stormtasks` 快照与 16 种语言（支持 RTL）

Windows 请运行 `Setup.exe` 或解压 `Portable.zip`；Android 请安装已签名的 `APK`。

</div>

</details>
