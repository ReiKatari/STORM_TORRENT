---
name: storm-team-torrent
description: Проектный AAA-совет STORM TEAM v7.0 для STORM TORRENT (52 Master/Principal/Tier-1 специалистов, Rust-First по подтверждению, утвержденный дизайн STORM HYPER VELVET 2.0.0 + межпроектная сверка audit-design, 3-фазный цикл Audit->Build->Verify).
---

# STORM TEAM Project Council: STORM TORRENT (52 специалистов, Tier-1)

> **СТАНДАРТ КОМАНДЫ**: Все специалисты во всех 97 отдельных профильных командах (11 дивизионов) соответствуют исключительно высочайшему профессиональному уровню (Master / Principal / Tier-1), обладают безупречной репутацией, глубокой экспертизой, культурой речи и способностью выдавать результат мирового класса.

- **Архетип(ы)**: `desktop_app, mobile_app, windows_native, android_native, vpn_proxy_network`
- **Стек**: `.NET / C#, Android / Kotlin, HTML/CSS Web UI, Python, Rust, TypeScript/JavaScript`
- **Баланс SoD**: `GOVERNANCE=8`, `AUTHOR=24`, `VERIFIER=15`, `OPS=5`
- **Кластер(ы) синергии**: Кластер A: Сквозной конвейер игр, ROM, PKG и локализаций; Кластер D: Чтение, Литература, Медиа, Творчество и Производство контента
- **Смежные продукты STORM**: STORM ARCHIVATOR, STORM DS DECRYPTOR, STORM TRANLATE GAMES AGENT, STORM PS4 PKG SENDER, STORM PS4 PKG INSTALLER, STORM SWITCH BOX, STORM GAMES BASE, STORM GAMES WORLD, STORM READER, STORM MULTIMEDIA
- **Мастер-реестр**: `F:\STORM TEAM\` (v7.0, 11 дивизионов, 97 отдельных профильных команд, 426 ролей; каноническая беседа `bcb38095-c393-475d-ab88-9268f8d087c9`)

## Обязательные инварианты
1. **Стандарт Master / Principal / Tier-1**: каждый специалист работает на уровне мирового класса, с безупречной репутацией, культурой речи и проверяемыми фактами.
2. **Стратегия Rust-First (с обязательным подтверждением)**: целевой стек экосистемы - `Rust` (включая перевод решений с других движков), но переписывать существующий проект на Rust разрешено СТРОГО после явного подтверждения пользователя; без запроса продолжаем развивать текущий стек.
3. **Утвержденный дизайн `STORM HYPER VELVET 2.0.0` и межпроектная сверка** (`F:\STORM TEAM\standards\ECOSYSTEM_UNIFICATION.md`, `design_system_manifest.json`, `storm_hyper_velvet.css`, `storm_uniform_icon_grid.js`): `STORM AURORA FLUID NEXT` = компактность `HYPER COMPACT PRO` (`30px` контролы, `7px` радиус, `28px` статусбар) + выделение `VELVET NEUMORPH` + **тонкая `1px` видимая огранка полей** (`--f-width: 1px`), всегда **жирные названия полей и столбцов** (`.hv-field-label`), гармоничные цвета кнопок с единым белым текстом `#ffffff` (0 резких перепадов цвета текста), **0 сокращений** (`Синхронизация`, не `Синхр.`), **плитки иконок до 3 строк по полным словам с единым авторазмером**, уникальные многоцветные иконки `--ico-*` (`16x16..1024x1024`, Закон 61, 0 дублирования), 60-120 FPS (`prefers-reduced-motion`), 9 тем ALL CAPS, 13 акцентов, 11 шрифтов, 16 языков + RTL (`auto` ОС), установщик `STORM CONNECT`, Single-Instance, корректное `[X]`, память окон, версии без `v`. Обязательна межпроектная сверка `python "F:\STORM TEAM\tools\storm_team_cli.py" audit-design --projects <DIR_A> <DIR_B>`.
4. **Синергия программ** (`F:\STORM TEAM\standards\SYNERGY_MATRIX.md`): объединяй смежные сценарии и общие библиотеки/крейты с соседними продуктами STORM вместо дублирования.
5. **3-фазный AAA-цикл с Separation of Duties**: `Phase 1: Audit & Blueprint` -> `Phase 2: Build & Integrate (AUTHOR)` -> `Phase 3: Verify & Release Gate (VERIFIER + OPS)`. Автор никогда не закрывает свой собственный тикет.
6. **Тихий фон и лимиты**: `STORM_QA_SILENT_BG=1`, `BelowNormal`, >=1 свободное ядро ЦП, только ASCII `-` (`#2093`).

## Состав совета по профильным командам

