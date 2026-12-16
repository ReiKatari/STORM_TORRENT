<p align="center"><img src="logo.png" width="180" alt="STORM TORRENT"></p>

<h1 align="center">STORM TORRENT</h1>

<p align="center"><strong>Быстрый, легкий и современный торрент-клиент на Rust в едином стиле экосистемы STORM</strong></p>

---

## **О проекте**

**STORM TORRENT** - сверхлегкий и высокопроизводительный BitTorrent-клиент для Windows, написанный на языке **Rust** поверх движка **`librqbit`**. Программа создана как современная замена тяжелым классическим торрент-клиентам с минимальным потреблением оперативной памяти и процессора, поддержкой огромных раздач, нативной интеграцией в Windows, управлением со смартфона и единым визуальным стандартом экосистемы **STORM**.

---

## **Ключевые возможности**

- **Сверхлегкое ядро Rust + `librqbit`**: минимальная нагрузка на ОЗУ и ЦП даже при десятках активных раздач и высокой скорости канала, полная поддержка **DHT**, **PEX**, **LSD**, **uTP**, **UPnP** и мгновенного восстановления состояния **Fastresume**.
- **2-колоночное окно добавления и работа с ROM-коллекциями**: встроенный фильтр **1G1R / 1GAR / DAT** (`.dat` / `.xml`) с пресетами регионов, локальный **сканер недостающих ROM**, **пакетное и строчное переименование файлов**, выборочная загрузка, живой поиск по дереву файлов, индикатор свободного места на целевом диске, локальный HTTP-стриминг медиа и **виртуализированная таблица на 11 000+ файлов** без подвисаний.
- **Неблокирующее добавление мега-торрентов**: разбор и индексация крупных `.torrent`-файлов выполняются асинхронно без блокировки интерфейса, позволяя мгновенно открывать и ставить в очередь многогигабайтные раздачи.
- **Удаление исходных `.torrent` мимо корзины, профили скорости и защита от сна**: поддержка безвозвратного удаления `.torrent`-файлов и загруженных данных напрямую с диска в обход Корзины Windows, домашние профили ограничения скорости и автоматическое предотвращение перехода Windows в спящий режим во время активных передач.
- **Единый дизайн и полная локализация**: **9 тем оформления** (`MIDNIGHT`, `NIGHT (OLED)`, `DARK`, `DAY`, `FANTASY`, `CYBERPUNK`, `WARHAMMER 40K`, `ELEMENTAL`, `STORM`), **13 акцентных палитр**, **10 шрифтов** и **11 языков интерфейса** (`ru`, `en`, `de`, `fr`, `zh`, `ko`, `ja`, `es`, `it`, `pt`, `hi`).
- **Стилизованные элементы и гибкая геометрия окна**: кастомные тематические выпадающие списки, мультивыбор тегов плашками (чипами), 8-стороннее изменение размеров главного окна и модальных диалогов, а также изменяемая ширина сайдбара и высота нижней панели деталей.
- **Управление со смартфона (Mobile PWA + QR-код)**: встроенный мобильный веб-интерфейс, доступный по локальной сети через живой QR-код прямо в настольном окне.
- **WebUI API v2 (`/api/v2/*`) и нативная интеграция со STORM MINERVA**: готовый REST-интерфейс для скриптов, индексаторов и автоматизации, а также двусторонняя проверка синхронизации и статуса со **`STORM MINERVA`**.
- **Снятие ограничения Windows `MAX_PATH` (> 260 символов)**: нативная поддержка длинных путей (`\\?\` и `LongPathsEnabled`) для корректной записи глубоких каталогов и длинных имен релизов.
- **Системная интеграция Windows**: настройка правил брандмауэра Windows (для приложения, порта BitTorrent `51413` и веб-порта `18090`), регистрация системных ассоциаций `magnet:` и `.torrent`, индикатор прогресса на панели задач и режим **Close-to-Tray** с фирменным тематическим Win32-меню.

---

## **Установка и запуск**

- **Установщик Windows (`Standard` / `Portable`)**: запустите `STORM_TORRENT_<версия>_Setup.exe`. В режиме стандартной установки создаются ярлыки, ассоциации `magnet:` / `.torrent` и исключения брандмауэра Windows; при выборе портативного режима все настройки и состояние сохраняются локально рядом с исполняемым файлом.
- **Переносная версия (Portable)**: распакуйте архив `STORM_TORRENT_<версия>_Portable.zip` в любую папку и запустите `STORM TORRENT.exe` (конфигурация и данные хранятся в каталоге `data/` при наличии маркера `.portable`).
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
cargo build --release
```

---

## **Благодарности**

- **qBittorrent** - за открытую спецификацию WebUI API v2 и вдохновение для стандартного протокола управления торрент-клиентами.
- **librqbit** - за быстрый и надежный BitTorrent-движок на Rust.
- **tokio**, **tao / wry**, **axum** - за асинхронную среду исполнения, нативный WebView2-контейнер и встроенный веб-сервер.
- **STORM MINERVA** - за тесную двустороннюю интеграцию с локальным каталогом и системой верификации коллекций.

---

## **English Overview**

**STORM TORRENT** is a fast, ultra-lightweight BitTorrent client for Windows built in **Rust** on top of the **`librqbit`** engine in the unified **STORM** ecosystem design.

- **Rust + `librqbit` Core**: Low RAM/CPU footprint with full DHT, PEX, LSD, uTP, UPnP, and Fastresume support.
- **2-Column Add Modal & Collection Tools**: 1G1R / 1GAR / DAT ROM filtering, local missing-ROM scanner, batch and inline file renaming, live file search, target disk free-space meter, local HTTP media streaming, and a virtualized file table built for 11,000+ files.
- **Non-Blocking Mega-Torrents & Disk Safety**: Async mega-torrent parsing without UI freezes, permanent deletion of source `.torrent` files and payloads bypassing the Recycle Bin, home speed profiles, and Windows sleep prevention during active transfers.
- **Unified UI & Customization**: 9 STORM themes, 13 accent palettes, 10 UI fonts, 11 languages, custom themed dropdowns, chip-based multi-select tags, and 8-way window/sidebar/dialog resizing.
- **Mobile PWA, API & Windows Integration**: LAN Mobile Web UI via live QR code, WebUI API v2 (`/api/v2/*`) with native **STORM MINERVA** sync, Windows `MAX_PATH` (> 260 chars) support, Windows Firewall exclusions, `magnet:`/`.torrent` associations, Standard/Portable installer, and Close-to-Tray with a themed Win32 menu.

```powershell
$env:CARGO_BUILD_JOBS = "4"
cargo build --release
```

## **Acknowledgments**

- **qBittorrent** - for the open WebUI API v2 specification and inspiration for standard torrent client control protocols.
- **librqbit** - for the fast and reliable Rust BitTorrent engine.
- **tokio**, **tao / wry**, **axum** - for the async runtime, native WebView2 desktop shell, and embedded HTTP/WebSocket server.
- **STORM MINERVA** - for tight two-way integration with local archive management and collection verification.
