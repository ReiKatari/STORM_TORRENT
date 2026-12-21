<p align="center"><img src="logo.png" width="180" alt="STORM TORRENT"></p>

<h1 align="center">STORM TORRENT</h1>

<p align="center"><strong>Быстрый, легкий и современный торрент-клиент на Rust в едином стиле экосистемы STORM</strong></p>

---

## **О проекте**

**STORM TORRENT** - сверхлегкий и высокопроизводительный BitTorrent-клиент для Windows, написанный на языке **Rust** поверх движка **`librqbit`**. Программа создана как современная замена тяжелым классическим торрент-клиентам с минимальным потреблением оперативной памяти и процессора, поддержкой огромных раздач, нативной интеграцией в Windows, управлением со смартфона и единым визуальным стандартом экосистемы **STORM**.

---

## **Ключевые возможности**

- **Сверхлегкое ядро Rust + `librqbit`**: минимальная нагрузка на ОЗУ и ЦП при десятках активных раздач, поддержка **DHT**, **PEX**, **LSD**, **uTP**, **UPnP**, **Fastresume**, **веб-сидов**, **автоподписки на списки трекеров** и плоского хранения файлов (`flatten_files`).
- **Центрированная таблица и удобное управление**: сетка торрентов с выровненными ячейками, **строчное переименование и смена категории прямо в таблице**, **сворачиваемая боковая панель**, раздельные диалоги **добавления `.torrent`-файла** и **пакетной вставки magnet-ссылок**, **15 настраиваемых столбцов** и **переработанный компактный режим**.
- **Дерево файлов, папки и перетаскивание в окне добавления**: **двойной клик для строчного переименования файлов, папок и корневого каталога**, **автоматическое удаление расширения из имени папки по умолчанию для одиночного файла**, **создание пользовательских папок** и **множественное перетаскивание (drag-and-drop) файлов** с сохранением выбранных путей прямо на диске.
- **Гибкие настройки по умолчанию и адаптивное окно параметров**: расширенные параметры добавления торрентов (режим управления, условие остановки, размещение содержимого, категория, теги, приоритет очереди, пропуск проверки) и **параметры 1G1R / 1GAR по умолчанию прямо в настройках**, а также **исправленная адаптивная верстка окна настроек на всех вкладках**.
- **Создание торрентов и `STORM MINERVA`**: **параллельный мастер создания `.torrent`-файлов**, **иерархическое дерево каталогов**, пакетное и строчное переименование, **7-флаговая фильтрация 1G1R / 1GAR / DAT** (`Beta`, `Proto`, `Demo`, `Sample`, `Unlicensed`, `Pirate`, `BIOS`), синхронизация со **`STORM MINERVA`**, локальный HTTP-стриминг медиа и виртуализированная таблица на 11 000+ файлов.
- **Автоматизация, RSS и аналитика**: **RSS-ленты с рекомендациями** и правилами автозагрузки (включая регулярные выражения и `1G1R`), **расписание 7x24**, **Игровой режим (Game Mode)**, автоперемещение, автораспаковка архивов, пользовательские команды, **Disk Guard**, телеметрия **Disk I/O** и расширенная **накопленная статистика**.
- **Сеть и приватность**: **VPN Kill Switch** с привязкой к сетевому интерфейсу, поддержка **SOCKS5 / HTTP прокси**, **IP-блоклист** и диагностика открытости порта.
- **Дизайн, мини-виджет и уведомления**: **9 тем оформления**, **13 акцентных палитр**, **10 шрифтов**, **11 языков интерфейса**, **3-размерный плавающий Win32 мини-виджет со спарклайн-графиком скорости**, **Windows Toast**, прогресс на панели задач и режим **Close-to-Tray**.
- **Смартфон, API и резервные копии**: встроенный **Mobile PWA** по QR-коду, **WebUI REST API** (`/api/v2/*`), **экспорт и импорт резервных копий в `.zip`**, поддержка Windows `MAX_PATH` (> 260 символов) и настройка правил брандмауэра Windows.

---

## **Установка и запуск**

- **Установщик Windows (`Standard` / `Portable`)**: запустите файл установщика `STORM_TORRENT_<версия>_Setup.exe`. В стандартном режиме создаются ярлыки, ассоциации `magnet:` / `.torrent` и правила брандмауэра Windows; в портативном режиме данные хранятся рядом с исполняемым файлом.
- **Переносная версия (Portable)**: распакуйте архив `STORM_TORRENT_<версия>_Portable.zip` в любую папку и запустите `STORM TORRENT.exe` (при наличии маркера `.portable` все данные храняются в каталог `data/`).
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

- **Rust + `librqbit` Core**: Low RAM/CPU footprint with full DHT, PEX, LSD, uTP, UPnP, Fastresume, **Web Seeds**, **auto-subscribed tracker lists**, and native flat file storage (`flatten_files`).
- **Centered Grid Table & Streamlined UX**: Centered grid layout with **inline rename and category editing**, **collapsible sidebar**, separate **Add Torrent** and **multi-Magnet** dialogs, **customizable 15-column table**, and a **redesigned Compact Mode**.
- **Add-Dialog Folder Tree, Rename & Drag-and-Drop**: **Double-click inline renaming for files, folders, and the root folder**, **automatic file extension stripping for single-file default folder names**, **custom folder creation**, and **multi-file drag-and-drop** mapped directly to native disk paths.
- **Full Add & 1G1R/1GAR Defaults + Responsive Settings**: Complete add-torrent defaults (management mode, stop condition, content layout, category, tags, queue priority, skip checking) and **default 1G1R / 1GAR filtering presets inside Settings**, plus a **fixed responsive Settings modal across every tab**.
- **Parallel Creator, Files & `STORM MINERVA`**: **Parallel `.torrent` creator**, **hierarchical folder tree**, batch and inline renaming, **7-flag 1G1R / 1GAR / DAT filtering** (`Beta`, `Proto`, `Demo`, `Sample`, `Unlicensed`, `Pirate`, `BIOS`), two-way **STORM MINERVA** sync, HTTP media streaming, and a virtualized table built for 11,000+ files.
- **Automation, RSS & Extended Stats**: **RSS feeds with curated recommendations** and regex/1G1R auto-download rules, **7x24 hourly schedule grid**, **Game Mode**, auto-move, auto-extract, post-download commands, **Disk Guard**, live **Disk I/O** telemetry, and **extended lifetime statistics**.
- **Networking & Privacy**: **VPN Kill Switch** with network interface binding, **SOCKS5 / HTTP proxy**, **IP blocklist**, and port reachability diagnostics.
- **Unified UI, Mini-Widget & Notifications**: 9 STORM themes, 13 accent palettes, 10 UI fonts, 11 languages, **3-size floating Win32 mini-widget with speed sparkline**, **Windows Toast notifications**, taskbar progress, and Close-to-Tray.
- **Mobile PWA, API & Backup**: LAN Mobile Web UI via QR code, WebUI REST API (`/api/v2/*`), **full `.zip` backup export/import**, Windows `MAX_PATH` (> 260 chars) support, and Windows Firewall integration.

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release -j 4
```

## **Acknowledgments**

- **qBittorrent** - for the open WebUI REST API specification and inspiration for standard torrent client control protocols.
- **librqbit** - for the fast and reliable Rust BitTorrent engine.
- **tokio**, **tao**, **wry**, **axum** - for the async runtime, native WebView2 desktop shell, and embedded HTTP/WebSocket server.
- **STORM MINERVA** - for tight two-way integration with local archive management and collection verification.