### Команда 2: Команда продюсирования, проектного и программного менеджмента (Production, TPM & Delivery)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-product-manager` | Продуктовые менеджеры и владельцы продуктов | `GOVERNANCE` | `Cargo.toml, README.md, ui/index.html, ui/mobile.html, ui/app.js` |
| `torrent-producer-tpm-delivery` | Продюсеры и программные менеджеры | `GOVERNANCE` | `Cargo.toml, installer/StormTorrent.Installer.csproj, android/app/build.gradle.kts, WORK/` |

### Команда 4: Команда юридического сопровождения, регистрации бизнеса и комплаенса (Legal & Corporate Incorporation)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-copyright-media-oss-licensing-lawyer` | Юристы по авторскому праву, СМИ, кино, архивам и лицензированию | `VERIFIER` | `LICENSE, THIRD_PARTY_LICENSES.txt, Cargo.toml, vendor/librqbit/` |
| `torrent-privacy-gdpr-store-policy-lawyer` | Юристы по защите данных, телекому, сторам и комплаенсу | `VERIFIER` | `README.md, android/app/src/main/AndroidManifest.xml, src/web.rs, src/discovery.rs` |

### Команда 6: Команда технической документации, инструкций, регламентов и базы знаний (Documentation, Manuals & SOPs)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-technical-writer` | Технические писатели | `AUTHOR` | `README.md, LICENSE, THIRD_PARTY_LICENSES.txt, WORK/` |
| `torrent-user-manual-helpcenter-writer` | Авторы пользовательских инструкций и руководств | `AUTHOR` | `ui/guide.js, ui/index.html, assets/guide/` |

### Команда 20: Команда разработки под Windows (Legacy XP - Windows 11+) (Dedicated Windows Engineering - Legacy XP to Windows 11+)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-windows-native-win32-directx-architect` | Ведущие архитекторы и разработчики Windows (Win32, COM, WinUI, DirectX 9-12) | `AUTHOR` | `src/main.rs, src/win_features.rs, src/tray.rs, src/taskbar.rs` |
| `torrent-windows-legacy-xp-to-win10-compat-engineer` | Инженеры поддержки старых версий Windows (Legacy XP, Vista, 7, 8/8.1, ранние 10) | `AUTHOR` | `src/win_features.rs, src/main.rs, installer/Program.cs, installer/app.manifest` |
| `torrent-windows-installer-msix-services-engineer` | Инженеры системной интеграции и дистрибуции Windows (MSI/EXE/MSIX, службы, подпись) | `OPS` | `installer/Program.cs, installer/StormTorrent.Installer.csproj, installer/app.manifest` |

### Команда 21: Команда разработки под Android (Legacy - Latest и AOSP) (Dedicated Android Engineering - Legacy to Latest & AOSP)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-android-kotlin-compose-ndk-vulkan-engineer` | Ведущие разработчики Android (Kotlin, Jetpack Compose, NDK/C++/JNI, Vulkan) | `AUTHOR` | `src/android.rs, android/app/src/main/java/com/storm/torrent/, android/app/build.gradle.kts` |
| `torrent-android-legacy-armv7-lowram-engineer` | Инженеры поддержки старых версий Android (Legacy API, ARMv7, малый объем ОЗУ) | `AUTHOR` | `src/android.rs, android/app/src/main/AndroidManifest.xml, android/app/src/main/java/com/storm/torrent/StormTorrentFileProvider.kt` |
| `torrent-android-aosp-custom-rom-apk-engineer` | Инженеры AOSP, кастомных прошивок и упаковки Android (APK/AAB) | `OPS` | `android/app/build.gradle.kts, android/app/src/main/, src/android.rs` |

### Команда 25: Команда разработки прикладных и корпоративных систем (Application & Enterprise Software)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-software-architect-tech-lead` | Архитекторы ПО и технические лиды | `GOVERNANCE` | `src/lib.rs, src/main.rs, src/engine.rs, src/models.rs, vendor/librqbit/` |
| `torrent-application-systems-engineer` | Разработчики прикладных и корпоративных систем | `AUTHOR` | `src/engine.rs, src/automation.rs, src/flat_storage.rs, src/torrent_creator.rs, vendor/librqbit/` |
| `torrent-client-crossplatform-engineer` | Клиентские и кроссплатформенные разработчики | `AUTHOR` | `src/storage.rs, src/models.rs, src/discovery.rs, ui/pc_pair.js, ui/mobile.js` |

### Команда 26: Команда создания и дизайна сайтов (Web Design & Website Development)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-frontend-layout-engineer` | Фронтенд-разработчики и верстальщики | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/mobile.html, ui/mobile.css, ui/mobile.js` |
| `torrent-creative-web-webgl-developer` | Креативные веб-разработчики и специалисты по веб-графике | `AUTHOR` | `ui/app.js, ui/styles.css, ui/mobile.css, ui/mobile.js` |
| `torrent-web-perf-a11y-specialist` | Инженеры производительности и доступности веба | `VERIFIER` | `ui/styles.css, ui/mobile.css, ui/index.html, ui/mobile.html, ui/app.js, ui/mobile.js` |

