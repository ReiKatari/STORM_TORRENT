<p align="center"><img src="logo.png" width="180" alt="STORM TORRENT"></p>

<h1 align="center">STORM TORRENT</h1>

<p align="center"><strong>Быстрый, легкий и современный торрент-клиент на Rust в едином стиле экосистемы STORM</strong></p>

---

## **О проекте**

**STORM TORRENT** - сверхлегкий и высокопроизводительный BitTorrent-клиент для Windows, написанный на языке **Rust** поверх движка **`librqbit`**. Программа создана как современная замена тяжелым классическим торрент-клиентам с минимальным потреблением оперативной памяти и процессора, поддержкой огромных раздач, нативной интеграцией в Windows, управлением со смартфона и единым визуальным стандартом экосистемы **STORM**.

---

## **Ключевые возможности**

- **Сверхлегкое ядро Rust + `librqbit`**: минимальная нагрузка на ОЗУ и ЦП при десятках активных раздач и высокой скорости канала, полная поддержка **DHT**, **PEX**, **LSD**, **uTP**, **UPnP**, мгновенного восстановления **Fastresume**, **веб-сидов (Web Seeds)** и **автоподписки на списки трекеров**.
- **Создание торрентов и работа с файлами**: встроенный **мастер создания `.torrent`-файлов**, **иерархическое дерево каталогов** с выборочной загрузкой, **пакетное и строчное переименование файлов и папок**, встроенный фильтр **1G1R / 1GAR / DAT** (`.dat` / `.xml`), локальный **сканер недостающих ROM**, живой поиск, локальный HTTP-стриминг медиа и **виртуализированная таблица на 11 000+ файлов** без подвисаний.
- **Автоматизация, расписание и защита диска**: **сетка расписания 7x24** по часам с режимами скорости, **Игровой режим (Game Mode)** с автоопределением полноэкранных игр, **автоперемещение завершенных загрузок**, **автораспаковка архивов**, запуск **пользовательских команд после загрузки**, **Disk Guard** (автопауза при нехватке места) и телеметрия **Disk I/O** в реальном времени.
- **RSS-автозагрузка и настраиваемая аналитика**: встроенный менеджер **RSS-лент** с гибкими правилами фильтрации (включая регулярные выражения и `1G1R`), **настраиваемая таблица из 15 столбцов**, расширенная **накопленная статистика** за все время и графики скорости.
- **Сеть и приватность**: **VPN Kill Switch** с привязкой к конкретному сетевому интерфейсу, поддержка **SOCKS5 / HTTP прокси**, **IP-блоклист** и встроенная **диагностика открытости порта**.
- **Единый дизайн, виджет и уведомления**: **9 тем оформления** (`MIDNIGHT`, `NIGHT (OLED)`, `DARK`, `DAY`, `FANTASY`, `CYBERPUNK`, `WARHAMMER 40K`, `ELEMENTAL`, `STORM`), **13 акцентных палитр**, **10 шрифтов**, **11 языков интерфейса**, **полупрозрачный плавающий Win32 мини-виджет** поверх окон, **уведомления Windows Toast**, индикатор прогресса на панели задач и режим **Close-to-Tray**.
- **Управление со смартфона, API и резервное копирование**: встроенный **Mobile PWA** по QR-коду, **WebUI REST API** (`/api/v2/*`), нативная двусторонняя синхронизация со **`STORM MINERVA`**, полный **экспорт и импорт резервных копий в `.zip`**, снятие ограничения Windows `MAX_PATH` (> 260 символов) и настройка правил брандмауэра Windows.

---

## **Установка и запуск**

- **Установщик Windows (`Standard` / `Portable`)**: запустите файл установщика `STORM_TORRENT_<версия>_Setup.exe`. В стандартном режиме создаются ярлыки, ассоциации `magnet:` / `.torrent` и правила брандмауэра Windows; в портативном режиме данные хранятся рядом с исполняемым файлом.
- **Переносная версия (Portable)**: распакуйте архив `STORM_TORRENT_<версия>_Portable.zip` в любую папку и запустите `STORM TORRENT.exe` (при наличии маркера `.portable` все данные сохраняются в каталог `data/`).
- **Горячие клавиши**:
  - `Ctrl+O` - открыть окно добавления `.torrent`-файла
  - `Ctrl+V` - вставить magnet-ссылку или путь из буфера обмена
  - `Space` - поставить на паузу или возобновить выбранные торренты
  - `Delete` - удалить выбранные торренты
  - `Ctrl+A` - выделить все торренты в текущем списке
  - `Esc` - закрыть активное модальное окно

---

## **Сборка из исходного кода**

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release -j 4
```

---

## **Благодарности**

- **qBittorrent** - за открытую спецификацию WebUI REST API и вдохновение для стандартного протокола управления торрент-клиентами.
- **librqbit** - за быстрый и надежный BitTorrent-движок на Rust.
- **tokio**, **tao / wry**, **axum** - за асинхронную среду исполнения, нативный WebView2-контейнер и встроенный веб-сервер.
- **STORM MINERVA** - за тесную двустороннюю интеграцию с локальным каталогом и системой верификации коллекций.

---

## **English Overview**

**STORM TORRENT** is a fast, ultra-lightweight BitTorrent client for Windows built in **Rust** on top of the **`librqbit`** engine in the unified **STORM** ecosystem design.

- **Rust + `librqbit` Core**: Low RAM/CPU footprint with full DHT, PEX, LSD, uTP, UPnP, Fastresume, **Web Seeds**, and **auto-subscribed tracker lists**.
- **Torrent Creator & File Management**: Built-in **Torrent Creator**, **hierarchical folder tree**, **batch and inline file/folder renaming**, 1G1R / 1GAR / DAT filtering, missing-ROM scanner, live search, HTTP media streaming, and a virtualized table built for 11,000+ files.
- **Automation, Scheduling & Disk Safety**: **7x24 hourly schedule grid**, **Game Mode**, **auto-move completed downloads**, **auto-extract archives**, **post-download commands**, **Disk Guard**, and live **Disk I/O** telemetry.
- **RSS, Table & Lifetime Stats**: **RSS auto-download** with regex and 1G1R rules, **customizable 15-column table**, and **lifetime traffic statistics**.
- **Networking & Privacy**: **VPN Kill Switch** with network interface binding, **SOCKS5 / HTTP proxy**, **IP blocklist**, and **port reachability diagnostics**.
- **Unified UI, Mini-Widget & Notifications**: 9 STORM themes, 13 accent palettes, 10 UI fonts, 11 languages, **translucent Win32 floating mini-widget**, **Windows Toast notifications**, taskbar progress, and Close-to-Tray.
- **Mobile PWA, API & Backup**: LAN Mobile Web UI via QR code, WebUI REST API (`/api/v2/*`), native **STORM MINERVA** two-way sync, **full `.zip` backup export/import**, Windows `MAX_PATH` (> 260 chars) support, and Windows Firewall integration.

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release -j 4
```

## **Acknowledgments**

- **qBittorrent** - for the open WebUI REST API specification and inspiration for standard torrent client control protocols.
- **librqbit** - for the fast and reliable Rust BitTorrent engine.
- **tokio**, **tao**, **wry**, **axum** - for the async runtime, native WebView2 desktop shell, and embedded HTTP/WebSocket server.
- **STORM MINERVA** - for tight two-way integration with local archive management and collection verification.
