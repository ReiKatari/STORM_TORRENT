// ==========================================================================
// STORM TORRENT - 1G1R & 1GAR SMART ROM FILTERS + BATCH RENAME PREVIEW
// Ported cleanly from STORM MINERVA as browser-ready window.Storm1G1R module.
// 1G1R: keeps one best clean release per game using region priority & revision.
// 1GAR: keeps latest clean revisions per game in each selected region.
// ==========================================================================
(() => {
  'use strict';

  const REGION_PRESETS = [
    {
      id: 'ru-eu-us-w-jp',
      label: 'Russia -> Europe -> USA -> World -> Japan',
      mainRegions: ['russia', 'europe', 'usa', 'world', 'japan'],
      order: ['russia', 'europe', 'usa', 'world', 'uk', 'germany', 'france', 'australia', 'canada', 'japan', 'korea', 'china', 'asia']
    },
    {
      id: 'eu-us-w-jp',
      label: 'Europe -> USA -> World -> Japan',
      mainRegions: ['europe', 'usa', 'world', 'japan'],
      order: ['europe', 'usa', 'world', 'uk', 'russia', 'australia', 'canada', 'germany', 'france', 'japan', 'korea', 'china', 'asia']
    },
    {
      id: 'us-eu-w-jp',
      label: 'USA -> Europe -> World -> Japan',
      mainRegions: ['usa', 'europe', 'world', 'japan'],
      order: ['usa', 'europe', 'world', 'canada', 'uk', 'russia', 'australia', 'japan', 'korea', 'china', 'asia']
    },
    {
      id: 'w-us-eu-jp',
      label: 'World -> USA -> Europe -> Japan',
      mainRegions: ['world', 'usa', 'europe', 'japan'],
      order: ['world', 'usa', 'europe', 'russia', 'uk', 'australia', 'japan', 'korea', 'china', 'asia']
    },
    {
      id: 'jp-us-eu-w',
      label: 'Japan -> USA -> Europe -> World',
      mainRegions: ['japan', 'usa', 'europe', 'world'],
      order: ['japan', 'usa', 'europe', 'world', 'asia', 'korea', 'russia', 'china']
    }
  ];

  const ALL_SELECTABLE_REGIONS = [
    { key: 'japan', label: 'Japan' },
    { key: 'usa', label: 'USA' },
    { key: 'europe', label: 'Europe' },
    { key: 'world', label: 'World' },
    { key: 'russia', label: 'Russia' },
    { key: 'asia', label: 'Asia' },
    { key: 'korea', label: 'Korea' },
    { key: 'china', label: 'China' },
    { key: 'uk', label: 'UK' },
    { key: 'australia', label: 'Australia' },
    { key: 'canada', label: 'Canada' },
    { key: 'germany', label: 'Germany' },
    { key: 'france', label: 'France' },
    { key: 'spain', label: 'Spain' },
    { key: 'italy', label: 'Italy' }
  ];

  const REGION_LABELS = Object.freeze({
    japan: 'Japan',
    usa: 'USA',
    europe: 'Europe',
    world: 'World',
    russia: 'Russia',
    asia: 'Asia',
    korea: 'Korea',
    china: 'China',
    uk: 'UK',
    australia: 'Australia',
    canada: 'Canada',
    germany: 'Germany',
    france: 'France',
    spain: 'Spain',
    italy: 'Italy',
    taiwan: 'Taiwan',
    hong_kong: 'Hong Kong',
    sweden: 'Sweden',
    netherlands: 'Netherlands',
    denmark: 'Denmark',
    norway: 'Norway',
    finland: 'Finland',
    scandinavia: 'Scandinavia',
    belgium: 'Belgium',
    austria: 'Austria',
    switzerland: 'Switzerland',
    poland: 'Poland',
    portugal: 'Portugal',
    brazil: 'Brazil',
    mexico: 'Mexico',
    latin_america: 'Latin America',
    greece: 'Greece',
    ireland: 'Ireland',
    new_zealand: 'New Zealand',
    israel: 'Israel',
    czech: 'Czech',
    hungary: 'Hungary',
    turkey: 'Turkey',
    india: 'India',
    south_africa: 'South Africa',
    argentina: 'Argentina',
    chile: 'Chile',
    ukraine: 'Ukraine',
    croatia: 'Croatia',
    slovakia: 'Slovakia',
    slovenia: 'Slovenia',
    unknown: 'Unknown'
  });

  const PRESET_ALIASES = {
    ru_first: 'ru-eu-us-w-jp',
    eu_first: 'eu-us-w-jp',
    us_first: 'us-eu-w-jp',
    w_first: 'w-us-eu-jp',
    jp_first: 'jp-us-eu-w'
  };

  const BETA_PROTO_RE = /(?:\(|\[)\s*(?:beta|proto|prototype|demo|sample|sampler|trial|trial movie|kiosk|preview|promo|promotional|teaser|test|debug|alpha|wip|pre-release|prerelease|competition cart|taikenban|tentou|playable|tech demo|auto demo|store demo|demo disc)\b[^)\]]*(?:\)|\])/i;
  const UNL_PIRATE_RE = /\(\s*(?:unl|unlicensed|pirate|bootleg|hack|aftermarket|homebrew)\b[^)]*\)|\[\s*(?:b\d*|h\d*|p\d*|t\d*|f\d*|o\d*|bootleg|pirate|hack|unl|unlicensed)\s*\]/i;
  const BIOS_RE = /^\[?bios\]?|\(\s*(?:bios|program|enhancement chip|system|system application|firmware)\s*\)/i;
  const DISC_PAREN_RE = /\((?:(?:disc|disk|cd|side|tape|part)\s*([0-9a-z]+)(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*([0-9a-z]+))?|(play|game|install|bonus)\s+(?:disc|disk))\)/i;
  const DISC_STRIP_RE = /\s*\((?:(?:disc|disk|cd|side|tape|part)\s*[0-9a-z]+(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*[0-9a-z]+)?|(?:play|game|install|bonus)\s+(?:disc|disk))\)/gi;
  const REV_PAREN_RE = /^(rev|v|version|ver\.?)\s*[-]?\s*([0-9]+(?:\.[0-9]+)*[a-z]?|[a-z][0-9]*)$/i;
  const RE_EDITION_PAREN_RE = /^RE(?:[\s-]*([0-9]+))?$/i;
  const R_REV_PAREN_RE = /^R[\s-]*([0-9]*)$/i;
  const UPDATE_PAREN_RE = /^update(?:\s*[-]?\s*([0-9]+))?$/i;
  const BUILD_PAREN_RE = /^build\s+([0-9]+(?:\.[0-9]+)?)$/i;
  const PRESSING_TOKEN_RE = /^(\d{1,3})([MSABCRW])(?:B?(\d+))?$/i;
  const DW_RING_TOKEN_RE = /^DW0*([0-9]+)$/i;
  const EDC_PAREN_RE = /^EDC$/i;
  const ISO_DATE_PAREN_RE = /^(\d{4})-(\d{2})(?:-(\d{2}))?$/;
  const MADE_IN_PAREN_RE = /^made in\s+/i;
  const ALT_PAREN_RE = /\(\s*alt(?:\s*([0-9a-z]+))?\s*\)/i;
  const ALT_BRACKET_RE = /\[\s*a([0-9]*)\s*\]/i;
  const CRACK_BRACKET_RE = /\[\s*(?:cr|t|f|h|m|o|b)\b[^\]]*\]/i;
  const CROSS_PLATFORM_REISSUE_RE = /virtual console|switch online|\bnso\b|\bswitch\b|classic mini|nes classic|snes classic|mega drive mini|genesis mini|pc engine mini|playstation classic|ps classic|turbografx-16 mini|astro city mini|egret ii mini|\bmini\b|evercade|qubyte classics|atari 50|polymega|collection|anthology|compilation|gamecube edition|gamecube|animal crossing|e-reader|steam|gog|itch\.io|humble|psn|xbla|xbox|ps3|ps4|ps5|ps[2345]\s+classics?|wiiware|dsiware|3dsware|eshop|(?:^|,\s*)digital(?:\s+(?:download|version|release))?(?:\s*$|,)|\bdownload\b|ique|limited run|strictly limited|retro-bit|iam8bit|fangamer|first press games|super rare games|columbus circle|piko interactive|pixelheart|playchoice-10|mega-tech|lodgenet|wonderwitch|arcade archives|\barcade\b(?!\s+disc\b)|\bmobile\b|\bandroid\b|\bios\b|sega ages|namcot collection|namco museum|^(?:nes|snes|smd|tgx|n64|gba|gbc|nds|3ds|wii|wii u|psp|ps2|ps1|psx)$/i;
  const NATIVE_VARIANT_RE = /budget|reprint|rerelease|re-release|not for resale|\bnfr\b|greatest hits|platinum|playstation the best|playstation 2 the best|psp the best|psone books|major wave|superlite|value series|player'?s choice|sega all stars|satakore|rockstar classics|shokai genteiban|genteiban|doukonban|dx pack|shokai seisanban|shokai tokutenban|deluxe pack|special disc|limited box|premium pack|premium package|gold edition|premium edition|collector'?s edition|limited edition|special edition|bundle|bonus|pack-in-video|pack-in video|covermount|coverdisk|seganet|sega channel|\bnp\b|disk writer/i;
  const NATIVE_RERELEASE_BRACKET_RE = /\[\s*re-release\s*\]/i;
  const MODIFIED_PAREN_RE = /^(?:cracked|trained|fixed)$/i;

  // Language-only parenthetical tags: (En), (En,Fr,De,Es,It), (En,Ja), (Multi 5)
  // Must not be misclassified as regions (e.g. Fr/De/Es/It/Ru inside language lists).
  const LANG_CODE_TOKEN_RE = /^(?:En|Ja|Fr|De|Es|It|Nl|Pt|Sv|No|Da|Fi|Zh|Ko|Pl|Ru|Cs|Hu|El|Tr|He|Ar|Ro|Hr|Sk|Sl|Uk|Bg|Ca|Eu|Gd|Th|Vi|Id|Ms|Af|Is|Et|Lv|Lt|Sr|Mk|Multi(?:\s*[0-9]+)?)(?:-[A-Za-z]{2})?$/i;
  const FULL_REGION_NAME_RE = /\b(?:russia|europe|usa|america|world|united kingdom|japan|germany|france|spain|italy|australia|canada|korea|china|asia|sweden|netherlands|holland|belgium|denmark|norway|finland|scandinavia|nordic|poland|portugal|brazil|mexico|greece|austria|switzerland|ireland|new zealand|latin america|taiwan|hong kong|israel|czech|hungary|turkey|india|south africa|argentina|chile|ukraine|croatia|slovakia|slovenia|benelux|unknown)\b/i;
  const STANDALONE_REGION_ABBR_RE = /^(?:EU|EUR|PAL|US|USA|JP|JPN|UK|RU|RUS|AU|AUS|CA|CAN|KR|KOR|CN|CHN|TW|HK|DE|GER|FR|FRA|ES|SPA|IT|ITA|NL|SE|NO|DK|FI|PL|PT|BR|MX)$/i;

  const REGION_KEYWORDS = [
    { key: 'russia', re: /\b(russia|ru|rus)\b/i },
    { key: 'europe', re: /\b(europe|eur|eu|pal)\b/i },
    { key: 'usa', re: /\b(usa|us|u\.s\.a\.|america)\b/i },
    { key: 'world', re: /\b(world)\b/i },
    { key: 'uk', re: /\b(uk|united kingdom)\b/i },
    { key: 'japan', re: /\b(japan|jpn|jp)\b/i },
    { key: 'germany', re: /\b(germany|de|ger)\b/i },
    { key: 'france', re: /\b(france|fr|fra)\b/i },
    { key: 'spain', re: /\b(spain|es|spa)\b/i },
    { key: 'italy', re: /\b(italy|it|ita)\b/i },
    { key: 'australia', re: /\b(australia|aus|au)\b/i },
    { key: 'canada', re: /\b(canada|can|ca)\b/i },
    { key: 'korea', re: /\b(korea|kor|kr)\b/i },
    { key: 'china', re: /\b(china|chn|cn)\b/i },
    { key: 'taiwan', re: /\b(taiwan|tw)\b/i },
    { key: 'hong_kong', re: /\b(hong kong|hk)\b/i },
    { key: 'asia', re: /\b(asia)\b/i },
    { key: 'sweden', re: /\b(sweden|swe|se)\b/i },
    { key: 'netherlands', re: /\b(netherlands|holland|ned|nl)\b/i },
    { key: 'denmark', re: /\b(denmark|den|dk)\b/i },
    { key: 'norway', re: /\b(norway|nor|no)\b/i },
    { key: 'finland', re: /\b(finland|fin|fi)\b/i },
    { key: 'scandinavia', re: /\b(scandinavia|nordic)\b/i },
    { key: 'belgium', re: /\b(belgium|bel|benelux)\b/i },
    { key: 'austria', re: /\b(austria|aut)\b/i },
    { key: 'switzerland', re: /\b(switzerland|che|sui)\b/i },
    { key: 'poland', re: /\b(poland|pol|pl)\b/i },
    { key: 'portugal', re: /\b(portugal|por|pt)\b/i },
    { key: 'brazil', re: /\b(brazil|bra|br)\b/i },
    { key: 'mexico', re: /\b(mexico|mex|mx)\b/i },
    { key: 'latin_america', re: /\b(latin america)\b/i },
    { key: 'greece', re: /\b(greece|gre)\b/i },
    { key: 'ireland', re: /\b(ireland|irl)\b/i },
    { key: 'new_zealand', re: /\b(new zealand|nz)\b/i },
    { key: 'israel', re: /\b(israel|isr)\b/i },
    { key: 'czech', re: /\b(czech|cze)\b/i },
    { key: 'hungary', re: /\b(hungary|hun)\b/i },
    { key: 'turkey', re: /\b(turkey|tur)\b/i },
    { key: 'india', re: /\b(india|ind)\b/i },
    { key: 'south_africa', re: /\b(south africa)\b/i },
    { key: 'argentina', re: /\b(argentina|arg)\b/i },
    { key: 'chile', re: /\b(chile)\b/i },
    { key: 'ukraine', re: /\b(ukraine|ukr)\b/i },
    { key: 'croatia', re: /\b(croatia|hrv)\b/i },
    { key: 'slovakia', re: /\b(slovakia|svk)\b/i },
    { key: 'slovenia', re: /\b(slovenia|svn)\b/i },
    { key: 'unknown', re: /\b(unknown)\b/i }
  ];

  function isLanguageOnlyParen(inner) {
    if (!inner || FULL_REGION_NAME_RE.test(inner)) return false;
    const parts = inner.split(/[\s,+/-]+/).map(s => s.trim()).filter(Boolean);
    if (!parts.length) return false;

    // Single 2-3 letter region code in parens (EU), (US), (JP), (UK), (RU)
    // in TOSEC / GoodSets denotes region, not language (except (En), (Ja), (Multi ...)).
    if (parts.length === 1) {
      const p = parts[0];
      if (/^(?:En|Ja|Zh|Ko|Sv|Nl|Pl|Pt|Da|Fi|No|Cs|Hu|El|Tr|He|Ar|Multi)$/i.test(p)) return true;
      if (STANDALONE_REGION_ABBR_RE.test(p)) return false;
      return LANG_CODE_TOKEN_RE.test(p);
    }

    // Multiple tokens separated by comma/plus/slash: (En,Fr,De,Es,It), (En,Ja), (Fr,De), (Multi 5)
    if (/^Multi$/i.test(parts[0]) && parts.length === 2 && /^[0-9]+$/.test(parts[1])) {
      return true;
    }
    return parts.every(p => LANG_CODE_TOKEN_RE.test(p));
  }

  function getRegionPreset(rawPreset = 'ru-eu-us-w-jp') {
    const presetId = PRESET_ALIASES[rawPreset] || rawPreset;
    return REGION_PRESETS.find(p => p.id === presetId) || REGION_PRESETS[0];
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

  function parseRomTitleInfo(rawFileName = '') {
    const name = String(rawFileName || '').trim();
    const baseNoExt = name.replace(/\.[a-z0-9]{1,5}$/i, '');

    const isBeta = BETA_PROTO_RE.test(baseNoExt);
    const isUnl = UNL_PIRATE_RE.test(baseNoExt);
    const isBios = BIOS_RE.test(baseNoExt);
    const isVerified = /\[\!\]/.test(baseNoExt);

    const altParenMatch = baseNoExt.match(ALT_PAREN_RE);
    const altBracketMatch = baseNoExt.match(ALT_BRACKET_RE);
    const isAlt = Boolean(altParenMatch || altBracketMatch);
    const altIndex = altParenMatch
      ? (parseInt(altParenMatch[1] || '1', 10) || 1)
      : (altBracketMatch ? (parseInt(altBracketMatch[1] || '1', 10) || 1) : 0);

    const isCrackedOrModified = CRACK_BRACKET_RE.test(baseNoExt);
    const discTag = extractDiscTag(baseNoExt);

    // Разбираем ВСЕ скобочные теги: языки, регионы, программные ревизии,
    // заводские коды мастеринга (1M..99M, 1S..99S, 1A..99W, DW0xxx), (RE)/(R),
    // (Update), (Build), (EDC), даты, кросс-платформенные переиздания и нативные варианты.
    const parens = baseNoExt.match(/\(([^)]+)\)/g) || [];
    const regions = [];
    let hasRussianLang = false;
    let hasEnglishLang = false;
    let revScore = 0;         // Программные ревизии: Rev A/B/0..99, v1.x, RE/RE2, R1/R2, Update
    let pressingScore = 0;    // Заводской мастеринг: 1M..99M, 1S..99S, 1A..99W, DW0xxx
    let buildScore = 0;       // (Build 1234)
    let dateScore = 0;        // (YYYY-MM-DD) / (YYYY-MM) - более свежая дата при прочих равных
    let hasEdc = false;
    let isCrossPlatformReissue = false;
    let crossPlatformPortTag = '';
    let isSecondaryVariant = NATIVE_RERELEASE_BRACKET_RE.test(baseNoExt);
    let extraTagCount = 0;

    for (const p of parens) {
      const inner = p.slice(1, -1).trim();
      let matchedCore = false;

      if (/\bRu\b/i.test(inner)) hasRussianLang = true;
      if (/\bEn\b/i.test(inner)) hasEnglishLang = true;

      // 1. Языковой блок (En,Fr,De,Es,It)
      if (isLanguageOnlyParen(inner)) {
        continue;
      }

      // 2. Диск (Disc 1), (Disk 1 of 2 Side A), (Play Disc), (Game Disc), (Install Disc), (Bonus Disc)
      if (DISC_PAREN_RE.test(p)) {
        continue;
      }

      // 3. Альтернативные/взломанные скобочные теги
      if (ALT_PAREN_RE.test(p) || MODIFIED_PAREN_RE.test(inner)) {
        if (MODIFIED_PAREN_RE.test(inner)) isSecondaryVariant = true;
        continue;
      }

      // 4. Кросс-платформенные переиздания на другие консоли/ПК/сборники (-25000)
      const commaParts = inner.split(',').map(s => s.trim()).filter(Boolean);
      const matchedReissue = commaParts.find(cp => CROSS_PLATFORM_REISSUE_RE.test(cp))
        || (CROSS_PLATFORM_REISSUE_RE.test(inner) ? inner : '');
      if (matchedReissue) {
        isCrossPlatformReissue = true;
        crossPlatformPortTag = matchedReissue.toLowerCase();
        continue;
      }

      // 5. Программная ревизия: (Rev A), (Rev 1), (Rev 1A), (v1.02), (Version 2.0), (Ver 1.1)
      const rm = inner.match(REV_PAREN_RE);
      if (rm) {
        revScore = Math.max(revScore, parseRevisionScore(rm[1], rm[2]));
        continue;
      }

      // 6. Redump Revised Edition: (RE) -> 10, (RE1) -> 11, (RE2) -> 20, (RE3) -> 30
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

      // 7. Redump Revision: (R) -> 10, (R1) -> 10, (R2) -> 20, (R3) -> 30
      const rRev = inner.match(R_REV_PAREN_RE);
      if (rRev) {
        const n = rRev[1] ? parseInt(rRev[1], 10) : 1;
        const sc = (!Number.isNaN(n) && n > 0) ? (n * 10) : 10;
        revScore = Math.max(revScore, sc);
        continue;
      }

      // 8. (Update), (Update N)
      const um = inner.match(UPDATE_PAREN_RE);
      if (um) {
        const n = um[1] ? parseInt(um[1], 10) : 0;
        const sc = 5 + ((!Number.isNaN(n) && n > 0) ? n * 5 : 0);
        revScore = Math.max(revScore, sc);
        continue;
      }

      // 9. Заводской код мастеринга / пресса: (1M)..(99M), (1M, 2M), (4S, 7S), (1A)..(99W), (DW0xxx)
      if (commaParts.length > 0) {
        const pressScores = commaParts.map(parsePressingTokenScore);
        if (pressScores.every(s => s !== null)) {
          pressingScore = Math.max(pressingScore, ...pressScores);
          continue;
        }
      }

      // 10. (Build N)
      const bm = inner.match(BUILD_PAREN_RE);
      if (bm) {
        const bn = parseFloat(bm[1]);
        if (!Number.isNaN(bn)) buildScore = Math.max(buildScore, bn);
        continue;
      }

      // 11. (EDC) - полная ревизия сектора EDC (PS1 / CD-i)
      if (EDC_PAREN_RE.test(inner)) {
        hasEdc = true;
        continue;
      }

      // 12. Дата (YYYY-MM-DD) или (YYYY-MM)
      const dm = inner.match(ISO_DATE_PAREN_RE);
      if (dm) {
        const y = parseInt(dm[1], 10);
        const m = parseInt(dm[2], 10);
        const d = dm[3] ? parseInt(dm[3], 10) : 0;
        if (y >= 1970 && y <= 2099 && m >= 1 && m <= 12 && d >= 0 && d <= 31) {
          dateScore = Math.max(dateScore, (y - 1970) * 0.2 + m * 0.015 + d * 0.0004);
        }
        continue;
      }

      // 13. (Made in EU / USA / Japan) - нейтральный тег завода
      if (MADE_IN_PAREN_RE.test(inner)) {
        continue;
      }

      // 14. Нативные переиздания и спец-варианты на ТОЙ ЖЕ платформе (-60)
      if (NATIVE_VARIANT_RE.test(inner)) {
        isSecondaryVariant = true;
        continue;
      }

      // 15. Регионы
      for (const rk of REGION_KEYWORDS) {
        if (rk.re.test(inner)) {
          matchedCore = true;
          if (!regions.includes(rk.key)) {
            regions.push(rk.key);
          }
        }
      }

      if (!matchedCore) {
        extraTagCount += 1;
      }
    }

    // Чистое имя игры для группировки дублей 1G1R / 1GAR
    const titleKey = baseNoExt
      .replace(/\s*\([^)]*\)/g, '')
      .replace(/\s*\[[^\]]*\]/g, '')
      .replace(/\s+/g, ' ')
      .trim()
      .toLowerCase();

    // Сигнатура релиза (игнорируем номер диска, чтобы многодисковые игры держались вместе)
    const releaseKey = baseNoExt
      .replace(DISC_STRIP_RE, '')
      .replace(/\s+/g, ' ')
      .trim()
      .toLowerCase();

    return {
      titleKey: titleKey || baseNoExt.toLowerCase(),
      releaseKey,
      discTag,
      regions,
      hasRussianLang,
      hasEnglishLang,
      revScore,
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
      isCrackedOrModified,
      extraTagCount,
      baseLen: baseNoExt.length,
      isBeta,
      isUnl,
      isBios,
      isVerified
    };
  }

  /**
   * Вычисляет оценку качества/свежести ревизии внутри одного региона (без учета веса самого региона).
   * Гарантированный порядок приоритетов:
   *  1. Нативный релиз текущей платформы ВСЕГДА выше кросс-платформенных переизданий (-25000).
   *  2. Чистый релиз выше (Alt) / кряков / нативных вторичных изданий (-60).
   *  3. Высшая программная ревизия: (Rev B) > (Rev A) / (Rev 1) / (RE) / (R1) / (v1.1) > базовый релиз.
   *  4. Высший заводской код мастеринга: (3M) > (2M) > (1M), (7S) > (4S), (2A) > (1A), (DW0200) > (DW0100).
   *  5. (Build), (EDC), более свежая дата (YYYY-MM-DD), верификация [!], минимум лишних тегов.
   */
  function scoreNativeRevisionQuality(info) {
    let score = 0;

    // 1. Кросс-платформенные переиздания на другие консоли/ПК/сборники - жесткий штраф (-25000)
    if (info.isCrossPlatformReissue) score -= 25000;

    // 2. Программные ревизии (вес * 40, выше 100 плавная монотонная компрессия < 8000,
    //    чтобы даже (v2.00) / (v256) не перебивали штраф -25000 и шаг региона 10000)
    if (info.revScore > 0) {
      score += info.revScore <= 100
        ? (info.revScore * 40)
        : (4000 + 4000 * ((info.revScore - 100) / (info.revScore + 900)));
    }

    // 3. Заводские коды мастеринга / пресса (вес * 35 до 4, выше 4 плавная компрессия < 380,
    //    чтобы (2M) +74.55 обгонял -60, но (17S)/(42M) без Rev не обгоняли (Rev A) +400)
    if (info.pressingScore > 0) {
      score += info.pressingScore <= 4
        ? (info.pressingScore * 35)
        : (140 + 240 * ((info.pressingScore - 4) / (info.pressingScore + 21)));
    }

    // 4. Build, EDC, дата релиза, верификация [!]
    if (info.buildScore > 0) score += Math.min(info.buildScore, 50000) * 0.002;
    if (info.hasEdc) score += 8;
    if (info.dateScore > 0) score += info.dateScore;
    if (info.isVerified) score += 120;

    // 5. Чистый оригинал выше (Alt), кряков и нативных вторичных вариантов (-60)
    if (info.isAlt) score -= (500 + Math.min(info.altIndex, 10) * 10);
    if (info.isSecondaryVariant && !info.isAlt) score -= 60;
    if (info.isCrackedOrModified) score -= 600;

    // 6. При прочих равных предпочитаем чистый релиз без лишних скобочных тегов
    score -= info.extraTagCount * 18;
    score -= Math.min(info.baseLen, 240) * 0.01;

    // 7. Жесткие штрафы для нежелательных типов (если их не отфильтровали заранее)
    if (info.isBeta) score -= 50000;
    if (info.isUnl) score -= 40000;
    if (info.isBios) score -= 35000;

    return score;
  }

  /**
   * Добирает недостающие диски многодискового релиза, если в Redump новая ревизия
   * (например, (Rev 1) или (4M)) вышла только для части дисков комплекта:
   * Azel Disc 1 (2M), Disc 2 (2M), Disc 3 (2M), Disc 4 (4M).
   */
  function selectBestItemsInGroup(buckets, keptIds) {
    let bestBucket = null;
    for (const bucket of buckets) {
      if (!bestBucket || bucket.score > bestBucket.score) {
        bestBucket = bucket;
      }
    }
    if (!bestBucket) return;

    const winningDiscs = new Set(bestBucket.items.map(e => e.discTag).filter(Boolean));
    if (winningDiscs.size === 0) {
      // Однодисковая игра: берем победивший бакет
      for (const entry of bestBucket.items) keptIds.add(entry.id);
      return;
    }

    // Многодисковая игра: для КАЖДОГО диска (Disc 1, Disc 2, ...) выбираем самую свежую версию в этой группе
    const bestByDisc = new Map();
    for (const bucket of buckets) {
      for (const entry of bucket.items) {
        if (!entry.discTag) continue;
        const prev = bestByDisc.get(entry.discTag);
        if (!prev || entry.score > prev.score) {
          bestByDisc.set(entry.discTag, entry);
        }
      }
    }
    for (const entry of bestByDisc.values()) {
      keptIds.add(entry.id);
    }
  }

  /**
   * Определяет, является ли сам торрент целиком коллекцией портов (например, PS2 Classics или Evercade),
   * чтобы не вычистить 100% файлов в такой специализированной раздаче.
   */
  function detectNativePortTorrent(parsedItems) {
    if (parsedItems.length < 15) return false;
    const byTag = new Map();
    for (const p of parsedItems) {
      if (p.info.isCrossPlatformPort && p.info.crossPlatformPortTag) {
        byTag.set(p.info.crossPlatformPortTag, (byTag.get(p.info.crossPlatformPortTag) || 0) + 1);
      }
    }
    let maxTagCount = 0;
    for (const c of byTag.values()) {
      if (c > maxTagCount) maxTagCount = c;
    }
    return (maxTagCount / parsedItems.length) >= 0.75;
  }

  /**
   * Применяет 1G1R фильтрацию (1 игра - 1 ROM) к массиву файлов/ROM.
   * @param {Array} items - элементы с полями { id, name, size }
   * @param {Object} options
   * @returns {{ mode: '1g1r', keptIds: Set, selectedIds: Set, excludedIds: Set, keptCount: number, excludedCount: number, skippedCount: number, totalCount: number, keptBytes: number, savedBytes: number }}
   */
  function compute1G1R(items = [], options = {}) {
    const rawPreset = options.presetId || options.regionPreset || 'ru-eu-us-w-jp';
    const preset = getRegionPreset(rawPreset);
    const presetId = preset.id;
    const excludeBeta = options.excludeBeta !== false;
    const excludeUnl = options.excludeUnl !== false;
    const excludePorts = options.excludePorts !== false;
    const order = preset.order;

    const parsed = items.map(item => ({
      item,
      id: item.id !== undefined ? item.id : item.name,
      info: parseRomTitleInfo(item.name || '')
    }));
    const isPortCollection = detectNativePortTorrent(parsed);

    const scoreItem = (info) => {
      let score = 0;
      // Приоритет региона (наивысший вес - 10 000 на ступень, чтобы ревизия не перебивала выбранный регион)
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
        score += 2000; // Неизвестный регион - нейтральная база
      }

      // Языковые бонусы
      if (presetId.startsWith('ru') && info.hasRussianLang) score += 2500;
      if (info.hasEnglishLang) score += 300;

      // Свежесть и чистота ревизии внутри региона
      score += scoreNativeRevisionQuality(info);
      return score;
    };

    // Группировка titleKey -> releaseKey (многодисковые комплекты держатся вместе)
    const byTitle = new Map();
    const excludedIds = new Set();

    for (const { item, id, info } of parsed) {
      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
        excludedIds.add(id);
        continue;
      }
      if (excludePorts && !isPortCollection && info.isCrossPlatformPort) {
        excludedIds.add(id);
        continue;
      }

      const score = scoreItem(info);
      if (!byTitle.has(info.titleKey)) {
        byTitle.set(info.titleKey, new Map());
      }
      const relMap = byTitle.get(info.titleKey);
      if (!relMap.has(info.releaseKey)) {
        relMap.set(info.releaseKey, { score, items: [] });
      }
      const relBucket = relMap.get(info.releaseKey);
      if (score > relBucket.score) relBucket.score = score;
      relBucket.items.push({ id, size: item.size || 0, discTag: info.discTag, score });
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
   * Исключает демо, прототипы, нелицензионные дампы, переиздания/порты на других платформах
   * и любые регионы вне списка allowedRegions.
   * В каждом разрешенном регионе оставляет строго последнюю чистую ревизию игры для текущей платформы
   * (включая все диски многодискового комплекта, каждый в своей самой новой ревизии).
   * @param {Array} items - элементы с полями { id, name, size }
   * @param {Object} options - { presetId, allowedRegions, excludeBeta, excludeUnl, excludePorts }
   * @returns {{ mode: '1gar', allowedRegions: string[], keptIds: Set, selectedIds: Set, excludedIds: Set, keptCount: number, excludedCount: number, skippedCount: number, totalCount: number, keptBytes: number, savedBytes: number }}
   */
  function compute1GAR(items = [], options = {}) {
    const rawPreset = options.presetId || options.regionPreset || 'jp-us-eu-w';
    const preset = getRegionPreset(rawPreset);
    const excludeBeta = options.excludeBeta !== false;
    const excludeUnl = options.excludeUnl !== false;
    const excludePorts = options.excludePorts !== false;

    const allowedList = Array.isArray(options.allowedRegions) && options.allowedRegions.length > 0
      ? [...new Set(options.allowedRegions.map(r => String(r).toLowerCase().trim()).filter(Boolean))]
      : [...preset.mainRegions];
    const allowedSet = new Set(allowedList);

    const parsed = items.map(item => ({
      item,
      id: item.id !== undefined ? item.id : item.name,
      info: parseRomTitleInfo(item.name || '')
    }));
    const hasAnyRegionalItem = parsed.some(p => p.info.regions.length > 0);
    const isPortCollection = detectNativePortTorrent(parsed);

    const scoreItemForRegion = (info, regionSlot) => {
      let score = scoreNativeRevisionQuality(info);

      // Чистое совпадение одного региона (Europe) предпочтительнее составного (USA, Europe) при равной ревизии
      if (info.regions.length === 1 && info.regions[0] === regionSlot) {
        score += 25;
      } else if (info.regions.length > 1) {
        score -= (info.regions.length - 1) * 8;
      }

      // Языковые предпочтения при равной ревизии
      if (regionSlot === 'russia' && info.hasRussianLang) score += 60;
      if ((regionSlot === 'europe' || regionSlot === 'world' || regionSlot === 'usa') && info.hasEnglishLang) {
        score += 35;
      }

      return score;
    };

    // Группировка: titleKey -> regionSlot -> releaseKey -> bucket
    const byTitleAndRegion = new Map();

    for (const { item, id, info } of parsed) {
      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
        continue;
      }
      // Исключаем порты и переиздания на другие платформы (Virtual Console, Switch Online, Mini, Evercade, Steam, Collection и т.д.)
      if (excludePorts && !isPortCollection && info.isCrossPlatformPort) {
        continue;
      }

      let targetSlots = [];
      if (info.regions.length > 0) {
        targetSlots = info.regions.filter(r => allowedSet.has(r));
        if (targetSlots.length === 0) continue;
      } else if (!hasAnyRegionalItem) {
        targetSlots = ['_all'];
      } else {
        continue;
      }

      if (!byTitleAndRegion.has(info.titleKey)) {
        byTitleAndRegion.set(info.titleKey, new Map());
      }
      const regionMap = byTitleAndRegion.get(info.titleKey);

      for (const slot of targetSlots) {
        if (!regionMap.has(slot)) {
          regionMap.set(slot, new Map());
        }
        const relMap = regionMap.get(slot);
        const score = scoreItemForRegion(info, slot);
        if (!relMap.has(info.releaseKey)) {
          relMap.set(info.releaseKey, { score, items: [] });
        }
        const relBucket = relMap.get(info.releaseKey);
        if (score > relBucket.score) relBucket.score = score;
        relBucket.items.push({ id, size: item.size || 0, discTag: info.discTag, score });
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

  function splitFileName(fileName) {
    const raw = String(fileName || '');
    const slashIdx = Math.max(raw.lastIndexOf('/'), raw.lastIndexOf('\\'));
    const dir = slashIdx >= 0 ? raw.slice(0, slashIdx + 1) : '';
    const leaf = slashIdx >= 0 ? raw.slice(slashIdx + 1) : raw;
    const dotIdx = leaf.lastIndexOf('.');
    if (dotIdx <= 0) {
      return { dir, base: leaf, ext: '' };
    }
    return { dir, base: leaf.slice(0, dotIdx), ext: leaf.slice(dotIdx) };
  }

  /**
   * Generates batch rename results without mutating inputs, preserving extensions and directory prefixes.
   * @param {Array<string|Object>} items - filenames or objects { id, name, customName, selected }
   * @param {Object} options - { stripTags, find, replace, prefix, suffix, onlySelected }
   * @returns {Array<{ id: *, originalName: string, newName: string, changed: boolean }>}
   */
  function applyBatchRenamePreview(items = [], options = {}) {
    const stripTags = Boolean(options.stripTags);
    const findText = String(options.find || '');
    const replaceText = String(options.replace || '');
    const prefix = String(options.prefix || '');
    const suffix = String(options.suffix || '');
    const onlySelected = options.onlySelected !== false;

    return items.map((entry, idx) => {
      const isObj = entry !== null && typeof entry === 'object';
      const id = isObj && entry.id !== undefined ? entry.id : idx;
      const originalName = isObj ? String(entry.customName || entry.name || '') : String(entry || '');
      const selected = isObj && entry.selected !== undefined ? Boolean(entry.selected) : true;

      if (onlySelected && !selected) {
        return { id, originalName, newName: originalName, changed: false };
      }

      const { dir, base, ext } = splitFileName(originalName);
      let newBase = base;

      if (stripTags) {
        newBase = newBase.replace(/\s*\([^)]*\)|\s*\[[^\]]*\]/g, '').replace(/\s+/g, ' ').trim();
      }
      if (findText) {
        newBase = newBase.split(findText).join(replaceText).trim();
      }
      if (prefix) {
        newBase = prefix + newBase;
      }
      if (suffix) {
        newBase = newBase + suffix;
      }

      const finalLeaf = newBase.length > 0 ? (newBase + ext) : (base + ext);
      const newName = dir + finalLeaf;
      return {
        id,
        originalName,
        newName,
        changed: newName !== originalName
      };
    });
  }

  window.Storm1G1R = {
    REGION_PRESETS,
    ALL_SELECTABLE_REGIONS,
    REGION_LABELS,
    parseRomTitleInfo,
    compute1G1R,
    compute1GAR,
    getRegionPreset,
    applyBatchRenamePreview
  };
})();
