// ==========================================================================
// STORM TORRENT - Synced 1G1R / 1GAR Engine (ported from STORM MINERVA)
// Supports all 7 independent exclude flags:
// excludeBeta, excludeProto, excludeDemo, excludeSample, excludeUnl, excludePirate, excludeBios
// Exposes window.Storm1G1R and window.StormOneGOneR (and CommonJS module.exports)
// ==========================================================================
(function (root) {
  "use strict";

// ==========================================================================
// STORM MINERVA - УМНЫЕ ФИЛЬТРЫ 1G1R И 1GAR (ONE GAME, ONE ROM / ALL REGIONS)
// 1G1R: выбирает по одной лучшей последней версии каждой игры с учетом приоритета регионов.
// 1GAR: оставляет последние чистые ревизии для текущей платформы в каждом выбранном регионе,
//       сохраняя уникальные издания, тома и разные игры от разных издателей, и исключая
//       выбранные категории (Beta, Proto, Demo, Sample, Unl, Pirate, BIOS) и лишние регионы.
// ==========================================================================

const REGION_PRESETS = [
  {
    id: 'ru-eu-us-w-jp',
    label: 'Russia -> Europe -> USA -> World -> Japan',
    mainRegions: ['russia', 'europe', 'usa', 'world', 'japan'],
    order: ['russia', 'europe', 'usa', 'world', 'uk', 'germany', 'france', 'australia', 'canada', 'japan', 'brazil', 'korea', 'china', 'asia']
  },
  {
    id: 'eu-us-w-jp',
    label: 'Europe -> USA -> World -> Japan',
    mainRegions: ['europe', 'usa', 'world', 'japan'],
    order: ['europe', 'usa', 'world', 'uk', 'russia', 'australia', 'canada', 'germany', 'france', 'japan', 'brazil', 'korea', 'china', 'asia']
  },
  {
    id: 'us-eu-w-jp',
    label: 'USA -> Europe -> World -> Japan',
    mainRegions: ['usa', 'europe', 'world', 'japan'],
    order: ['usa', 'europe', 'world', 'canada', 'uk', 'russia', 'australia', 'japan', 'brazil', 'korea', 'china', 'asia']
  },
  {
    id: 'w-us-eu-jp',
    label: 'World -> USA -> Europe -> Japan',
    mainRegions: ['world', 'usa', 'europe', 'japan'],
    order: ['world', 'usa', 'europe', 'russia', 'uk', 'australia', 'japan', 'brazil', 'korea', 'china', 'asia']
  },
  {
    id: 'jp-us-eu-w-br-kr',
    label: 'Japan -> USA -> Europe -> World -> Brazil -> Korea',
    mainRegions: ['japan', 'usa', 'europe', 'world', 'brazil', 'korea'],
    order: ['japan', 'usa', 'europe', 'world', 'brazil', 'korea', 'asia', 'russia', 'china', 'taiwan', 'uk', 'australia', 'canada', 'germany', 'france', 'spain', 'italy']
  }
];

const ALL_SELECTABLE_REGIONS = [
  { key: 'japan', label: 'Japan' },
  { key: 'usa', label: 'USA' },
  { key: 'europe', label: 'Europe' },
  { key: 'world', label: 'World' },
  { key: 'brazil', label: 'Brazil' },
  { key: 'korea', label: 'Korea' },
  { key: 'russia', label: 'Russia' },
  { key: 'asia', label: 'Asia' },
  { key: 'china', label: 'China' },
  { key: 'taiwan', label: 'Taiwan' },
  { key: 'uk', label: 'UK' },
  { key: 'australia', label: 'Australia' },
  { key: 'canada', label: 'Canada' },
  { key: 'germany', label: 'Germany' },
  { key: 'france', label: 'France' },
  { key: 'spain', label: 'Spain' },
  { key: 'italy', label: 'Italy' }
];

const DEFAULT_EXCLUDE_FLAGS = Object.freeze({
  excludeBeta: true,
  excludeProto: true,
  excludeDemo: true,
  excludeSample: true,
  excludeUnl: true,
  excludePirate: true,
  excludeBios: true
});

const PRESET_ALIASES = {
  ru_first: 'ru-eu-us-w-jp',
  eu_first: 'eu-us-w-jp',
  us_first: 'us-eu-w-jp',
  w_first: 'w-us-eu-jp',
  jp_first: 'jp-us-eu-w-br-kr',
  'jp-us-eu-w': 'jp-us-eu-w-br-kr'
};

// --------------------------------------------------------------------------
// 7 РАЗДЕЛЬНЫХ КАТЕГОРИЙ ИСКЛЮЧЕНИЯ: Beta, Proto, Demo, Sample, Unl, Pirate, BIOS
// + отдельные битые дампы [b]
// --------------------------------------------------------------------------

// 1. Beta: бета-, альфа-, WIP-, pre-release- и отладочные сборки
const BETA_ONLY_RE = /(?:\(|\[)(?:\s*(?:beta|alpha|wip|pre-release|prerelease|debug(?:\s+version)?|test(?:\s+(?:cart|cartridge|program|rom|version|build|disc|disk))?)\b[^)\]]*|[^)\]]*\b(?:debug version|test build)\b[^)\]]*)(?:\)|\])/i;

// 2. Proto: прототипы, включая (Possible Proto) и (Putative Proto) в No-Intro
const PROTO_ONLY_RE = /(?:\(|\[)(?:\s*(?:proto|prototype)\b[^)\]]*|[^)\]]*\b(?:possible|putative)\s+proto(?:type)?\b[^)\]]*)(?:\)|\])/i;

// 3. Demo: демо, киоск-диски, триалы, превью, промо, конкурсные картриджи
const DEMO_ONLY_RE = /(?:\(|\[)(?:\s*(?:demo|kiosk|trial|trial movie|preview|previews|promo|promotional|teaser|competition cart|taikenban|tentou|playable|tech demo|auto demo|store demo|demo disc|otameshi|yokokuban|shishaban)\b[^)\]]*|[^)\]]*\b(?:trade demo|playable demo|kiosk demo|wi-fi kiosk|store demo|demo version|trial edition|sneak preview|interactive preview|media preview|non-interactive preview|visual preview disc|special preview disc|previews|otameshi disc|movie promo|soukan junbigou hibaihin)\b[^)\]]*)(?:\)|\])/i;

// 4. Sample: семпл-версии и семплеры
const SAMPLE_ONLY_RE = /(?:\(|\[)(?:\s*(?:sample|sampler)\b[^)\]]*|[^)\]]*\b(?:interactive sampler|promotional soundtrack sampler|demo sampler|soundtrack sampler)\b[^)\]]*)(?:\)|\])/i;

// 5. Unl: нелицензионные, aftermarket, хоумбрю, хаки
const UNL_ONLY_RE = /\(\s*(?:unl|unlicensed|aftermarket|homebrew|hack)\b[^)]*\)|\[\s*(?:h\d*|hack|unl|unlicensed)\s*\]/i;

// 6. Pirate: пиратские и бутлег-дампы
const PIRATE_ONLY_RE = /\(\s*(?:pirate|bootleg)\b[^)]*\)|\[\s*(?:p\d*|pirate|bootleg)\s*\]/i;

// 7. BIOS: системные BIOS, прошивки, чипы и служебные программы
const BIOS_ONLY_RE = /^\[?bios\]?|\(\s*(?:bios|program|enhancement chip|system|system application|firmware)\s*\)/i;

// Битые дампы No-Intro / GoodSets: [b], [b1], [b2]
const BAD_DUMP_RE = /\[\s*b\d*\s*\]/i;

// Номер диска / карты / стороны / части многодискового или многокарточного комплекта
const DISC_PAREN_RE = /\((?:(?:disc|disk|cd|side|tape|part|card)\s*([0-9a-z]+)(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*([0-9a-z]+))?|(play|game|install|bonus|user|program|data|scenario|system|opening|boot|master|utility|character)\s+(?:disc|disk))\)/i;
const DISC_STRIP_RE = /\s*\((?:(?:disc|disk|cd|side|tape|part|card)\s*[0-9a-z]+(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*[0-9a-z]+)?|(?:play|game|install|bonus|user|program|data|scenario|system|opening|boot|master|utility|character)\s+(?:disc|disk))\)/gi;