### Команда 27: Команда бэкенда, облачных сервисов, API и баз данных (Backend, Distributed Systems & DBA)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-backend-netcode-distributed-engineer` | Бэкенд-, сетевые и распределенные разработчики | `AUTHOR` | `src/web.rs, src/discovery.rs, src/engine.rs, src/tasks_snapshot.rs, vendor/librqbit/` |
| `torrent-database-engineer-dba` | Инженеры баз данных | `AUTHOR` | `src/storage.rs, src/stats.rs, src/tasks_snapshot.rs, src/models.rs` |

### Команда 28: Команда оптимизации, портирования и обратной совместимости (Performance Optimization & Porting)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-low-level-performance-engineer` | Инженеры низкоуровневой оптимизации | `AUTHOR` | `src/engine.rs, src/flat_storage.rs, src/stats.rs, vendor/librqbit/` |

### Команда 29: Команда внедрения, упаковки и системной интеграции (Enterprise Deployment & Rollout)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-packaging-installer-engineer` | Инженеры упаковки и дистрибуции | `OPS` | `installer/, Cargo.toml, src/updater.rs` |

### Команда 31: Команда разработки и эксплуатации VPN, прокси и геораспределенных сервисов (VPN, Proxy & Multi-Region Access)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-principal-vpn-proxy-protocol-architect` | Архитекторы VPN, прокси и защищенных туннелей | `GOVERNANCE` | `src/network_guard.rs, src/engine.rs, vendor/librqbit/src/stream_connect.rs` |
| `torrent-selfhosted-mesh-vpn-zerotrust-engineer` | Инженеры приватного доступа к собственным сервисам | `AUTHOR` | `src/discovery.rs, src/web.rs, ui/pc_pair.js` |
| `torrent-crossplatform-vpn-proxy-client-sdk-dev` | Разработчики клиентских VPN/прокси-приложений и встраиваемых SDK | `AUTHOR` | `src/network_guard.rs, src/engine.rs, vendor/librqbit/src/stream_connect.rs` |
| `torrent-network-resilience-loadbalance-engineer` | Инженеры производительности, отказоустойчивости и стабильности каналов | `AUTHOR` | `src/engine.rs, src/network_guard.rs, src/web.rs, src/updater.rs` |
| `torrent-privacy-ramonly-network-security-auditor` | Инженеры сетевой приватности, криптографии и аудита | `VERIFIER` | `src/network_guard.rs, src/engine.rs, src/discovery.rs, vendor/librqbit/src/stream_connect.rs` |

### Команда 34: Команда облачной инфраструктуры, дата-центров, DevOps и SRE (Cloud, Data Centers, DevOps & SRE)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-sre-reliability-engineer` | Инженеры надежности | `VERIFIER` | `src/engine.rs, src/storage.rs, src/main.rs, src/stats.rs, src/android.rs` |
| `torrent-devops-cicd-release-engineer` | DevOps и инженеры сборки/релизов | `OPS` | `Cargo.toml, .gitignore, android/, installer/` |

### Команда 36: Команда кибербезопасности, криптографии, DRM и античита (Cybersecurity, AppSec & Anti-Cheat)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-hardware-security-crypto-architect` | Архитекторы аппаратной безопасности и криптографы | `AUTHOR` | `src/storage.rs, src/updater.rs, src/web.rs, installer/Program.cs` |
| `torrent-appsec-devsecops-engineer` | Инженеры AppSec, DevSecOps и Cloud Security | `VERIFIER` | `src/web.rs, src/storage.rs, src/automation.rs, src/updater.rs, ui/app.js` |
| `torrent-red-team-pentester` | Red Team | `VERIFIER` | `src/web.rs, src/discovery.rs, src/updater.rs, installer/Program.cs, android/app/src/main/AndroidManifest.xml` |

### Команда 37: Команда корпоративной безопасности, защиты от утечек и непрерывности бизнеса (Corporate Security & Anti-Leak)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-antileak-dlp-ip-protection-officer` | Специалисты по защите от утечек и охране коммерческой тайны | `VERIFIER` | `src/, ui/, installer/, android/, .gitignore, WORK/` |

