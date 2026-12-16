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

  const BETA_PROTO_RE = /(?:\(|\[)\s*(?:beta|proto|prototype|demo|sample|sampler|trial|kiosk|preview|promo|promotional|teaser|test|debug|alpha|wip|pre-release|prerelease|competition cart|taikenban|tentou|playable|tech demo|auto demo|store demo|demo disc)\b[^)\]]*(?:\)|\])/i;
  const UNL_PIRATE_RE = /\(\s*(?:unl|unlicensed|pirate|bootleg|hack|aftermarket|homebrew)\b[^)]*\)|\[\s*(?:b\d*|h\d*|p\d*|t\d*|f\d*|o\d*)\s*\]/i;
  const BIOS_RE = /^\[?bios\]?|\(\s*(?:bios|program|enhancement chip|system|firmware)\s*\)/i;
  const DISC_RE = /\((?:disc|disk|cd|side|tape|part)\s*([0-9a-z]+)(?:\s+of\s+[0-9a-z]+)?\)/i;
  const REV_RE = /\(\s*(rev|v|version)\s*([0-9]+(?:\.[0-9]+)?|[a-z])\s*\)/i;
  const ALT_PAREN_RE = /\(\s*alt(?:\s*([0-9a-z]+))?\s*\)/i;
  const ALT_BRACKET_RE = /\[\s*a([0-9]*)\s*\]/i;
  const SECONDARY_VARIANT_RE = /\((?:virtual console|switch online|mini|classic mini|evercade|compilation|covermount|coverdisk|budget|reprint|rerelease|re-release|not for resale|nfr|collector'?s edition|arcade|np|seganet|mega-tech|playchoice-10|vs|gog|steam|itch\.io|digital|download|eshop|psn|xbla|wiiware|dsiware|3dsware|channel|bundle|bonus|limited|special edition|greatest hits|platinum|playstation the best|psone books|major wave|superlite|value series|player'?s choice|sega all stars|cracked|trained|fixed|alt\b)[^)]*\)/i;
  const CRACK_BRACKET_RE = /\[\s*(?:cr|t|f|h|m|o|b)\b[^\]]*\]/i;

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

  function parseRevisionScore(prefix, rawVal) {
    const kind = String(prefix || '').toLowerCase();
    const val = String(rawVal || '').trim();
    if (!val) return 0;

    if (/^[a-z]$/i.test(val)) {
      // (Rev A) = 10, (Rev B) = 20, (Rev C) = 30 ...
      return (val.toLowerCase().charCodeAt(0) - 96) * 10;
    }

    // Parse dotted numbers (1.0, 1.01, 1.02, 1.1, 1.2, 1.10, 2.0, Rev 1, Rev 1.1, Rev 2)
    const parts = val.split('.');
    const major = parseInt(parts[0], 10);
    if (Number.isNaN(major)) return 0;

    let minorScore = 0;
    if (parts.length > 1) {
      const minorRaw = parts[1];
      const minorNum = parseInt(minorRaw, 10);
      if (!Number.isNaN(minorNum) && minorNum > 0) {
        // Leading zero (.01, .02) scores below normal minor (.1, .2, .10): 1.02 < 1.1 < 1.2 < 1.10
        minorScore = minorRaw.startsWith('0') ? (minorNum * 0.1) : (minorNum * 1.0);
      }
    }

    if (kind === 'rev') {
      // (Rev 0) is base revision (0.5); (Rev 1) = 10, (Rev 1.1) = 11, (Rev 2) = 20
      if (major === 0 && minorScore === 0) return 0.5;
      return major * 10 + minorScore;
    }

    // (Version 1.0) is base revision (0.5), so Alt does not beat clean original
    if (major <= 1 && minorScore === 0) {
      return major === 1 ? 0.5 : 0.2;
    }
    // 1.01 -> 1.0, 1.1 -> 10, 1.2 -> 20, 1.10 -> 100, 2.0 -> 200
    return (major - 1) * 200 + minorScore * 10;
  }

  function getRegionPreset(rawPreset = 'ru-eu-us-w-jp') {
    const presetId = PRESET_ALIASES[rawPreset] || rawPreset;
    return REGION_PRESETS.find(p => p.id === presetId) || REGION_PRESETS[0];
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

    const isSecondaryVariant = SECONDARY_VARIANT_RE.test(baseNoExt);
    const isCrackedOrModified = CRACK_BRACKET_RE.test(baseNoExt);

    const discMatch = baseNoExt.match(DISC_RE);
    const discTag = discMatch ? discMatch[1].toLowerCase() : '';

    let revScore = 0;
    const revMatch = baseNoExt.match(REV_RE);
    if (revMatch) {
      revScore = parseRevisionScore(revMatch[1], revMatch[2]);
    }

    // Parse parenthetical tags: languages, regions, and secondary extra tags count
    const parens = baseNoExt.match(/\(([^)]+)\)/g) || [];
    const regions = [];
    let hasRussianLang = false;
    let hasEnglishLang = false;
    let extraTagCount = 0;

    for (const p of parens) {
      const inner = p.slice(1, -1).trim();
      let matchedCore = false;

      if (/\bRu\b/i.test(inner)) hasRussianLang = true;
      if (/\bEn\b/i.test(inner)) hasEnglishLang = true;

      if (isLanguageOnlyParen(inner)) {
        matchedCore = true;
        continue;
      }

      for (const rk of REGION_KEYWORDS) {
        if (rk.re.test(inner)) {
          matchedCore = true;
          if (!regions.includes(rk.key)) {
            regions.push(rk.key);
          }
        }
      }

      if (DISC_RE.test(p) || REV_RE.test(p)) {
        matchedCore = true;
      }

      if (!matchedCore) {
        extraTagCount += 1;
      }
    }

    // Clean game title key for grouping 1G1R / 1GAR duplicates
    const titleKey = baseNoExt
      .replace(/\s*\([^)]*\)/g, '')
      .replace(/\s*\[[^\]]*\]/g, '')
      .replace(/\s+/g, ' ')
      .trim()
      .toLowerCase();

    // Release signature (ignores disc number so multi-disc sets stay together)
    const releaseKey = baseNoExt
      .replace(DISC_RE, '')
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
   * Collects missing discs from sibling buckets when a Redump revision (Rev 1)
   * was issued for only part of a multi-disc release (e.g. Disc 1 (Rev 1) + Disc 2 without Rev).
   */
  function addMissingDiscsFromSiblingBuckets(winningBucket, allBucketsInGroup, keptIds) {
    const winningDiscs = new Set(winningBucket.items.map(e => e.discTag).filter(Boolean));
    if (winningDiscs.size === 0) return;

    const missingDiscBest = new Map();
    for (const bucket of allBucketsInGroup) {
      if (bucket === winningBucket) continue;
      for (const entry of bucket.items) {
        if (!entry.discTag || winningDiscs.has(entry.discTag)) continue;
        const prev = missingDiscBest.get(entry.discTag);
        if (!prev || entry.score > prev.score) {
          missingDiscBest.set(entry.discTag, entry);
        }
      }
    }

    for (const entry of missingDiscBest.values()) {
      keptIds.add(entry.id);
    }
  }

  /**
   * Applies 1G1R filtering (1 game -> 1 ROM) to an array of file/ROM items.
   * @param {Array} items - items with { id, name, size }
   * @param {Object} options
   */
  function compute1G1R(items = [], options = {}) {
    const rawPreset = options.presetId || options.regionPreset || 'ru-eu-us-w-jp';
    const preset = getRegionPreset(rawPreset);
    const presetId = preset.id;
    const excludeBeta = options.excludeBeta !== false;
    const excludeUnl = options.excludeUnl !== false;
    const order = preset.order;

    const scoreItem = (info) => {
      let score = 0;
      let bestRegRank = -1;
      for (const r of info.regions) {
        const idx = order.indexOf(r);
        if (idx !== -1 && (bestRegRank === -1 || idx < bestRegRank)) {
          bestRegRank = idx;
        }
      }
      if (bestRegRank !== -1) {
        score += (order.length - bestRegRank) * 1000;
      } else {
        score += 200; // Unknown region - neutral baseline
      }

      if (presetId.startsWith('ru') && info.hasRussianLang) score += 600;
      if (info.hasEnglishLang) score += 250;

      score += info.revScore * 15;
      if (info.isVerified) score += 120;

      if (info.isAlt) score -= (350 + Math.min(info.altIndex, 10) * 10);
      if (info.isSecondaryVariant && !info.isAlt) score -= 90;
      if (info.isCrackedOrModified) score -= 450;

      score -= info.extraTagCount * 18;
      score -= Math.min(info.baseLen, 200) * 0.02;

      if (info.isBeta) score -= 50000;
      if (info.isUnl) score -= 40000;
      if (info.isBios) score -= 35000;

      return score;
    };

    const byTitle = new Map();
    const excludedIds = new Set();

    for (const item of items) {
      const id = item.id !== undefined ? item.id : item.name;
      const info = parseRomTitleInfo(item.name || '');

      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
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
      let bestBucket = null;
      for (const bucket of buckets) {
        if (!bestBucket || bucket.score > bestBucket.score) {
          bestBucket = bucket;
        }
      }
      if (bestBucket) {
        for (const entry of bestBucket.items) keptIds.add(entry.id);
        addMissingDiscsFromSiblingBuckets(bestBucket, buckets, keptIds);
      }
    }

    for (const item of items) {
      const id = item.id !== undefined ? item.id : item.name;
      if (!keptIds.has(id)) excludedIds.add(id);
    }

    let keptBytes = 0;
    let savedBytes = 0;
    for (const item of items) {
      const id = item.id !== undefined ? item.id : item.name;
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
   * Applies 1GAR filtering (1 game -> all selected regions) to an array of file/ROM items.
   * Excludes demos, prototypes, unlicensed dumps, and any regions outside allowedRegions.
   * Keeps only the latest clean revision per game in each allowed region (including all discs).
   * @param {Array} items - items with { id, name, size }
   * @param {Object} options - { presetId, allowedRegions, excludeBeta, excludeUnl }
   */
  function compute1GAR(items = [], options = {}) {
    const rawPreset = options.presetId || options.regionPreset || 'jp-us-eu-w';
    const preset = getRegionPreset(rawPreset);
    const excludeBeta = options.excludeBeta !== false;
    const excludeUnl = options.excludeUnl !== false;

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

    const scoreItemForRegion = (info, regionSlot) => {
      let score = 0;

      score += info.revScore * 15;
      if (info.isVerified) score += 120;

      if (info.regions.length === 1 && info.regions[0] === regionSlot) {
        score += 25;
      } else if (info.regions.length > 1) {
        score -= (info.regions.length - 1) * 8;
      }

      if (regionSlot === 'russia' && info.hasRussianLang) score += 60;
      if ((regionSlot === 'europe' || regionSlot === 'world' || regionSlot === 'usa') && info.hasEnglishLang) {
        score += 35;
      }

      if (info.isAlt) score -= (350 + Math.min(info.altIndex, 10) * 10);
      if (info.isSecondaryVariant && !info.isAlt) score -= 90;
      if (info.isCrackedOrModified) score -= 450;

      score -= info.extraTagCount * 18;
      score -= Math.min(info.baseLen, 200) * 0.02;

      if (info.isBeta) score -= 50000;
      if (info.isUnl) score -= 40000;
      if (info.isBios) score -= 35000;

      return score;
    };

    const byTitleAndRegion = new Map();

    for (const { item, id, info } of parsed) {
      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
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
        let bestBucket = null;
        for (const bucket of buckets) {
          if (!bestBucket || bucket.score > bestBucket.score) {
            bestBucket = bucket;
          }
        }
        if (bestBucket) {
          for (const entry of bestBucket.items) keptIds.add(entry.id);
          addMissingDiscsFromSiblingBuckets(bestBucket, buckets, keptIds);
        }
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