// Программные ревизии на текущей платформе:
// (Rev 0), (Rev 1)..(Rev 99), (Rev 1.01), (Rev 1A), (Rev A)..(Rev Z), (v1.00)..(v2.0.1), (Ver 1.1), (Version 1.2)
const REV_PAREN_RE = /^(rev|v|version|ver\.?)\s*[-]?\s*([0-9]+(?:\.[0-9]+)*[a-z]?|[a-z][0-9]*)$/i;
// Famicom Disk System Disk Version: (DV 1), (DV 2), (DV 7), (DV 13), (DV 2, 3)
const DV_PAREN_RE = /^DV\s*([0-9]+(?:\s*,\s*[0-9]+)*)$/i;
// NES PRG revision: (PRG0), (PRG1), (PRG 1)
const PRG_PAREN_RE = /^PRG\s*([0-9]+)$/i;
// SDK Release Update: (Release 1), (Release 1 Update 2)
const RELEASE_UPDATE_PAREN_RE = /^release\s+([0-9]+)(?:\s+update\s+([0-9]+))?$/i;
// Redump Revised Edition: (RE), (RE1), (RE2), (RE3), (RE-1), (RE 2)
const RE_EDITION_PAREN_RE = /^RE(?:[\s-]*([0-9]+))?$/i;
// Redump Revision: (R), (R1), (R2), (R3)
const R_REV_PAREN_RE = /^R[\s-]*([0-9]*)$/i;
// Обновления: (Update 1), (Update 2) - одиночный (Update) обрабатывается как тип контента (не ревизия)
const NUMBERED_UPDATE_PAREN_RE = /^update\s*[-]?\s*([0-9]+)$/i;
// Сборки: (Build 1234)
const BUILD_PAREN_RE = /^build\s+([0-9]+(?:\.[0-9]+)?)$/i;
// Заводские коды мастеринга / пресса Redump / Sega Saturn:
// (1M)..(99M), (1M, 2M), (1S)..(99S), (4S, 7S), (1A)..(99A), (1B)..(99B), (1C)..(99C), (1R)..(99R), (1W)..(99W), (2MB3), (DW0xxx)
const PRESSING_TOKEN_RE = /^(\d{1,3})([MSABCRW])(?:B?(\d+))?$/i;
const DW_RING_TOKEN_RE = /^DW0*([0-9]+)$/i;
// Redump PS1 / CD-i полная ревизия с EDC-секторами
const EDC_PAREN_RE = /^EDC$/i;
// Даты релиза: (YYYY-MM-DD), (YYYY-M-D), (YYYY-MM), (vYYYY-MM-DD), (YYYYMMDD), (Month, YYYY),
// (0_28_0-20180731), гибкие даты с точками/дефисами (8.6.91), (22.10.1993), (6-8-1992), (v13.08.90), (v28.7.1995)
const ISO_DATE_PAREN_RE = /^v?(\d{4})-(\d{1,2})(?:-(\d{1,2}))?$/i;
const COMPACT_DATE_PAREN_RE = /^(19\d{2}|20\d{2})(\d{2})(\d{2})(?:_\d+(?:-[a-z]{2})?(?:_v(\d+))?)?$/i;
const UNDERSCORE_VER_DATE_RE = /^(\d+)_(\d+)_(\d+)-(19\d{2}|20\d{2})(\d{2})(\d{2})$/;
const FLEX_DMY_DATE_RE = /^(v)?(\d{1,2})([.-])(\d{1,2})\3(\d{2}|\d{4})$/i;
const COMPOUND_VER_DATE_RE = /^((?:v|ver\.?|rev)?\s*[a-z]?[0-9]+(?:\.[0-9]+)*[a-z]?)\s+((?:19\d{2}|20\d{2})-\d{1,2}(?:-\d{1,2})?|\d{1,2}[.-]\d{1,2}[.-](?:\d{2}|\d{4}))$/i;
const MONTH_YEAR_PAREN_RE = /^(January|February|March|April|May|June|July|August|September|October|November|December),?\s+(19\d{2}|20\d{2})$/i;
const BROADCAST_VARIANT_RE = /\b(?:sega channel|seganet|disk writer|famicombox)\b/i;
const MONTH_NAME_MAP = {
  january: 1, february: 2, march: 3, april: 4, may: 5, june: 6,
  july: 7, august: 8, september: 9, october: 10, november: 11, december: 12
};
// Косметические теги региона производства диска и видеостандарта
const MADE_IN_PAREN_RE = /^made in\s+/i;
const VIDEO_STANDARD_PAREN_RE = /^(?:NTSC|PAL|PAL-M|SECAM|50Hz|60Hz)$/i;

// Альтернативные дампы той же ревизии и кряки
const ALT_PAREN_RE = /\(\s*alt(?:\s*([0-9a-z]+))?\s*\)/i;
const ALT_BRACKET_RE = /\[\s*a([0-9]*)\s*\]/i;
const CRACK_BRACKET_RE = /\[\s*(?:cr|t|f|h|m|o|b)\b[^\]]*\]/i;

// Кросс-платформенные переиздания, сборники на другие консоли, мини-консоли и эмулированные порты (-25000).
// Нативные цифровые площадки (WiiWare, DSiWare, XBLA, eShop, PSN) и современные физические картриджи
// (Limited Run, Strictly Limited, Retro-Bit, Piko, Columbus Circle) НЕ вырезаются как чужая платформа.
const CROSS_PLATFORM_REISSUE_RE = /virtual console|switch online|\bnso\b|classic mini|nes classic|snes classic|mega drive mini|genesis mini|pc engine mini|playstation classic|ps classic|turbografx-16 mini|astro city mini|egret ii mini|evercade|qubyte classics|atari 50|polymega|gamecube edition|animal crossing|e-reader edition|sega 3d classics|sega 3d fukkoku|sega smash pack|sega ages|sega classic collection|disney classic games|capcom town|capcom classics|konami collector'?s series|castlevania anniversary collection|contra anniversary collection|cowabunga collection|collection of mana|seiken densetsu collection|namcot collection|namco museum|aleste collection|8-bit adventure anthology|activision anthology|playchoice-10|mega-tech|lodgenet|wonderwitch|arcade archives|game & watch|sega gopher|sega reactor|radica|heartbeat catalyst|pokemon box|^nhl 06$|^gamecube$|^switch$|^steam$|^gog$|^itch\.io$|^humble$|^wii$|^wii u$|^3ds$|^ps2 classics$|^ps[2345]\s+classics?$|^ique$/i;

// Официальные переиздания (Rerelease) / (Re-release) / [Re-release] на ТОЙ ЖЕ платформе - более новая версия
const RERELEASE_PAREN_RE = /^(?:rerelease|re-release)(?:\s*([0-9]+))?$/i;
const RERELEASE_BRACKET_RE = /\[\s*(?:rerelease|re-release)(?:\s*([0-9]+))?\s*\]/i;

// Бюджетные серии, бутики и вторичные каналы на ТОЙ ЖЕ оригинальной платформе (-60: уступают
// оригиналу 90-х, но сохраняются если оригинала не существовало, например Ultracore / 40 Winks / Shantae Advance)
const NATIVE_VARIANT_RE = /budget|reprint|not for resale|\bnfr\b|greatest hits|platinum|playstation the best|playstation 2 the best|psp the best|psone books|major wave|superlite|value series|player'?s choice|sega all stars|sega classic\b|satakore|rockstar classics|shokai genteiban|genteiban|doukonban|dx pack|shokai seisanban|shokai tokutenban|deluxe pack|special disc|limited box|premium pack|premium package|gold edition|collector'?s edition|limited edition|special edition|bundle|bonus|pack-in-video|pack-in video|covermount|coverdisk|seganet|sega channel|\bnp\b|disk writer|famicombox|launch cart|limited run|strictly limited|retro-bit|iam8bit|fangamer|first press games|super rare games|columbus circle|piko interactive|pixelheart|toys'?r'?us|walmart edition/i;
const MODIFIED_PAREN_RE = /^(?:cracked|trained|fixed)$/i;