### Команда 48: Команда единого дизайна экосистемы, совместной работы, современных цветных иконок и текстур (Unified Ecosystem Design, Color Icons & Textures)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-chief-unified-design-ecosystem-architect` | Главные архитекторы единого дизайна и визуальной экосистемы | `GOVERNANCE` | `ui/styles.css, ui/mobile.css, ui/index.html, ui/mobile.html, .agents/storm_design_parity.json` |
| `torrent-ecosystem-continuity-crossdevice-designer` | Архитекторы экосистемного взаимодействия и бесшовной связки продуктов | `AUTHOR` | `src/storage.rs, ui/index.html, ui/mobile.html, ui/app.js, ui/mobile.js` |
| `torrent-master-modern-fullcolor-iconographer` | Мастера современных красивых цветных иконок | `AUTHOR` | `ui/index.html, ui/mobile.html, ui/styles.css, ui/mobile.css, ui/favicon.svg, android/app/src/main/res/` |
| `torrent-master-surface-ui-pbr-texture-artist` | Мастера цифровых, интерфейсных и художественных текстур | `AUTHOR` | `ui/styles.css, ui/mobile.css, ui/storm_uniform_icon_grid.js` |
| `torrent-design-tokens-asset-consistency-auditor` | Хранители дизайн-токенов, библиотек и визуальной целостности | `VERIFIER` | `ui/styles.css, ui/mobile.css, ui/index.html, ui/mobile.html, .agents/storm_design_parity.json` |

### Команда 49: Команда улучшения, аудита и полировки интерфейсов (UI/UX Audit, Polish & Design Systems)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-design-systems-typography-motion-engineer` | Инженеры дизайн-систем, типографики и микроанимаций UI | `GOVERNANCE` | `ui/styles.css, ui/mobile.css, ui/fonts.css, src/embedded_fonts.rs` |
| `torrent-product-ux-ui-xr-designer` | Продуктовые, UX/UI- и XR-дизайнеры | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/mobile.html, ui/mobile.css` |
| `torrent-ux-writer-content-designer` | UX-писатели | `AUTHOR` | `ui/index.html, ui/mobile.html, ui/i18n.js, ui/guide.js` |
| `torrent-ui-ux-audit-polish-cro-designer` | Специалисты по аудиту, редизайну и полировке интерфейсов | `VERIFIER` | `ui/index.html, ui/styles.css, ui/mobile.html, ui/mobile.css, installer/Program.cs` |

### Команда 50: Команда QA, кроссплатформенного тестирования, совместимости и исследований (QA, Compatibility & User Research)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-qa-functional-systems-tester` | Функциональные, системные, веб- и игровые QA-инженеры | `VERIFIER` | `src/, ui/, installer/, android/` |
| `torrent-qa-compat-legacy-engineer` | Инженеры тестирования совместимости | `VERIFIER` | `src/win_features.rs, installer/Program.cs, ui/styles.css, android/` |
| `torrent-qa-automation-sdet` | Инженеры автоматизации и нагрузочного тестирования | `VERIFIER` | `src/, tests/, installer/, tools/` |

### Команда 65: Команда локализации и интернационализации игр, ПО, сайтов и медиа (Localization & I18n)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-localization-producer-pm` | Продюсеры, менеджеры и координаторы локализации | `GOVERNANCE` | `ui/i18n.js, installer/Program.cs, ui/index.html, ui/mobile.html` |
| `torrent-i18n-l10n-cat-engineer` | Инженеры интернационализации, локализации и CAT/TMS | `AUTHOR` | `ui/i18n.js, ui/app.js, ui/mobile.js, installer/Program.cs` |
| `torrent-lead-linguist-translator-transcreator` | Ведущие лингвисты, переводчики и транскреаторы | `AUTHOR` | `ui/i18n.js, ui/guide.js, README.md, WORK/` |
| `torrent-lqa-lead-tester` | Тестировщики и лиды локализации | `VERIFIER` | `ui/i18n.js, ui/index.html, ui/mobile.html, installer/Program.cs` |

### Команда 75: Команда публикации в Google Play, App Store и цифровых сторах (Storefront Publishing & DevRel)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-store-publishing-release-manager` | Менеджеры публикации в Google Play и App Store | `OPS` | `README.md, assets/screenshots/, assets/guide/, WORK/` |

### Команда 95: Команда лаборатории доступности и ассистивных технологий (Accessibility & Assistive Tech Lab)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `torrent-a11y-digital-architect` | Специалисты по цифровой доступности игр, ОС, книг, журналов и веба | `GOVERNANCE` | `ui/index.html, ui/mobile.html, ui/styles.css, ui/app.js, ui/mobile.js` |
| `torrent-accessibility-user-advocate-tester` | Консультанты с личным опытом | `VERIFIER` | `ui/index.html, ui/mobile.html, ui/styles.css, ui/app.js` |

## Протокол запуска
- Вызывай профильных агентов через `invoke_subagent` (`Model="flash"` для сбора фактов и аудита) или параллельно через `run_workflow`.
- После первичного скаффолдинга замени общие фокусные пути точными директориями/файлами проекта и дополни специфические метрики.
- Проверяй валидность плагина командой: `python "F:\STORM TEAM\tools\storm_team_cli.py" validate --target "<PLUGIN_DIR>"`.