// Уникальные издания, тома и контентные версии на той же платформе, которые ДОЛЖНЫ сохраняться отдельно
// (например: Game no Kanzume Vol. 1/2, Game no Kanzume Otokuyou, Final Cut, Final Version, Jou/Ge, Datach, AGA, J-Cart)
const DISTINCT_EDITION_PAREN_RE = /^(?:game\s+no\s+kanzume\b.*|vol\.?\s*[0-9ivx]+|volume\s*[0-9ivx]+|jou|ge|chuu|zenpen|kouhen|\d+-bunya|final\s+cut|final\s+version|director'?s\s+cut|extended\s+cut|enhanced|datach|j-cart|aga|bunka\s+housou\s+special\s+version|ucc\s+xaqua\s+version|archimendes\s+hen|original\s+game\s+sound\s+edition|shouhin\s+golf\s+tournament\b.*|prize\s+card|2x\s+bass\s+pedal|performance|instrumental|mega\s+6)$/i;

// Мульти-ОС / мульти-железо (Project EGG, itch.io, GOG, Humble) и разные типы контента (DLC vs Update vs Theme)
const MULTI_PLATFORM_OS_PAREN_RE = /^(?:windows|linux|mac|windows,\s*linux|windows,\s*mac|linux,\s*mac|pc-8801|pc-8801mkiisr|pc-9801|pc-6001mkii|msx|msx2|x68000|fm-7|fm77av|x1|pc\s+engine|mega\s+drive|famicom\s+disk\s+system|pce|arcade|android|ios)$/i;
const CONTENT_TYPE_PAREN_RE = /^(?:dlc|update|embedded\s+update|patch|addon|theme|dynamic\s+theme|static\s+theme|avatar|soundtrack|extra)$/i;

// Известные издатели, которыми No-Intro различает РАЗНЫЕ игры с одинаковым названием
// (Spider-Man Sega vs Acclaim, Flintstones Taito vs Ocean, Indiana Jones Taito vs UBI Soft, Star Wars Namco vs Victor и т.д.)
const PUBLISHER_DISAMBIG_RE = /^(?:acclaim|taito|ocean|ubi\s*soft|namco|tengen|victor|sunsoft|konami|jaleco|kemco|hal\s+laboratory|activision|bulletproof|sega|imagineer|ie\s+institute|hudson(?:\s+soft)?|mindscape|dsi|vivendi|zoo\s+digital|ballistic|spectrum\s+holobyte|kyugo)$/i;

// Языковые теги в скобках: (En), (En,Fr,De,Es,It), (En-US,En-GB,Fr,De,Es,It), (Zh-Hant,Zh-Hans), (En+En,Fr,De), (Multi 5)
const LANG_CODE_TOKEN_RE = /^(?:En|Ja|Fr|De|Es|It|Nl|Pt|Sv|No|Da|Fi|Zh|Ko|Pl|Ru|Cs|Hu|El|Tr|He|Ar|Ro|Hr|Sk|Sl|Uk|Bg|Ca|Eu|Gd|Th|Vi|Id|Ms|Af|Is|Et|Lv|Lt|Sr|Mk|Multi(?:\s*[0-9]+)?)(?:-[A-Za-z]{2,4})?$/i;

// Строгий словарь точных токенов регионов (каждый токен в скобках проверяется целиком,
// поэтому слова "no" в "(Game no Kanzume)", "US" в "(US Course)" или "It" в англ. фразах НИКОГДА не дадут ложный регион!)
const STRICT_REGION_TOKEN_MAP = new Map([
  ['russia', 'russia'], ['rus', 'russia'], ['ru', 'russia'],
  ['europe', 'europe'], ['eur', 'europe'], ['eu', 'europe'],
  ['usa', 'usa'], ['u.s.a.', 'usa'], ['us', 'usa'], ['america', 'usa'],
  ['world', 'world'],
  ['uk', 'uk'], ['united kingdom', 'uk'],
  ['japan', 'japan'], ['jpn', 'japan'], ['jp', 'japan'],
  ['germany', 'germany'], ['ger', 'germany'], ['de', 'germany'],
  ['france', 'france'], ['fra', 'france'], ['fr', 'france'],
  ['spain', 'spain'], ['spa', 'spain'], ['es', 'spain'],
  ['italy', 'italy'], ['ita', 'italy'], ['it', 'italy'],
  ['australia', 'australia'], ['aus', 'australia'], ['au', 'australia'],
  ['canada', 'canada'], ['can', 'canada'], ['ca', 'canada'],
  ['korea', 'korea'], ['kor', 'korea'], ['kr', 'korea'],
  ['china', 'china'], ['chn', 'china'], ['cn', 'china'],
  ['taiwan', 'taiwan'], ['tw', 'taiwan'],
  ['hong kong', 'hong_kong'], ['hk', 'hong_kong'],
  ['asia', 'asia'],
  ['sweden', 'sweden'], ['swe', 'sweden'], ['se', 'sweden'],
  ['netherlands', 'netherlands'], ['holland', 'netherlands'], ['ned', 'netherlands'], ['nl', 'netherlands'],
  ['denmark', 'denmark'], ['den', 'denmark'], ['dk', 'denmark'],
  ['norway', 'norway'], ['nor', 'norway'], ['no', 'norway'],
  ['finland', 'finland'], ['fin', 'finland'], ['fi', 'finland'],
  ['scandinavia', 'scandinavia'], ['nordic', 'scandinavia'],
  ['belgium', 'belgium'], ['bel', 'belgium'], ['benelux', 'belgium'],
  ['austria', 'austria'], ['aut', 'austria'],
  ['switzerland', 'switzerland'], ['che', 'switzerland'], ['sui', 'switzerland'],
  ['poland', 'poland'], ['pol', 'poland'], ['pl', 'poland'],
  ['portugal', 'portugal'], ['por', 'portugal'], ['pt', 'portugal'],
  ['brazil', 'brazil'], ['bra', 'brazil'], ['br', 'brazil'],
  ['mexico', 'mexico'], ['mex', 'mexico'], ['mx', 'mexico'],
  ['latin america', 'latin_america'],
  ['greece', 'greece'], ['gre', 'greece'],
  ['ireland', 'ireland'], ['irl', 'ireland'],
  ['new zealand', 'new_zealand'], ['nz', 'new_zealand'],
  ['israel', 'israel'], ['isr', 'israel'],
  ['czech', 'czech'], ['cze', 'czech'],
  ['hungary', 'hungary'], ['hun', 'hungary'],
  ['turkey', 'turkey'], ['tur', 'turkey'],
  ['india', 'india'], ['ind', 'india'],
  ['south africa', 'south_africa'],
  ['argentina', 'argentina'], ['arg', 'argentina'],
  ['chile', 'chile'],
  ['ukraine', 'ukraine'], ['ukr', 'ukraine'],
  ['croatia', 'croatia'], ['hrv', 'croatia'],
  ['slovakia', 'slovakia'], ['svk', 'slovakia'],
  ['slovenia', 'slovenia'], ['svn', 'slovenia'],
  ['unknown', 'unknown']
]);

// Одиночные 2-3 буквенные аббревиатуры, которые в скобках вида (EU), (US), (JP), (UK), (RU) означают регион
const STANDALONE_REGION_ABBR_RE = /^(?:EU|EUR|PAL|US|USA|JP|JPN|UK|RU|RUS|AU|AUS|CA|CAN|KR|KOR|CN|CHN|TW|HK|BR|BRA|MX|MEX|GER|FRA|SPA|ITA|SWE|NED|NOR|DEN|FIN|POL|POR)$/i;

// 2-буквенные коды, которые в No-Intro в одиночных скобках (De), (Fr), (Es), (It), (Nl), (Pt), (Pl), (Sv), (No), (Da), (Fi)
// почти всегда являются ЯЗЫКОВЫМИ тегами, если рядом уже есть регион (например (Europe) (Fr) или (World) (Ru))
const AMBIGUOUS_LANG_OR_REGION_2LETTER_RE = /^(?:De|Fr|Es|It|Nl|Pt|Pl|Sv|No|Da|Fi|Ru)$/i;

function isLanguageOnlyParen(inner, hasExistingRegion = false) {
  if (!inner) return false;
  // Сохраняем дефис внутри BCP-47 кодов (En-US, En-GB, Fr-CA, Zh-Hant, Zh-Hans)!
  const parts = inner.split(/[\s,+/]+/).map(s => s.trim()).filter(Boolean);
  if (!parts.length) return false;

  if (parts.length === 1) {
    const p = parts[0];
    // (En), (Ja), (Zh), (Ko), (En-US), (Zh-Hant), (Multi) - всегда языки
    if (/^(?:En|Ja|Zh|Ko|Cs|Hu|El|Tr|He|Ar|Ro|Hr|Sk|Sl|Uk|Bg|Ca|Eu|Gd|Th|Vi|Id|Ms|Af|Is|Et|Lv|Lt|Sr|Mk|Multi)(?:-[A-Za-z]{2,4})?$/i.test(p)) {
      return true;
    }
    // Если основной регион уже найден (например "(Europe) (Fr)" или "(World) (Ru)"), 2-буквенный код в отдельных скобках - язык
    if (hasExistingRegion && AMBIGUOUS_LANG_OR_REGION_2LETTER_RE.test(p)) {
      return true;
    }
    if (STANDALONE_REGION_ABBR_RE.test(p)) return false;
    // Без предшествующего региона (Fr)/(De)/(Ru) в TOSEC может означать регион, но если это BCP-47 с дефисом (Fr-CA) - язык
    if (p.includes('-') && LANG_CODE_TOKEN_RE.test(p)) return true;
    return false;
  }

  // (Multi 5)
  if (/^Multi$/i.test(parts[0]) && parts.length === 2 && /^[0-9]+$/.test(parts[1])) {
    return true;
  }
  // Несколько токенов через запятую/плюс/слэш: (En,Fr,De,Es,It), (En-US,En-GB,Fr,De,Es,It), (En+En,Fr,De), (Es,It)
  return parts.every(p => LANG_CODE_TOKEN_RE.test(p));
}

function parseStrictRegionParen(inner) {
  if (!inner) return null;
  const parts = inner.split(/[,/+]+/).map(s => s.trim()).filter(Boolean);
  if (!parts.length) return null;
  const found = [];
  for (const part of parts) {
    const key = STRICT_REGION_TOKEN_MAP.get(part.toLowerCase());
    if (!key) return null; // Если хоть один токен не регион (например "Game no Kanzume Vol. 2") - это НЕ региональный блок!
    if (!found.includes(key)) found.push(key);
  }
  return found.length > 0 ? found : null;
}

function computeDateScore(y, m, d = 0) {
  if (y < 1970 || y > 2099 || m < 1 || m > 12 || d < 0 || d > 31) return 0;
  return y * 10000 + m * 100 + d;
}

function parseFlexibleDateToken(rawToken, preferMdy = false, allowVPrefix = true) {
  const tok = String(rawToken || '').trim();
  if (!tok) return 0;

  const iso = tok.match(ISO_DATE_PAREN_RE);
  if (iso) {
    const y = parseInt(iso[1], 10);
    const m = parseInt(iso[2], 10);
    const d = iso[3] ? parseInt(iso[3], 10) : 0;
    return computeDateScore(y, m, d);
  }

  const flex = tok.match(FLEX_DMY_DATE_RE);
  if (flex) {
    const hasV = Boolean(flex[1]);
    if (hasV && !allowVPrefix) return 0;
    const p1 = parseInt(flex[2], 10);
    const sep = flex[3];
    const p2 = parseInt(flex[4], 10);
    const yrRaw = flex[5];
    const yrNum = parseInt(yrRaw, 10);
    const isFourDigitYear = yrRaw.length === 4;

    // Для тегов с префиксом v (v13.08.90, v28.7.1995) требуем однозначные признаки даты,
    // чтобы не спутать с обычным semver (v1.2.81, v01.00.92, v4.0.83)
    if (hasV) {
      if (isFourDigitYear) {
        if (yrNum < 1970 || yrNum > 2099) return 0;
        if (p1 === 0 || p2 === 0 || p1 > 31 || p2 > 31) return 0;
        if (p1 <= 12 && p2 <= 12) return 0;
      } else {
        if (!(p1 >= 13 && p1 <= 31 && p2 >= 1 && p2 <= 12 && yrNum >= 70 && yrNum <= 99)) return 0;
      }
    }

    const y = isFourDigitYear ? yrNum : (yrNum >= 70 ? (1900 + yrNum) : (2000 + yrNum));
    if (y < 1970 || y > 2099 || p1 < 1 || p2 < 1 || p1 > 31 || p2 > 31) return 0;

    let day = p1;
    let month = p2;
    if (p1 > 12 && p2 <= 12) {
      day = p1;
      month = p2;
    } else if (p2 > 12 && p1 <= 12) {
      month = p1;
      day = p2;
    } else if (p1 <= 12 && p2 <= 12) {
      if (preferMdy) {
        month = p1;
        day = p2;
      } else {
        day = p1;
        month = p2;
      }
    } else {
      return 0;
    }
    if (sep === '-' && !isFourDigitYear && yrNum < 70 && p1 <= 12 && p2 <= 12) return 0;
    return computeDateScore(y, month, day);
  }

  return 0;
}

function parseVersionTokenStrict(rawVer) {
  const s = String(rawVer || '').trim();
  const m = s.match(/^(v|ver\.?|rev)?\s*[-]?\s*([0-9]+(?:\.[0-9]+)*[a-z]?|[a-z][0-9]*(?:\.[0-9]+)+)$/i);
  if (!m) return 0;
  const kind = (m[1] || 'v').toLowerCase();
  const val = m[2];
  // Варианты вида A1.2 (vA1.2 в Amiga): извлекаем базовую числовую часть
  const alphaNum = val.match(/^([a-z])([0-9]+(?:\.[0-9]+)*)$/i);
  if (alphaNum) {
    return parseRevisionScore(kind, alphaNum[2]);
  }
  return parseRevisionScore(kind, val);
}

function parseRevisionScore(prefix, rawVal) {
  const kind = String(prefix || '').toLowerCase();
  const val = String(rawVal || '').trim();
  if (!val) return 0;

  // Буквенная ревизия: (Rev A) = 10, (Rev B) = 20, (REV-C) = 30, (Ver. A1) = 10.1, (Ver. D1) = 40.1
  const letterMatch = val.match(/^([a-z])([0-9]*)$/i);
  if (letterMatch) {
    const base = (letterMatch[1].toLowerCase().charCodeAt(0) - 96) * 10;
    const sub = letterMatch[2] ? (parseInt(letterMatch[2], 10) * 0.1) : 0;
    return base + sub;
  }

  // Число + буква: (Rev 1A) = 10.1, (Rev 1B) = 10.2, (Rev 2A) = 20.1
  const numLetterMatch = val.match(/^([0-9]+)([a-z])$/i);
  if (numLetterMatch) {
    const num = parseInt(numLetterMatch[1], 10);
    const letterIdx = numLetterMatch[2].toLowerCase().charCodeAt(0) - 96;
    if (!Number.isNaN(num)) {
      return num * 10 + letterIdx * 0.1;
    }
  }

  // Числовые ревизии и semver: Rev 0..99, Rev 1.01, v1.00, v1.01, v1.02, v1.1, v1.10, v1.0.6, v2.00, v2.0.1
  const parts = val.split('.');
  const major = parseInt(parts[0], 10);
  if (Number.isNaN(major)) return 0;

  const minorRaw = parts.length > 1 ? parts[1] : '';
  const minorNum = minorRaw ? (parseInt(minorRaw, 10) || 0) : 0;
  const minorVal = minorRaw ? (minorRaw.length === 1 ? minorNum * 10 : minorNum) : 0;
  const patchNum = parts.length > 2 ? (parseInt(parts[2], 10) || 0) : 0;

  if (kind === 'rev') {
    if (major === 0 && minorVal === 0 && patchNum === 0) return 0.5;
    if (major === 0) return 0.5 + minorVal * 0.05 + patchNum * 0.0005;
    return major * 10 + minorVal * 0.05 + patchNum * 0.0005;
  }

  // Semver / Version: v0.x -> 0.1 + ..., v1.0/v1.00/v1.0.0 -> 0.5, далее строго монотонно
  if (major === 0) {
    return 0.1 + minorVal * 0.003 + patchNum * 0.00001;
  }
  if (major === 1 && minorVal === 0 && patchNum === 0) {
    return 0.5;
  }
  return 10 + (major - 1) * 1000 + minorVal + patchNum * 0.05;
}

function extractDiscTag(baseNoExt) {
  const re = new RegExp(DISC_PAREN_RE.source, 'gi');
  let numberedTag = '';
  let roleTag = '';
  let m;
  while ((m = re.exec(baseNoExt)) !== null) {
    if (m[1]) {
      const main = m[1].toLowerCase();
      const side = m[2] ? ('-side-' + m[2].toLowerCase()) : '';
      if (!numberedTag) numberedTag = main + side;
    } else if (m[3] && !roleTag) {
      roleTag = m[3].toLowerCase() + '-disc';
    }
  }
  return numberedTag || roleTag;
}

function parsePressingTokenScore(token) {
  const rm = token.match(PRESSING_TOKEN_RE);
  if (rm) {
    const num = parseInt(rm[1], 10);
    if (Number.isNaN(num)) return null;
    const letter = rm[2].toUpperCase();
    const letterTie = (letter.charCodeAt(0) - 64) * 0.01;
    const subTie = rm[3] ? (parseInt(rm[3], 10) * 0.001) : 0;
    return num + letterTie + subTie;
  }
  const dw = token.match(DW_RING_TOKEN_RE);
  if (dw) {
    const num = parseInt(dw[1], 10);
    if (Number.isNaN(num)) return null;
    return Math.min(num, 999) * 0.001;
  }
  return null;
}

function normalizePublisherKey(raw) {
  return String(raw || '').toLowerCase().replace(/\s+/g, '');
}

function getPresetById(rawPreset = 'ru-eu-us-w-jp') {
  const presetId = PRESET_ALIASES[rawPreset] || rawPreset;
  return REGION_PRESETS.find(p => p.id === presetId) || REGION_PRESETS[0];
}

function parseRomTitleInfo(rawFileName = '') {
  const name = String(rawFileName || '').split(/[\\/]/).pop().trim();
  const baseNoExt = name.replace(/\.[a-z0-9]{1,5}$/i, '');

  const isBetaOnly = BETA_ONLY_RE.test(baseNoExt);
  const isProto = PROTO_ONLY_RE.test(baseNoExt);
  const isDemo = DEMO_ONLY_RE.test(baseNoExt);
  const isSample = SAMPLE_ONLY_RE.test(baseNoExt);
  const isUnlOnly = UNL_ONLY_RE.test(baseNoExt);
  const isPirate = PIRATE_ONLY_RE.test(baseNoExt);
  const isBios = BIOS_ONLY_RE.test(baseNoExt);
  const isBadDump = BAD_DUMP_RE.test(baseNoExt);
  // Совместимость со старым полем isBeta / isUnl
  const isBeta = isBetaOnly || isProto || isDemo || isSample;
  const isUnl = isUnlOnly || isPirate;
  const isVerified = /\[\!\]/.test(baseNoExt);

  const altParenMatch = baseNoExt.match(ALT_PAREN_RE);
  const altBracketMatch = baseNoExt.match(ALT_BRACKET_RE);
  const isAlt = Boolean(altParenMatch || altBracketMatch);
  const altIndex = altParenMatch
    ? (parseInt(altParenMatch[1] || '1', 10) || 1)
    : (altBracketMatch ? (parseInt(altBracketMatch[1] || '1', 10) || 1) : 0);

  const isCrackedOrModified = CRACK_BRACKET_RE.test(baseNoExt);
  const discTag = extractDiscTag(baseNoExt);

  // Разбираем ВСЕ скобочные теги: регионы, языки, программные ревизии,
  // заводские коды мастеринга (1M..99M, 1S..99S, 1A..99W, DW0xxx), (RE)/(R), (DV N),
  // (Update N), (Build), (EDC), даты, уникальные издания, издателей, кросс-платформенные порты и нативные варианты.
  const parens = baseNoExt.match(/\(([^)]+)\)/g) || [];
  const regions = [];
  let hasPalFallback = false;
  let hasRussianLang = false;
  let hasEnglishLang = false;
  let hasExplicitLangTag = false;
  let langCount = 0;
  let revScore = 0;
  let pressingScore = 0;
  let buildScore = 0;
  let dateScore = 0;
  let hasEdc = false;
  let isCrossPlatformReissue = false;
  let crossPlatformPortTag = '';
  const bracketRereleaseMatch = RERELEASE_BRACKET_RE.exec(baseNoExt);
  let rereleaseScore = bracketRereleaseMatch ? (parseInt(bracketRereleaseMatch[1] || '1', 10) || 1) : 0;
  let isSecondaryVariant = false;
  let isBroadcastChannel = false;
  let extraTagCount = 0;
  const distinctEditionTags = [];
  let platformOrOsTag = '';
  let contentTypeTag = '';
  let publisherTag = '';

  // Предсканируем регионные теги, чтобы корректно интерпретировать неоднозначные даты вроде (4.6.91) и (2.22.89)
  const preRegions = [];
  for (const p of parens) {
    const inner = p.slice(1, -1).trim();
    const sr = parseStrictRegionParen(inner);
    if (sr) {
      for (const rk of sr) {
        if (!preRegions.includes(rk)) preRegions.push(rk);
      }
    }
  }
  const preferMdyDate = preRegions.includes('usa') && !preRegions.includes('europe');

  for (const p of parens) {
    const inner = p.slice(1, -1).trim();

    // 1. Строгий языковой блок (En), (En,Fr,De,Es,It), (En-US,En-GB,Fr,De,Es,It), (Zh-Hant,Zh-Hans), (En+En,Fr,De)
    if (isLanguageOnlyParen(inner, regions.length > 0)) {
      hasExplicitLangTag = true;
      const langTokens = inner.split(/[\s,+/]+/).map(s => s.trim()).filter(Boolean);
      langCount = Math.max(langCount, langTokens.length);
      if (langTokens.some(tok => /^Ru(?:-[A-Za-z]{2,4})?$/i.test(tok))) hasRussianLang = true;
      if (langTokens.some(tok => /^En(?:-[A-Za-z]{2,4})?$/i.test(tok))) hasEnglishLang = true;
      continue;
    }

    // 2. Диск / Карта (Disc 1), (Disk 1 of 2 Side A), (Card 1..5), (User Disk), (Play Disc), (Bonus Disc)
    if (DISC_PAREN_RE.test(p)) {
      continue;
    }

    // 3. Альтернативные/взломанные скобочные теги
    if (ALT_PAREN_RE.test(p) || MODIFIED_PAREN_RE.test(inner)) {
      if (MODIFIED_PAREN_RE.test(inner)) isSecondaryVariant = true;
      continue;
    }

    // 4. Уникальные издания, тома и контентные версии на той же платформе
    //    (Game no Kanzume Vol. 1/2, Game no Kanzume Otokuyou, Final Cut, Final Version, Jou/Ge, Datach, AGA, J-Cart и т.д.)
    if (DISTINCT_EDITION_PAREN_RE.test(inner)) {
      distinctEditionTags.push(inner.toLowerCase().replace(/\s+/g, ' '));
      continue;
    }

    // 5. Мульти-ОС / мульти-железо (Project EGG, PC Digital) и тип контента (DLC / Update / Theme / Soundtrack)
    if (MULTI_PLATFORM_OS_PAREN_RE.test(inner)) {
      platformOrOsTag = inner.toLowerCase().replace(/\s+/g, ' ');
      continue;
    }
    if (CONTENT_TYPE_PAREN_RE.test(inner)) {
      contentTypeTag = inner.toLowerCase().replace(/\s+/g, ' ');
      continue;
    }

    // 6. Известный издатель для различения разных игр с одним названием (Taito vs UBI Soft, Sega vs Acclaim, Namco vs Victor)
    if (PUBLISHER_DISAMBIG_RE.test(inner)) {
      publisherTag = normalizePublisherKey(inner);
      continue;
    }

    // 7. Кросс-платформенные переиздания на другие консоли/ПК/сборники (-25000)
    const commaParts = inner.split(',').map(s => s.trim()).filter(Boolean);
    const matchedReissue = commaParts.find(cp => CROSS_PLATFORM_REISSUE_RE.test(cp))
      || (CROSS_PLATFORM_REISSUE_RE.test(inner) ? inner : '');
    if (matchedReissue) {
      isCrossPlatformReissue = true;
      crossPlatformPortTag = matchedReissue.toLowerCase();
      continue;
    }

    // 8A. Однозначные v-даты вроде (v13.08.90), (v28.7.1995), (v17.10.2017) - НЕ считаем их semver-версией!
    if (/^v\d{1,2}\.\d{1,2}\.(?:\d{2}|\d{4})$/i.test(inner)) {
      const vDate = parseFlexibleDateToken(inner, preferMdyDate, true);
      if (vDate > 0) {
        dateScore = Math.max(dateScore, vDate);
        continue;
      }
    }

    // 8B. Составной тег <версия> <дата> внутри одних скобок: (v1.01 22.10.1993), (v1.04 2.28.88),
    //     (v1.05 1988-03-31), (v2.0e 1990-10-17), (v2.0B 2.22.89), (vA1.2 1988-08-19), (v4 18.3.91)
    const cvd = inner.match(COMPOUND_VER_DATE_RE);
    if (cvd) {
      const parsedDate = parseFlexibleDateToken(cvd[2], preferMdyDate, false);
      if (parsedDate > 0) {
        const parsedVer = parseVersionTokenStrict(cvd[1]);
        if (parsedVer > 0) revScore = Math.max(revScore, parsedVer);
        dateScore = Math.max(dateScore, parsedDate);
        continue;
      }
    }

    // 8. Программная ревизия: (Rev A), (Rev 1), (Rev 1A), (v1.02), (Version 2.0), (Ver 1.1)
    //    и составные 3DS/Wii/Switch версии: (v2.1.0, v2080), (v1.2, v2096)
    const rmSingle = inner.match(REV_PAREN_RE);
    if (rmSingle) {
      revScore = Math.max(revScore, parseRevisionScore(rmSingle[1], rmSingle[2]));
      continue;
    }
    if (commaParts.length > 1 && commaParts.every(cp => REV_PAREN_RE.test(cp))) {
      let bestPrimary = 0;
      let tieBonus = 0;
      for (const cp of commaParts) {
        const cm = cp.match(REV_PAREN_RE);
        if (!cm) continue;
        if (cm[2].includes('.')) {
          bestPrimary = Math.max(bestPrimary, parseRevisionScore(cm[1], cm[2]));
        } else {
          const n = parseInt(cm[2], 10);
          if (!Number.isNaN(n)) {
            if (bestPrimary > 0 || commaParts.some(x => x.includes('.'))) {
              tieBonus = Math.max(tieBonus, Math.min(n, 999999) * 0.0001);
            } else {
              bestPrimary = Math.max(bestPrimary, parseRevisionScore(cm[1], cm[2]));
            }
          }
        }
      }
      if (bestPrimary > 0 || tieBonus > 0) {
        revScore = Math.max(revScore, bestPrimary + tieBonus);
        continue;
      }
    }

    // 9. Famicom Disk System Disk Version: (DV 1), (DV 2), (DV 7), (DV 13), (DV 2, 3)
    const dvm = inner.match(DV_PAREN_RE);
    if (dvm) {
      const nums = dvm[1].split(',').map(s => parseInt(s.trim(), 10)).filter(n => !Number.isNaN(n));
      if (nums.length > 0) {
        revScore = Math.max(revScore, Math.max(...nums) * 10);
      }
      continue;
    }

    // 10. NES (PRG0), (PRG1), (PRG2)
    const prgm = inner.match(PRG_PAREN_RE);
    if (prgm) {
      const n = parseInt(prgm[1], 10);
      if (!Number.isNaN(n)) {
        revScore = Math.max(revScore, n === 0 ? 0.5 : n * 10);
      }
      continue;
    }

    // 11. SDK (Release 1), (Release 1 Update 2)
    const relUpd = inner.match(RELEASE_UPDATE_PAREN_RE);
    if (relUpd) {
      const r = parseInt(relUpd[1], 10) || 1;
      const u = relUpd[2] ? (parseInt(relUpd[2], 10) || 0) : 0;
      revScore = Math.max(revScore, r * 10 + u * 2);
      continue;
    }

    // 12. Redump Revised Edition: (RE) -> 10, (RE1) -> 11, (RE2) -> 20, (RE3) -> 30
    const reEd = inner.match(RE_EDITION_PAREN_RE);
    if (reEd) {
      let sc = 10;
      if (reEd[1]) {
        const n = parseInt(reEd[1], 10);
        if (!Number.isNaN(n) && n > 0) {
          sc = n === 1 ? 11 : (n <= 99 ? n * 10 : (10 + Math.min(n, 999) * 0.05));
        }
      }
      revScore = Math.max(revScore, sc);
      continue;
    }

    // 13. Redump Revision: (R) -> 10, (R1) -> 10, (R2) -> 20, (R3) -> 30
    const rRev = inner.match(R_REV_PAREN_RE);
    if (rRev) {
      const n = rRev[1] ? parseInt(rRev[1], 10) : 1;
      const sc = (!Number.isNaN(n) && n > 0) ? (n * 10) : 10;
      revScore = Math.max(revScore, sc);
      continue;
    }

    // 14. Нумерованные (Update 1), (Update 2)
    const um = inner.match(NUMBERED_UPDATE_PAREN_RE);
    if (um) {
      const n = parseInt(um[1], 10) || 1;
      revScore = Math.max(revScore, 5 + n * 5);
      continue;
    }

    // 15. Заводской код мастеринга / пресса: (1M)..(99M), (1M, 2M), (4S, 7S), (1A)..(99W), (DW0xxx)
    if (commaParts.length > 0) {
      const pressScores = commaParts.map(parsePressingTokenScore);
      if (pressScores.every(s => s !== null)) {
        pressingScore = Math.max(pressingScore, ...pressScores);
        continue;
      }
    }

    // 16. (Build N)
    const bm = inner.match(BUILD_PAREN_RE);
    if (bm) {
      const bn = parseFloat(bm[1]);
      if (!Number.isNaN(bn)) buildScore = Math.max(buildScore, bn);
      continue;
    }

    // 17. (EDC) - полная ревизия сектора EDC (PS1 / CD-i)
    if (EDC_PAREN_RE.test(inner)) {
      hasEdc = true;
      continue;
    }

    // 18. Даты: (YYYY-MM-DD), (YYYY-M-D), (vYYYY-MM-DD), (YYYY-MM), (Month, YYYY), (YYYYMMDD), (0_28_0-20180731),
    //     а также даты с точками/дефисами (8.6.91), (22.10.1993), (6-8-1992), (10-12-92)
    const dm = inner.match(ISO_DATE_PAREN_RE);
    if (dm) {
      const y = parseInt(dm[1], 10);
      const m = parseInt(dm[2], 10);
      const d = dm[3] ? parseInt(dm[3], 10) : 0;
      const ds = computeDateScore(y, m, d);
      if (ds > 0) dateScore = Math.max(dateScore, ds);
      continue;
    }
    const flexDate = parseFlexibleDateToken(inner, preferMdyDate, true);
    if (flexDate > 0) {
      dateScore = Math.max(dateScore, flexDate);
      continue;
    }
    const mym = inner.match(MONTH_YEAR_PAREN_RE);
    if (mym) {
      const m = MONTH_NAME_MAP[mym[1].toLowerCase()] || 1;
      const y = parseInt(mym[2], 10);
      dateScore = Math.max(dateScore, computeDateScore(y, m, 0));
      continue;
    }
    const uvd = inner.match(UNDERSCORE_VER_DATE_RE);
    if (uvd) {
      const maj = parseInt(uvd[1], 10);
      const min = parseInt(uvd[2], 10);
      const pat = parseInt(uvd[3], 10);
      const y = parseInt(uvd[4], 10);
      const m = parseInt(uvd[5], 10);
      const d = parseInt(uvd[6], 10);
      revScore = Math.max(revScore, 10 + maj * 100 + min + pat * 0.01);
      dateScore = Math.max(dateScore, computeDateScore(y, m, d));
      continue;
    }
    const cdm = inner.match(COMPACT_DATE_PAREN_RE);
    if (cdm) {
      const y = parseInt(cdm[1], 10);
      const m = parseInt(cdm[2], 10);
      const d = parseInt(cdm[3], 10);
      const ds = computeDateScore(y, m, d);
      if (ds > 0) {
        dateScore = Math.max(dateScore, ds);
        if (cdm[4]) buildScore = Math.max(buildScore, parseInt(cdm[4], 10) || 0);
        continue;
      }
    }

    // 19. (Made in EU / USA / Japan) и (NTSC) / (PAL)
    if (MADE_IN_PAREN_RE.test(inner)) {
      continue;
    }
    if (VIDEO_STANDARD_PAREN_RE.test(inner)) {
      if (/^PAL$/i.test(inner)) hasPalFallback = true;
      continue;
    }

    // 20A. Официальное переиздание (Rerelease) / (Re-release) / (Rerelease 2) - более новая версия на той же платформе
    const rereleaseMatch = RERELEASE_PAREN_RE.exec(inner);
    if (rereleaseMatch) {
      const rrNum = rereleaseMatch[1] ? (parseInt(rereleaseMatch[1], 10) || 1) : 1;
      rereleaseScore = Math.max(rereleaseScore, rrNum);
      continue;
    }

    // 20B. Бюджетные серии и вторичные варианты на ТОЙ ЖЕ платформе (тай-брейкер при равной версии/дате)
    if (NATIVE_VARIANT_RE.test(inner)) {
      isSecondaryVariant = true;
      if (BROADCAST_VARIANT_RE.test(inner)) {
        isBroadcastChannel = true;
      }
      continue;
    }

    // 21. Строгое распознавание региональных блоков (ТОЛЬКО если все токены в скобках - реальные регионы!)
    const strictRegs = parseStrictRegionParen(inner);
    if (strictRegs) {
      for (const rk of strictRegs) {
        if (!regions.includes(rk)) regions.push(rk);
      }
      continue;
    }

    extraTagCount += 1;
  }

  // Если явного региона не было, но был тег (PAL) - используем Europe как фолбэк (актуально для TOSEC / Atari)
  if (regions.length === 0 && hasPalFallback) {
    regions.push('europe');
  }

  // Чистое базовое имя игры + суффикс уникального издания/тома (если есть)
  const baseTitleKey = baseNoExt
    .replace(/\s*\([^)]*\)/g, '')
    .replace(/\s*\[[^\]]*\]/g, '')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();

  let titleKey = baseTitleKey || baseNoExt.toLowerCase();
  if (distinctEditionTags.length > 0) {
    distinctEditionTags.sort();
    titleKey += ' || ed:' + distinctEditionTags.join('|');
  }
  if (platformOrOsTag) {
    titleKey += ' || os:' + platformOrOsTag;
  }
  if (contentTypeTag) {
    titleKey += ' || ct:' + contentTypeTag;
  }

  // Сигнатура релиза (игнорируем номер диска/карты, чтобы многодисковые комплекты держались вместе)
  const releaseKey = baseNoExt
    .replace(DISC_STRIP_RE, '')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();

  return {
    titleKey,
    baseTitleKey: baseTitleKey || baseNoExt.toLowerCase(),
    releaseKey,
    discTag,
    publisherTag,
    distinctEditionTags,
    platformOrOsTag,
    contentTypeTag,
    regions,
    hasRussianLang,
    hasEnglishLang,
    hasExplicitLangTag,
    langCount,
    revScore,
    rereleaseScore,
    pressingScore,
    buildScore,
    dateScore,
    hasEdc,
    isCrossPlatformReissue,
    isCrossPlatformPort: isCrossPlatformReissue,
    crossPlatformPortTag,
    isAlt,
    altIndex,
    isSecondaryVariant,
    isBroadcastChannel,
    isCrackedOrModified,
    extraTagCount,
    baseLen: baseNoExt.length,
    isBeta,
    isBetaOnly,
    isProto,
    isDemo,
    isSample,
    isUnl,
    isUnlOnly,
    isPirate,
    isBios,
    isBadDump,
    isVerified
  };
}

/**
 * Проверяет, подлежит ли ROM исключению согласно 7 независимым флагам
 * (по умолчанию все 7 категорий скрываются: true).
 */
function resolveExcludeFlags(options = {}) {
  return {
    excludeBeta: options.excludeBeta !== false,
    excludeProto: options.excludeProto !== false,
    excludeDemo: options.excludeDemo !== false,
    excludeSample: options.excludeSample !== false,
    excludeUnl: options.excludeUnl !== false,
    excludePirate: options.excludePirate !== false,
    excludeBios: options.excludeBios !== false,
    excludeBadDump: options.excludeBadDump !== false
  };
}

function shouldExcludeByCategory(info, flags) {
  if (flags.excludeBeta && info.isBetaOnly) return true;
  if (flags.excludeProto && info.isProto) return true;
  if (flags.excludeDemo && info.isDemo) return true;
  if (flags.excludeSample && info.isSample) return true;
  if (flags.excludeUnl && info.isUnlOnly) return true;
  if (flags.excludePirate && info.isPirate) return true;
  if (flags.excludeBios && info.isBios) return true;
  if (flags.excludeBadDump && info.isBadDump) return true;
  return false;
}

/**
 * Разделяет РАЗНЫЕ игры с одинаковым названием, которые No-Intro помечает разными издателями
 * (например: Flintstones Taito vs Ocean, Spider-Man Sega vs Acclaim, Indiana Jones Taito vs UBI Soft,
 * Star Wars Namco vs Victor, Pac-Man Namco vs Tengen), не создавая дублей из-за старых имен DAT.
 */
function resolveEffectiveTitleKeys(activeParsed) {
  const byTitle = new Map();
  for (const p of activeParsed) {
    if (!byTitle.has(p.info.titleKey)) byTitle.set(p.info.titleKey, []);
    byTitle.get(p.info.titleKey).push(p);
  }

  for (const [tk, list] of byTitle.entries()) {
    const publishers = new Set();
    for (const p of list) {
      if (p.info.publisherTag) publishers.add(p.info.publisherTag);
    }
    if (publishers.size < 2) {
      for (const p of list) p.effectiveTitleKey = tk;
      continue;
    }

    // В группе >= 2 разных издателей: каждый издатель получает свой отдельный слот!
    const pubItems = list.filter(p => p.info.publisherTag);
    for (const p of list) {
      if (p.info.publisherTag) {
        p.effectiveTitleKey = `${tk} || pub:${p.info.publisherTag}`;
        continue;
      }
      // Элемент без тега издателя (например старое имя DAT "Indiana Jones (USA).zip" рядом с "(USA) (Taito).zip"):
      // если есть файл с издателем в том же регионе и тем же размером ROM (+-64 байта ZIP-заголовка), склеиваем их в один слот!
      const pSize = Number(p.item.size || 0);
      let matchedPub = '';
      if (pSize > 0) {
        for (const pi of pubItems) {
          const sameRegion = p.info.regions.some(r => pi.info.regions.includes(r));
          if (!sameRegion) continue;
          const piSize = Number(pi.item.size || 0);
          if (piSize > 0 && Math.abs(pSize - piSize) <= 64) {
            matchedPub = pi.info.publisherTag;
            break;
          }
        }
      }
      p.effectiveTitleKey = matchedPub ? `${tk} || pub:${matchedPub}` : tk;
    }
  }
}

function computeQualityTier(info) {
  let tier = 0;
  if (info.isCrossPlatformReissue) tier -= 25000;
  if (info.isBadDump) tier -= 60000;
  else if (info.isCrackedOrModified) tier -= 600;
  if (info.isBetaOnly) tier -= 50000;
  if (info.isProto) tier -= 52000;
  if (info.isDemo) tier -= 48000;
  if (info.isSample) tier -= 47000;
  if (info.isUnlOnly) tier -= 40000;
  if (info.isPirate) tier -= 42000;
  if (info.isBios) tier -= 35000;
  return tier;
}

function computeEffectiveRevRank(info) {
  // Точный ранг без потери различий на больших версиях (v855.04 > v855.01, v2.3 > v2.1).
  // (Rerelease) получает +11.25, чтобы обгонять базовый релиз (0) и (Rev A) (10),
  // но уступать явно более высоким номерам версий вроде (v2.1) (1020) и (v8.5.1) (7060.05).
  return (info.revScore || 0) + (info.rereleaseScore > 0 ? (11.25 + Math.min(info.rereleaseScore - 1, 10)) : 0);
}

/**
 * Строгий иерархический компаратор качества/свежести ревизий (возвращает >0, если a лучше b).
 * Гарантирует, что более высокая версия (v2.3 > v2.1, v855.04 > v855.01) и более свежая дата
 * (при наличии дат у обоих кандидатов, например Cybercon III 8.6.91 Budget vs 4.6.91)
 * ВСЕГДА побеждают тай-брейкеры (Budget / Compilation / extraTagCount / baseLen).
 */
function compareEntryRank(a, b) {
  // 1. Внешний ранг режима (в 1G1R: регион и приоритетный язык; в 1GAR: 0)
  const regDiff = (a.regionRank || 0) - (b.regionRank || 0);
  if (regDiff !== 0) return regDiff;

  const ai = a.info;
  const bi = b.info;
  if (!ai || !bi) return 0;

  // 2. Уровень целостности/категории/кросс-платформы
  const tierDiff = computeQualityTier(ai) - computeQualityTier(bi);
  if (tierDiff !== 0) return tierDiff;

  // 3. Чистый оригинал выше (Alt)
  const aAlt = ai.isAlt ? -(500 + Math.min(ai.altIndex, 10) * 10) : 0;
  const bAlt = bi.isAlt ? -(500 + Math.min(bi.altIndex, 10) * 10) : 0;
  if (aAlt !== bAlt) return aAlt - bAlt;

  // 4. Точный ранг программной ревизии и официального (Rerelease)
  const revDiff = computeEffectiveRevRank(ai) - computeEffectiveRevRank(bi);
  if (revDiff !== 0) return revDiff;

  // 5. Более свежая дата релиза (если дата указана у обоих не-трансляционных релизов)
  const aDate = !ai.isBroadcastChannel ? (ai.dateScore || 0) : 0;
  const bDate = !bi.isBroadcastChannel ? (bi.dateScore || 0) : 0;
  if (aDate > 0 && bDate > 0 && aDate !== bDate) return aDate - bDate;

  // 6. Заводские коды мастеринга / пресса (7S > 4S, 3M > 2M > 1M)
  const pressDiff = (ai.pressingScore || 0) - (bi.pressingScore || 0);
  if (pressDiff !== 0) return pressDiff;

  // 7. Build, EDC, верификация [!]
  const buildDiff = (ai.buildScore || 0) - (bi.buildScore || 0);
  if (buildDiff !== 0) return buildDiff;
  const edcDiff = (ai.hasEdc ? 1 : 0) - (bi.hasEdc ? 1 : 0);
  if (edcDiff !== 0) return edcDiff;
  const verDiff = (ai.isVerified ? 1 : 0) - (bi.isVerified ? 1 : 0);
  if (verDiff !== 0) return verDiff;

  // 8. Тонкий регионально-языковой тай-брейкер (в 1GAR: точный регион + английский при равной ревизии/дате)
  const tieDiff = (a.tieBias || 0) - (b.tieBias || 0);
  if (tieDiff !== 0) return tieDiff;

  // 9. Бюджетные/вторичные издания уступают оригиналу только при РАВНОЙ версии и дате
  const secDiff = (ai.isSecondaryVariant ? -1 : 0) - (bi.isSecondaryVariant ? -1 : 0);
  if (secDiff !== 0) return secDiff;

  // 10. Число лишних скобочных тегов и длина имени
  const extraDiff = (bi.extraTagCount || 0) - (ai.extraTagCount || 0);
  if (extraDiff !== 0) return extraDiff;
  return (bi.baseLen || 0) - (ai.baseLen || 0);
}

/**
 * Добирает недостающие диски/карты многодискового релиза, если в Redump/No-Intro новая ревизия
 * (например, (Rev 1) или (4M)) вышла только для части дисков комплекта.
 */
function selectBestItemsInGroup(buckets, keptIds) {
  let bestBucket = null;
  for (const bucket of buckets) {
    if (!bestBucket || compareEntryRank(bucket.bestEntry, bestBucket.bestEntry) > 0) {
      bestBucket = bucket;
    }
  }
  if (!bestBucket) return;

  const winningDiscs = new Set(bestBucket.items.map(e => e.discTag).filter(Boolean));
  if (winningDiscs.size === 0) {
    for (const entry of bestBucket.items) keptIds.add(entry.id);
    // Если у первого диска нет тега (Disc 1), но есть явный (Disc 2)/(Disc 3) без отдельного Disc 1 - сохраняем их
    let hasExplicitDisc1 = false;
    const extraHigherDiscs = new Map();
    for (const bucket of buckets) {
      for (const entry of bucket.items) {
        if (!entry.discTag) continue;
        if (entry.discTag === '1' || entry.discTag === 'a') {
          hasExplicitDisc1 = true;
        } else {
          const prev = extraHigherDiscs.get(entry.discTag);
          if (!prev || compareEntryRank(entry, prev) > 0) extraHigherDiscs.set(entry.discTag, entry);
        }
      }
    }
    if (!hasExplicitDisc1 && extraHigherDiscs.size > 0) {
      for (const entry of extraHigherDiscs.values()) keptIds.add(entry.id);
    }
    return;
  }

  // Многодисковая/многокарточная игра: для КАЖДОГО диска/карты выбираем самую свежую версию в этой группе
  const bestByDisc = new Map();
  for (const bucket of buckets) {
    for (const entry of bucket.items) {
      if (!entry.discTag) continue;
      const prev = bestByDisc.get(entry.discTag);
      if (!prev || compareEntryRank(entry, prev) > 0) {
        bestByDisc.set(entry.discTag, entry);
      }
    }
  }
  for (const entry of bestByDisc.values()) {
    keptIds.add(entry.id);
  }
}

/**
 * Определяет, является ли сам торрент целиком коллекцией портов / саундтреков / карточек
 * (например, PS2 Classics, Evercade, Nintendo Music, amiibo), чтобы не вычистить 100% файлов.
 */
function detectNativePortTorrent(parsedItems) {
  if (parsedItems.length < 15) return false;
  const byTag = new Map();
  let totalPortCount = 0;
  for (const p of parsedItems) {
    if (p.info.isCrossPlatformPort && p.info.crossPlatformPortTag) {
      totalPortCount++;
      byTag.set(p.info.crossPlatformPortTag, (byTag.get(p.info.crossPlatformPortTag) || 0) + 1);
    }
  }
  if ((totalPortCount / parsedItems.length) >= 0.7) return true;
  let maxTagCount = 0;
  for (const c of byTag.values()) {
    if (c > maxTagCount) maxTagCount = c;
  }
  return (maxTagCount / parsedItems.length) >= 0.6;
}

const IMPLICIT_ENGLISH_REGIONS = new Set(['usa', 'europe', 'world', 'uk', 'australia', 'canada']);

function hasEffectiveEnglish(info, regionSlot = '') {
  if (info.hasEnglishLang) return true;
  if (info.hasExplicitLangTag) return false;
  if (regionSlot && IMPLICIT_ENGLISH_REGIONS.has(regionSlot)) return true;
  return info.regions.some(r => IMPLICIT_ENGLISH_REGIONS.has(r));
}

/**
 * Применяет 1G1R фильтрацию (1 игра - 1 ROM) к массиву файлов/ROM.
 * @param {Array} items - элементы с полями { id, name, size }
 * @param {Object} options
 */
function compute1G1R(items = [], options = {}) {
  const rawPreset = options.presetId || options.regionPreset || 'ru-eu-us-w-jp';
  const preset = getPresetById(rawPreset);
  const presetId = preset.id;
  const flags = resolveExcludeFlags(options);
  const excludePorts = options.excludePorts !== false;
  const order = preset.order;

  const parsed = items.map(item => ({
    item,
    id: item.id !== undefined ? item.id : item.name,
    info: parseRomTitleInfo(item.name || ''),
    effectiveTitleKey: ''
  }));
  const isPortCollection = detectNativePortTorrent(parsed);

  const activeParsed = [];
  const excludedIds = new Set();
  for (const p of parsed) {
    if (shouldExcludeByCategory(p.info, flags)) {
      excludedIds.add(p.id);
      continue;
    }
    if (excludePorts && !isPortCollection && p.info.isCrossPlatformPort) {
      excludedIds.add(p.id);
      continue;
    }
    activeParsed.push(p);
  }

  resolveEffectiveTitleKeys(activeParsed);

  const computeRegionRank = (info) => {
    let score = 0;
    let bestRegRank = -1;
    for (const r of info.regions) {
      const idx = order.indexOf(r);
      if (idx !== -1 && (bestRegRank === -1 || idx < bestRegRank)) {
        bestRegRank = idx;
      }
    }
    if (bestRegRank !== -1) {
      score += (order.length - bestRegRank) * 10000;
    } else {
      score += 2000;
    }

    if (presetId.startsWith('ru') && info.hasRussianLang) score += 2500;
    if (hasEffectiveEnglish(info)) score += 300;
    if (info.langCount > 1) score += Math.min(info.langCount, 12) * 3;
    return score;
  };

  const byTitle = new Map();
  for (const p of activeParsed) {
    const { item, id, info, effectiveTitleKey } = p;
    const entry = {
      id,
      size: item.size || 0,
      discTag: info.discTag,
      info,
      regionRank: computeRegionRank(info),
      tieBias: 0
    };
    if (!byTitle.has(effectiveTitleKey)) {
      byTitle.set(effectiveTitleKey, new Map());
    }
    const relMap = byTitle.get(effectiveTitleKey);
    if (!relMap.has(info.releaseKey)) {
      relMap.set(info.releaseKey, { bestEntry: entry, items: [] });
    }
    const relBucket = relMap.get(info.releaseKey);
    if (compareEntryRank(entry, relBucket.bestEntry) > 0) relBucket.bestEntry = entry;
    relBucket.items.push(entry);
  }

  const keptIds = new Set();
  for (const [, relMap] of byTitle.entries()) {
    const buckets = [...relMap.values()];
    selectBestItemsInGroup(buckets, keptIds);
  }

  for (const { id } of parsed) {
    if (!keptIds.has(id)) excludedIds.add(id);
  }

  let keptBytes = 0;
  let savedBytes = 0;
  for (const { item, id } of parsed) {
    const sz = item.size || 0;
    if (keptIds.has(id)) keptBytes += sz;
    else savedBytes += sz;
  }

  return {
    mode: '1g1r',
    keptIds,
    selectedIds: keptIds,
    excludedIds,
    keptCount: keptIds.size,
    excludedCount: excludedIds.size,
    skippedCount: excludedIds.size,
    totalCount: items.length,
    keptBytes,
    savedBytes
  };
}

/**
 * Применяет 1GAR фильтрацию (1 игра - все выбранные регионы) к массиву файлов/ROM.
 * Исключает выбранные категории (Beta, Proto, Demo, Sample, Unl, Pirate, BIOS), порты на другие платформы
 * и регионы вне списка allowedRegions.
 * В каждом разрешенном регионе оставляет строго последнюю чистую ревизию игры для текущей платформы,
 * сохраняя уникальные издания/тома, разные игры от разных издателей и все диски/карты комплекта.
 */
function compute1GAR(items = [], options = {}) {
  const rawPreset = options.presetId || options.regionPreset || 'jp-us-eu-w-br-kr';
  const preset = getPresetById(rawPreset);
  const flags = resolveExcludeFlags(options);
  const excludePorts = options.excludePorts !== false;

  const allowedList = Array.isArray(options.allowedRegions) && options.allowedRegions.length > 0
    ? [...new Set(options.allowedRegions.map(r => String(r).toLowerCase().trim()).filter(Boolean))]
    : [...preset.mainRegions];
  const allowedSet = new Set(allowedList);

  const parsed = items.map(item => ({
    item,
    id: item.id !== undefined ? item.id : item.name,
    info: parseRomTitleInfo(item.name || ''),
    effectiveTitleKey: ''
  }));
  const hasAnyRegionalItem = parsed.some(p => p.info.regions.length > 0);
  const isPortCollection = detectNativePortTorrent(parsed);

  const activeParsed = [];
  for (const p of parsed) {
    if (shouldExcludeByCategory(p.info, flags)) continue;
    if (excludePorts && !isPortCollection && p.info.isCrossPlatformPort) continue;
    activeParsed.push(p);
  }

  resolveEffectiveTitleKeys(activeParsed);

  const computeRegionSlotTieBias = (info, regionSlot) => {
    let bias = 0;
    // Чистое совпадение одного региона (Europe) предпочтительнее составного (USA, Europe) при равной ревизии
    if (info.regions.length === 1 && info.regions[0] === regionSlot) {
      bias += 25;
    } else if (info.regions.length > 1) {
      bias -= (info.regions.length - 1) * 8;
    }

    // Языковые предпочтения при равной ревизии:
    // В англоязычных/европейских слотах (USA/Europe/World) английский (включая неявный в No-Intro)
    // всегда выше сугубо региональных сплитов вроде (Europe) (Fr,De) или (Europe) (Es,It)!
    if (regionSlot === 'russia' && info.hasRussianLang) bias += 60;
    if (IMPLICIT_ENGLISH_REGIONS.has(regionSlot) && hasEffectiveEnglish(info, regionSlot)) {
      bias += 45;
    }
    if (info.langCount > 1 && hasEffectiveEnglish(info, regionSlot)) {
      bias += Math.min(info.langCount, 12) * 2;
    }
    return bias;
  };

  // Группировка: effectiveTitleKey -> regionSlot -> releaseKey -> bucket
  const byTitleAndRegion = new Map();

  for (const p of activeParsed) {
    const { item, id, info, effectiveTitleKey } = p;
    let targetSlots = [];
    if (info.regions.length > 0) {
      targetSlots = info.regions.filter(r => allowedSet.has(r));
      if (targetSlots.length === 0) continue;
    } else if (!hasAnyRegionalItem) {
      targetSlots = ['_all'];
    } else {
      continue;
    }

    if (!byTitleAndRegion.has(effectiveTitleKey)) {
      byTitleAndRegion.set(effectiveTitleKey, new Map());
    }
    const regionMap = byTitleAndRegion.get(effectiveTitleKey);

    for (const slot of targetSlots) {
      if (!regionMap.has(slot)) {
        regionMap.set(slot, new Map());
      }
      const relMap = regionMap.get(slot);
      const entry = {
        id,
        size: item.size || 0,
        discTag: info.discTag,
        info,
        regionRank: 0,
        tieBias: computeRegionSlotTieBias(info, slot)
      };
      if (!relMap.has(info.releaseKey)) {
        relMap.set(info.releaseKey, { bestEntry: entry, items: [] });
      }
      const relBucket = relMap.get(info.releaseKey);
      if (compareEntryRank(entry, relBucket.bestEntry) > 0) relBucket.bestEntry = entry;
      relBucket.items.push(entry);
    }
  }

  const keptIds = new Set();
  for (const [, regionMap] of byTitleAndRegion.entries()) {
    for (const [, relMap] of regionMap.entries()) {
      const buckets = [...relMap.values()];
      selectBestItemsInGroup(buckets, keptIds);
    }
  }

  const excludedIds = new Set();
  let keptBytes = 0;
  let savedBytes = 0;
  for (const { item, id } of parsed) {
    const sz = item.size || 0;
    if (keptIds.has(id)) {
      keptBytes += sz;
    } else {
      excludedIds.add(id);
      savedBytes += sz;
    }
  }

  return {
    mode: '1gar',
    allowedRegions: allowedList,
    keptIds,
    selectedIds: keptIds,
    excludedIds,
    keptCount: keptIds.size,
    excludedCount: excludedIds.size,
    skippedCount: excludedIds.size,
    totalCount: items.length,
    keptBytes,
    savedBytes
  };
}


const REGION_LABELS = {};
for (let i = 0; i < ALL_SELECTABLE_REGIONS.length; i += 1) {
  const r = ALL_SELECTABLE_REGIONS[i];
  REGION_LABELS[r.key] = r.label;
}

const getRegionPreset = getPresetById;

function splitFileName(pathStr) {
  const normalized = String(pathStr || "").replace(/\\/g, "/");
  const slashIdx = normalized.lastIndexOf("/");
  const dir = slashIdx >= 0 ? normalized.slice(0, slashIdx + 1) : "";
  const file = slashIdx >= 0 ? normalized.slice(slashIdx + 1) : normalized;
  const dotIdx = file.lastIndexOf(".");
  if (dotIdx <= 0) return { dir, base: file, ext: "" };
  return { dir, base: file.slice(0, dotIdx), ext: file.slice(dotIdx) };
}

function transformSingleFileName(pathStr, opts) {
  const o = opts || {};
  const { dir, base, ext } = splitFileName(pathStr);
  let nextBase = base;
  if (o.stripTags) {
    nextBase = nextBase.replace(/\s*\([^)]*\)|\s*\[[^\]]*\]/g, "").replace(/\s+/g, " ").trim();
  }
  const findText = String(o.findText !== undefined ? o.findText : (o.find || ""));
  const replaceText = String(o.replaceText !== undefined ? o.replaceText : (o.replace || ""));
  if (findText.length > 0) {
    nextBase = nextBase.split(findText).join(replaceText);
  }
  const prefix = String(o.prefix || "");
  const suffix = String(o.suffix || "");
  if (prefix) nextBase = prefix + nextBase;
  if (suffix) nextBase = nextBase + suffix;
  nextBase = nextBase.replace(/[<>:"|?*]/g, "_").trim();
  if (!nextBase) nextBase = base;
  return dir + nextBase + ext;
}

function applyBatchRenamePreview(input, opts) {
  const o = opts || {};
  if (Array.isArray(input)) {
    const onlySelected = !!o.onlySelected;
    const out = [];
    for (let i = 0; i < input.length; i += 1) {
      const item = input[i] || {};
      const orig = String(item.customName || item.name || "");
      if (onlySelected && item.selected === false) {
        out.push({ id: item.id, origName: orig, newName: orig, changed: false });
        continue;
      }
      const next = transformSingleFileName(orig, o);
      out.push({ id: item.id, origName: orig, newName: next, changed: next !== orig });
    }
    return out;
  }
  return transformSingleFileName(input, o);
}

const StormRomFilterApi = {
  REGION_PRESETS,
  ALL_SELECTABLE_REGIONS,
  REGION_LABELS,
  DEFAULT_EXCLUDE_FLAGS,
  getPresetById,
  getRegionPreset,
  parseRomTitleInfo,
  compute1G1R,
  compute1GAR,
  applyBatchRenamePreview
};

if (root) {
  root.Storm1G1R = StormRomFilterApi;
  root.StormOneGOneR = StormRomFilterApi;
}
if (typeof module !== "undefined" && module.exports) {
  module.exports = StormRomFilterApi;
}
})(typeof window !== "undefined" ? window : (typeof globalThis !== "undefined" ? globalThis : this));
