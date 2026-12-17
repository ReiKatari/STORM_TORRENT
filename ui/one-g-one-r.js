(function () {
  "use strict";

  const REGION_PRESETS = [
    {
      id: "jp-us-eu-w",
      label: "Japan -> USA -> Europe -> World",
      order: ["japan", "usa", "europe", "world", "asia", "korea", "china", "uk", "australia", "canada", "germany", "france", "spain", "italy", "russia"],
      mainRegions: ["japan", "usa", "europe", "world"]
    },
    {
      id: "us-eu-w-jp",
      label: "USA -> Europe -> World -> Japan",
      order: ["usa", "europe", "world", "canada", "uk", "australia", "japan", "russia", "germany", "france", "spain", "italy", "korea", "china", "asia"],
      mainRegions: ["usa", "europe", "world", "japan"]
    },
    {
      id: "eu-us-w-jp",
      label: "Europe -> USA -> World -> Japan",
      order: ["europe", "usa", "world", "uk", "germany", "france", "spain", "italy", "australia", "canada", "russia", "japan", "korea", "china", "asia"],
      mainRegions: ["europe", "usa", "world", "japan"]
    },
    {
      id: "ru-eu-us-w-jp",
      label: "Russia -> Europe -> USA -> World -> Japan",
      order: ["russia", "europe", "usa", "world", "uk", "germany", "france", "spain", "italy", "australia", "canada", "japan", "korea", "china", "asia"],
      mainRegions: ["russia", "europe", "usa", "world", "japan"]
    },
    {
      id: "w-us-eu-jp",
      label: "World -> USA -> Europe -> Japan",
      order: ["world", "usa", "europe", "uk", "australia", "canada", "japan", "russia", "germany", "france", "spain", "italy", "korea", "china", "asia"],
      mainRegions: ["world", "usa", "europe", "japan"]
    }
  ];

  const ALL_SELECTABLE_REGIONS = [
    "japan", "usa", "europe", "world", "russia", "asia", "korea", "china",
    "uk", "australia", "canada", "germany", "france", "spain", "italy"
  ];

  const REGION_LABELS = {
    japan: "Japan",
    usa: "USA",
    europe: "Europe",
    world: "World",
    russia: "Russia",
    asia: "Asia",
    korea: "Korea",
    china: "China",
    uk: "UK",
    australia: "Australia",
    canada: "Canada",
    germany: "Germany",
    france: "France",
    spain: "Spain",
    italy: "Italy"
  };

  const PRESET_ALIASES = {
    ru_first: "ru-eu-us-w-jp",
    eu_first: "eu-us-w-jp",
    us_first: "us-eu-w-jp",
    w_first: "w-us-eu-jp",
    jp_first: "jp-us-eu-w"
  };

  // Demos, prototypes, betas, kiosk discs, previews, samplers, and promo/not-for-sale discs
  const BETA_PROTO_RE = /(?:\(|\[)(?:\s*(?:beta|proto|prototype|demo|sample|sampler|trial|trial movie|kiosk|preview|previews|promo|promotional|teaser|test|debug|alpha|wip|pre-release|prerelease|competition cart|taikenban|tentou|playable|tech demo|auto demo|store demo|demo disc|otameshi|yokokuban|shishaban|hibaihin)\b[^)\]]*|[^)\]]*\b(?:trade demo|playable demo|kiosk demo|store demo|demo version|trial edition|interactive sampler|promotional soundtrack sampler|soundtrack sampler|hits sampler|sneak preview|interactive preview|media preview|non-interactive preview|visual preview disc|special preview disc|previews|otameshi disc|soukan junbigou hibaihin|press kit)\b[^)\]]*)(?:\)|\])/i;

  // Unlicensed, pirate, bootleg, hack, aftermarket, homebrew, and GoodTools flags
  const UNL_PIRATE_RE = /\(\s*(?:unl|unlicensed|pirate|bootleg|hack|aftermarket|homebrew)\b[^)]*\)|\[\s*(?:b\d*|h\d*|p\d*|t\d*|f\d*|o\d*|bootleg|pirate|hack|unl|unlicensed)\s*\]/i;

  // System BIOS / firmware / enhancement chips
  const BIOS_RE = /^\[?bios\]?|\(\s*(?:bios|program|enhancement chip|system|system application|firmware)\s*\)/i;

  // Multi-disc / multi-side identifiers
  const DISC_PAREN_RE = /\((?:(?:disc|disk|cd|side|tape|part)\s*([0-9a-z]+)(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*([0-9a-z]+))?|(play|game|install)\s+(?:disc|disk))\)/i;
  const DISC_STRIP_RE = /\s*\((?:(?:disc|disk|cd|side|tape|part)\s*[0-9a-z]+(?:\s+of\s+[0-9a-z]+)?(?:\s+side\s*[0-9a-z]+)?|(?:play|game|install)\s+(?:disc|disk))\)/gi;

  // Companion / bonus game discs (kept alongside main game unless already included as an explicit numbered Disc N)
  const COMPANION_DISC_PAREN_RE = /^(mission briefing|the making of|making of|premium fan disc|fan disc|kisekae disc(?:\s+kanzenban)?|portrait cd|seiyuu interview[^)]*|append disc|data disc|omake cd|bonus cd|bonus disc|music disc|soundtrack disc|\+1\s*tasu ichi)$/i;

  // Software revisions: (Rev 0/1/2/A/B/1A/1.01), (v1.0.1/v1.1/v2.00), (Ver. 1.1), (Version 2.0)
  const REV_PAREN_RE = /^(rev|v|version|ver\.?)\s*[-]?\s*([0-9]+(?:\.[0-9]+)*[a-z]?|[a-z][0-9]*)$/i;
  // Redump Revised Edition: (RE), (RE1), (RE2), (RE3), (RE-1), (RE 2)
  const RE_EDITION_PAREN_RE = /^RE(?:[\s-]*([0-9]+))?$/i;
  // Redump Revision: (R), (R1), (R2), (R3)
  const R_REV_PAREN_RE = /^R[\s-]*([0-9]*)$/i;
  // Updates: (Update), (Update 1), (Update 2)
  const UPDATE_PAREN_RE = /^update(?:\s*[-]?\s*([0-9]+))?$/i;
  // Builds: (Build 1234)
  const BUILD_PAREN_RE = /^build\s+([0-9]+(?:\.[0-9]+)?)$/i;
  // Redump mastering/pressing ring codes: (1M)..(99M), (2M, 3M), (1S)..(99S), (4S, 7S), (1A)..(99W), (2MB3), (DW0xxx)
  const PRESSING_TOKEN_RE = /^(\d{1,3})([MSABCRW])(?:B?(\d+))?$/i;
  const DW_RING_TOKEN_RE = /^DW0*([0-9]+)$/i;
  // Redump PS1 / CD-i EDC sectors
  const EDC_PAREN_RE = /^EDC$/i;
  // Release dates: (YYYY-MM-DD) or (YYYY-MM)
  const ISO_DATE_PAREN_RE = /^(\d{4})-(\d{2})(?:-(\d{2}))?$/;
  // Neutral factory country tags
  const MADE_IN_PAREN_RE = /^made in\s+/i;

  // Alternate dumps and cracks
  const ALT_PAREN_RE = /\(\s*alt(?:\s*([0-9a-z]+))?\s*\)/i;
  const ALT_BRACKET_RE = /\[\s*a([0-9]*)\s*\]/i;
  const CRACK_BRACKET_RE = /\[\s*(?:cr|t|f|h|m|o|b)\b[^\]]*\]/i;

  // Cross-platform reissues, compilations, mini consoles, modern storefronts & boutique carts
  const CROSS_PLATFORM_REISSUE_RE = /virtual console|switch online|\bnso\b|\bswitch\b|classic mini|nes classic|snes classic|mega drive mini|genesis mini|pc engine mini|playstation classic|ps classic|turbografx-16 mini|astro city mini|egret ii mini|\bmini\b|evercade|qubyte classics|atari 50|polymega|collection|anthology|compilation|gamecube edition|gamecube|animal crossing|e-reader|steam|gog|itch\.io|humble|psn|xbla|xbox|ps3|ps4|ps5|ps[2345]\s+classics?|wiiware|dsiware|3dsware|eshop|(?:^|,\s*)digital(?:\s+(?:download|version|release))?(?:\s*$|,)|\bdownload\b|ique|limited run|strictly limited|retro-bit|iam8bit|fangamer|first press games|super rare games|columbus circle|piko interactive|pixelheart|playchoice-10|mega-tech|lodgenet|wonderwitch|arcade archives|\barcade\b(?!\s+disc\b)|\bmobile\b|\bandroid\b|\bios\b|sega ages|namcot collection|namco museum|^(?:nes|snes|smd|tgx|n64|gba|gbc|nds|3ds|wii|wii u|psp|ps2|ps1|psx)$/i;

  // Official later rereleases / budget reprints on the SAME original platform (+45: beat base first print, lose to explicit RE/Rev)
  const SAME_PLATFORM_RERELEASE_PAREN_RE = /^(?:rerelease|re-release|reprint|greatest hits|platinum|playstation the best|playstation 2 the best|psp the best|psone books|satakore|player'?s choice|best collection|sega all stars|value series|major wave|superlite|rockstar classics|budget(?:\s*-\s*.*)?)$/i;
  const NATIVE_RERELEASE_BRACKET_RE = /\[\s*re-release\s*\]/i;

  // Secondary / collector / promotional native variants (-60: below clean standard retail)
  const SECONDARY_NATIVE_PAREN_RE = /^(?:not for resale|nfr|covermount|coverdisk|seganet|sega channel|np|disk writer|shokai genteiban|genteiban|doukonban|dx pack|shokai seisanban|shokai tokutenban|deluxe pack|special disc|limited box|premium pack|premium package|gold edition|premium edition|collector'?s edition|limited edition|special edition|bundle|bonus|pack-in-video|pack-in video|cracked|trained|fixed|alt\b.*)$/i;
  const MODIFIED_PAREN_RE = /^(?:cracked|trained|fixed)$/i;

  const LANG_CODE_TOKEN_RE = /^(?:En|Ja|Fr|De|Es|It|Nl|Pt|Sv|No|Da|Fi|Zh|Ko|Pl|Ru|Cs|Hu|El|Tr|He|Ar|Ro|Hr|Sk|Sl|Uk|Bg|Ca|Eu|Gd|Th|Vi|Id|Ms|Af|Is|Et|Lv|Lt|Sr|Mk|Multi(?:\s*[0-9]+)?)(?:-[A-Za-z]{2})?$/i;
  const FULL_REGION_NAME_RE = /\b(?:russia|europe|usa|america|world|united kingdom|japan|germany|france|spain|italy|australia|canada|korea|china|asia|sweden|netherlands|holland|belgium|denmark|norway|finland|scandinavia|nordic|poland|portugal|brazil|mexico|greece|austria|switzerland|ireland|new zealand|latin america|taiwan|hong kong|israel|czech|hungary|turkey|india|south africa|argentina|chile|ukraine|croatia|slovakia|slovenia|benelux|unknown)\b/i;
  const STANDALONE_REGION_ABBR_RE = /^(?:EU|EUR|PAL|US|USA|JP|JPN|UK|RU|RUS|AU|AUS|CA|CAN|KR|KOR|CN|CHN|TW|HK|DE|GER|FR|FRA|ES|SPA|IT|ITA|NL|SE|NO|DK|FI|PL|PT|BR|MX)$/i;

  const REGION_KEYWORDS = [
    { key: "russia", re: /\b(russia|ru|rus)\b/i },
    { key: "europe", re: /\b(europe|eur|eu|pal)\b/i },
    { key: "usa", re: /\b(usa|us|u\.s\.a\.|america)\b/i },
    { key: "world", re: /\b(world)\b/i },
    { key: "uk", re: /\b(uk|united kingdom)\b/i },
    { key: "japan", re: /\b(japan|jpn|jp)\b/i },
    { key: "germany", re: /\b(germany|de|ger)\b/i },
    { key: "france", re: /\b(france|fr|fra)\b/i },
    { key: "spain", re: /\b(spain|es|spa)\b/i },
    { key: "italy", re: /\b(italy|it|ita)\b/i },
    { key: "australia", re: /\b(australia|aus|au)\b/i },
    { key: "canada", re: /\b(canada|can|ca)\b/i },
    { key: "korea", re: /\b(korea|kor|kr)\b/i },
    { key: "china", re: /\b(china|chn|cn)\b/i },
    { key: "taiwan", re: /\b(taiwan|tw)\b/i },
    { key: "hong_kong", re: /\b(hong kong|hk)\b/i },
    { key: "asia", re: /\b(asia)\b/i },
    { key: "sweden", re: /\b(sweden|swe|se)\b/i },
    { key: "netherlands", re: /\b(netherlands|holland|ned|nl)\b/i },
    { key: "denmark", re: /\b(denmark|den|dk)\b/i },
    { key: "norway", re: /\b(norway|nor|no)\b/i },
    { key: "finland", re: /\b(finland|fin|fi)\b/i },
    { key: "scandinavia", re: /\b(scandinavia|nordic)\b/i },
    { key: "belgium", re: /\b(belgium|bel|benelux)\b/i },
    { key: "austria", re: /\b(austria|aut)\b/i },
    { key: "switzerland", re: /\b(switzerland|che|sui)\b/i },
    { key: "poland", re: /\b(poland|pol|pl)\b/i },
    { key: "portugal", re: /\b(portugal|por|pt)\b/i },
    { key: "brazil", re: /\b(brazil|bra|br)\b/i },
    { key: "mexico", re: /\b(mexico|mex|mx)\b/i },
    { key: "latin_america", re: /\b(latin america)\b/i },
    { key: "greece", re: /\b(greece|gre)\b/i },
    { key: "ireland", re: /\b(ireland|irl)\b/i },
    { key: "new_zealand", re: /\b(new zealand|nz)\b/i },
    { key: "israel", re: /\b(israel|isr)\b/i },
    { key: "czech", re: /\b(czech|cze)\b/i },
    { key: "hungary", re: /\b(hungary|hun)\b/i },
    { key: "turkey", re: /\b(turkey|tur)\b/i },
    { key: "india", re: /\b(india|ind)\b/i },
    { key: "south_africa", re: /\b(south africa)\b/i },
    { key: "argentina", re: /\b(argentina|arg)\b/i },
    { key: "chile", re: /\b(chile)\b/i },
    { key: "ukraine", re: /\b(ukraine|ukr)\b/i },
    { key: "croatia", re: /\b(croatia|hrv)\b/i },
    { key: "slovakia", re: /\b(slovakia|svk)\b/i },
    { key: "slovenia", re: /\b(slovenia|svn)\b/i },
    { key: "unknown", re: /\b(unknown)\b/i }
  ];

  function isLanguageOnlyParen(inner) {
    if (!inner || FULL_REGION_NAME_RE.test(inner)) return false;
    const parts = inner.split(/[\s,+/-]+/).map(s => s.trim()).filter(Boolean);
    if (!parts.length) return false;
    if (parts.length === 1) {
      const p = parts[0];
      if (/^(?:En|Ja|Zh|Ko|Sv|Nl|Pl|Pt|Da|Fi|No|Cs|Hu|El|Tr|He|Ar|Multi)$/i.test(p)) return true;
      if (STANDALONE_REGION_ABBR_RE.test(p)) return false;
      return LANG_CODE_TOKEN_RE.test(p);
    }
    return parts.every(p => LANG_CODE_TOKEN_RE.test(p));
  }

  function parseRevisionToken(kind, rawVal) {
    const k = String(kind || "").toLowerCase();
    const val = String(rawVal || "").trim();
    if (!val) return 0;

    if (/^[a-z]$/i.test(val)) {
      return (val.toUpperCase().charCodeAt(0) - 64) * 10;
    }

    const alphaNum = val.match(/^([a-z])([0-9]+)$/i);
    if (alphaNum) {
      const letterVal = (alphaNum[1].toUpperCase().charCodeAt(0) - 64) * 10;
      const numVal = parseInt(alphaNum[2], 10);
      return letterVal + numVal * 0.1;
    }

    const numAlpha = val.match(/^([0-9]+)([a-z])$/i);
    if (numAlpha) {
      const major = parseInt(numAlpha[1], 10);
      const letterIdx = numAlpha[2].toUpperCase().charCodeAt(0) - 64;
      return major * 10 + letterIdx * 0.1;
    }

    const segs = val.split(".");
    const major = parseInt(segs[0], 10);
    if (Number.isNaN(major)) return 0;

    let minorVal = 0;
    if (segs.length >= 2 && segs[1] !== "") {
      const minorRaw = segs[1];
      const minorNum = parseInt(minorRaw, 10) || 0;
      minorVal = minorRaw.length === 1 ? minorNum * 10 : minorNum;
    }
    const patchNum = segs.length >= 3 ? (parseInt(segs[2], 10) || 0) : 0;

    if (k === "rev") {
      if (major === 0 && minorVal === 0 && patchNum === 0) return 0.5;
      return major * 10 + minorVal * 0.1 + patchNum * 0.01;
    }

    if (major === 0) {
      return 0.1 + minorVal * 0.004 + patchNum * 0.0001;
    }
    if (major === 1 && minorVal === 0 && patchNum === 0) {
      return 0.5;
    }
    return 10 + (major - 1) * 1000 + minorVal + patchNum * 0.05;
  }

  function parsePressingParen(inner) {
    const tokens = inner.split(/\s*,\s*/).map(t => t.trim()).filter(Boolean);
    if (!tokens.length) return null;
    const letterOrder = { M: 0.04, S: 0.03, A: 0.05, B: 0.06, C: 0.07, R: 0.08, W: 0.02 };
    let maxScore = 0;
    let matched = 0;
    for (const tok of tokens) {
      const pm = tok.match(PRESSING_TOKEN_RE);
      if (pm) {
        const num = parseInt(pm[1], 10);
        const letter = pm[2].toUpperCase();
        const sub = pm[3] ? parseInt(pm[3], 10) * 0.01 : 0;
        const score = num + (letterOrder[letter] || 0) + sub;
        if (score > maxScore) maxScore = score;
        matched += 1;
        continue;
      }
      const dw = tok.match(DW_RING_TOKEN_RE);
      if (dw) {
        const dwNum = parseInt(dw[1], 10) || 0;
        const score = 0.001 * dwNum;
        if (score > maxScore) maxScore = score;
        matched += 1;
        continue;
      }
      return null;
    }
    return matched > 0 ? maxScore : null;
  }

  function getRegionPreset(presetId) {
    const normalized = PRESET_ALIASES[presetId] || presetId || "jp-us-eu-w";
    return REGION_PRESETS.find(p => p.id === normalized) || REGION_PRESETS[0];
  }

  function parseRomTitleInfo(rawName) {
    const fileName = String(rawName || "").split("/").pop().split("\\").pop();
    const baseNoExt = fileName.replace(/\.(zip|7z|rar|iso|chd|cue|bin|rvz|wbfs|nsp|xci|cia|3ds|nds|gba|gbc|gb|sfc|smc|nes|md|gen|sms|gg|pce|ngp|ws|wsc|n64|z64|v64|pbp|cso|gdi|cdi|ccd|img|mdf|mds|ecm|gz|rom|a26|a52|a78|lnx|j64|vec|col|int|sg|sc|mx1|mx2|dsk|tap|tzx|adf|ipf|st|stx|prg|d64|t64|crt|cas|xex|atr|fdi|hdm|dim|nfd|thd|d88|ndd|pkg|rap|vpk)$/i, "");

    const isBeta = BETA_PROTO_RE.test(baseNoExt);
    const isUnl = UNL_PIRATE_RE.test(baseNoExt);
    const isBios = BIOS_RE.test(baseNoExt);
    const isVerified = /\[\s*!\s*\]/.test(baseNoExt);
    const isCrackedOrModified = CRACK_BRACKET_RE.test(baseNoExt);

    let isAlt = false;
    let altIndex = 0;
    const altParen = baseNoExt.match(ALT_PAREN_RE);
    const altBracket = baseNoExt.match(ALT_BRACKET_RE);
    if (altParen) {
      isAlt = true;
      altIndex = parseInt(altParen[1] || "1", 10) || 1;
    } else if (altBracket) {
      isAlt = true;
      altIndex = parseInt(altBracket[1] || "1", 10) || 1;
    }

    let discTag = "";
    const discMatch = baseNoExt.match(DISC_PAREN_RE);
    if (discMatch) {
      if (discMatch[1]) {
        const num = String(discMatch[1]).toLowerCase();
        const side = discMatch[2] ? `_side_${String(discMatch[2]).toLowerCase()}` : "";
        discTag = `${num}${side}`;
      } else if (discMatch[3]) {
        discTag = String(discMatch[3]).toLowerCase();
      }
    }

    let revScore = 0;
    let pressingScore = 0;
    let buildScore = 0;
    let dateScore = 0;
    let hasEdc = false;
    let isCrossPlatformReissue = false;
    let crossPlatformPortTag = "";
    let isSamePlatformRerelease = NATIVE_RERELEASE_BRACKET_RE.test(baseNoExt);
    let isSecondaryVariant = isAlt;
    let hasRussianLang = false;
    let hasEnglishLang = false;
    let companionTag = "";
    const regions = [];
    let extraTagCount = 0;

    const parenMatches = baseNoExt.match(/\(([^)]+)\)/g) || [];
    for (const rawParen of parenMatches) {
      const inner = rawParen.slice(1, -1).trim();
      if (!inner) continue;

      if (DISC_PAREN_RE.test(rawParen)) {
        continue;
      }

      const compMatch = inner.match(COMPANION_DISC_PAREN_RE);
      if (compMatch) {
        companionTag = compMatch[1].toLowerCase().replace(/\s+/g, " ");
        continue;
      }

      if (isLanguageOnlyParen(inner)) {
        if (/\bRu\b/i.test(inner)) hasRussianLang = true;
        if (/\bEn\b/i.test(inner)) hasEnglishLang = true;
        continue;
      }

      const revM = inner.match(REV_PAREN_RE);
      if (revM) {
        const s = parseRevisionToken(revM[1], revM[2]);
        if (s > revScore) revScore = s;
        continue;
      }

      const reM = inner.match(RE_EDITION_PAREN_RE);
      if (reM) {
        const reNum = reM[1] ? parseInt(reM[1], 10) : 0;
        const s = reNum <= 0 ? 10 : (reNum === 1 ? 11 : reNum * 10);
        if (s > revScore) revScore = s;
        continue;
      }

      const rRevM = inner.match(R_REV_PAREN_RE);
      if (rRevM) {
        const rNum = rRevM[1] ? parseInt(rRevM[1], 10) : 1;
        const s = Math.max(1, rNum) * 10;
        if (s > revScore) revScore = s;
        continue;
      }

      const updM = inner.match(UPDATE_PAREN_RE);
      if (updM) {
        const uNum = updM[1] ? parseInt(updM[1], 10) : 0;
        const s = 5 + uNum * 5;
        if (s > revScore) revScore = s;
        continue;
      }

      const buildM = inner.match(BUILD_PAREN_RE);
      if (buildM) {
        const bVal = parseFloat(buildM[1]) || 0;
        if (bVal > buildScore) buildScore = bVal;
        continue;
      }

      const pressVal = parsePressingParen(inner);
      if (pressVal !== null) {
        if (pressVal > pressingScore) pressingScore = pressVal;
        continue;
      }

      if (EDC_PAREN_RE.test(inner)) {
        hasEdc = true;
        continue;
      }

      const dateM = inner.match(ISO_DATE_PAREN_RE);
      if (dateM) {
        const yr = parseInt(dateM[1], 10);
        const mo = parseInt(dateM[2], 10);
        const dy = dateM[3] ? parseInt(dateM[3], 10) : 1;
        if (yr >= 1970 && yr <= 2099 && mo >= 1 && mo <= 12 && dy >= 1 && dy <= 31) {
          const dScore = (yr - 1970) * 0.2 + mo * 0.015 + dy * 0.0004;
          if (dScore > dateScore) dateScore = dScore;
        }
        continue;
      }

      if (MADE_IN_PAREN_RE.test(inner)) {
        continue;
      }

      if (CROSS_PLATFORM_REISSUE_RE.test(inner)) {
        isCrossPlatformReissue = true;
        if (!crossPlatformPortTag) crossPlatformPortTag = inner.toLowerCase();
        continue;
      }

      if (SAME_PLATFORM_RERELEASE_PAREN_RE.test(inner)) {
        isSamePlatformRerelease = true;
        continue;
      }

      if (SECONDARY_NATIVE_PAREN_RE.test(inner)) {
        isSecondaryVariant = true;
        continue;
      }

      if (MODIFIED_PAREN_RE.test(inner)) {
        isSecondaryVariant = true;
        continue;
      }

      if (ALT_PAREN_RE.test(rawParen)) {
        isSecondaryVariant = true;
        continue;
      }

      let matchedRegion = false;
      for (const rk of REGION_KEYWORDS) {
        if (rk.re.test(inner)) {
          matchedRegion = true;
          if (!regions.includes(rk.key)) {
            regions.push(rk.key);
          }
        }
      }

      if (!matchedRegion) {
        extraTagCount += 1;
      }
    }

    const titleKey = baseNoExt
      .replace(/\s*\([^)]*\)/g, "")
      .replace(/\s*\[[^\]]*\]/g, "")
      .replace(/\s+/g, " ")
      .trim()
      .toLowerCase();

    const releaseKey = baseNoExt
      .replace(DISC_STRIP_RE, "")
      .replace(/\s+/g, " ")
      .trim()
      .toLowerCase();

    return {
      titleKey: titleKey || baseNoExt.toLowerCase(),
      releaseKey,
      discTag,
      companionTag,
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
      isSamePlatformRerelease,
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

  function scoreNativeRevisionQuality(info) {
    let score = 0;

    // 1. Cross-platform ports/reissues always lose to native releases (-25000)
    if (info.isCrossPlatformReissue) score -= 25000;

    // 2. Software revisions (weight * 40, monotonic compression above 100)
    if (info.revScore > 0) {
      score += info.revScore <= 100
        ? (info.revScore * 40)
        : (4000 + Math.log10(1 + (info.revScore - 100)) * 900);
    }

    // 3. Redump mastering/pressing codes (weight * 35 up to 4, monotonic compression < 380)
    if (info.pressingScore > 0) {
      score += info.pressingScore <= 4
        ? (info.pressingScore * 35)
        : (140 + 240 * ((info.pressingScore - 4) / (info.pressingScore + 21)));
    }

    // 4. Same-platform official rerelease / budget bugfix reprint (+45: beats first print, loses to RE/Rev/2M)
    if (info.isSamePlatformRerelease && !info.isCrossPlatformReissue) {
      score += 45;
    }

    // 5. Build, EDC, release date, verified [!]
    if (info.buildScore > 0) score += Math.min(info.buildScore, 50000) * 0.002;
    if (info.hasEdc) score += 8;
    if (info.dateScore > 0) score += info.dateScore;
    if (info.isVerified) score += 120;

    // 6. Clean retail beats (Alt), cracks, and secondary collector variants
    if (info.isAlt) score -= (500 + Math.min(info.altIndex, 10) * 10);
    if (info.isSecondaryVariant && !info.isAlt) score -= 60;
    if (info.isCrackedOrModified) score -= 600;

    // 7. Prefer cleaner titles without extraneous tags
    score -= info.extraTagCount * 18;
    score -= Math.min(info.baseLen, 240) * 0.01;

    // 8. Fallback penalties if not pre-filtered
    if (info.isBeta) score -= 50000;
    if (info.isUnl) score -= 40000;
    if (info.isBios) score -= 35000;

    return score;
  }

  function normalizeCompanionSlot(tag) {
    const t = String(tag || "").toLowerCase().trim();
    if (!t) return "";
    if (t.startsWith("kisekae disc")) return "kisekae disc";
    if (t.includes("making of")) return "making of";
    if (t.includes("fan disc")) return "fan disc";
    if (t.startsWith("seiyuu interview")) return "seiyuu interview";
    return t;
  }

  function selectBestItemsInGroup(buckets, keptIds) {
    // Separate standalone companion-only entries (no numbered discTag, but has companionTag)
    // so main game selection isn't distorted by bonus discs like (Mission Briefing) / (The Making of)
    const mainBuckets = [];
    const companionEntries = [];

    for (const bucket of buckets) {
      const mainItems = [];
      for (const entry of bucket.items) {
        if (!entry.discTag && entry.companionTag) {
          companionEntries.push(entry);
        } else {
          mainItems.push(entry);
        }
      }
      if (mainItems.length > 0) {
        let bestMainScore = -Infinity;
        for (const e of mainItems) {
          if (e.score > bestMainScore) bestMainScore = e.score;
        }
        mainBuckets.push({ score: bestMainScore, items: mainItems });
      }
    }

    const activeBuckets = mainBuckets.length > 0 ? mainBuckets : buckets;
    let bestBucket = null;
    for (const bucket of activeBuckets) {
      if (!bestBucket || bucket.score > bestBucket.score) {
        bestBucket = bucket;
      }
    }
    if (!bestBucket) return;

    const keptCompanionSlots = new Set();
    const winningDiscs = new Set(bestBucket.items.map(e => e.discTag).filter(Boolean));

    if (winningDiscs.size === 0) {
      for (const entry of bestBucket.items) {
        keptIds.add(entry.id);
        if (entry.companionTag) keptCompanionSlots.add(normalizeCompanionSlot(entry.companionTag));
      }
      // Preserve explicit (Disc 2)/(Disc 3) if Redump omits (Disc 1) on the first disc
      let hasExplicitDisc1 = false;
      const extraHigherDiscs = new Map();
      for (const bucket of activeBuckets) {
        for (const entry of bucket.items) {
          if (!entry.discTag) continue;
          if (entry.discTag === "1" || entry.discTag === "a") {
            hasExplicitDisc1 = true;
          } else {
            const prev = extraHigherDiscs.get(entry.discTag);
            if (!prev || entry.score > prev.score) extraHigherDiscs.set(entry.discTag, entry);
          }
        }
      }
      if (!hasExplicitDisc1 && extraHigherDiscs.size > 0) {
        for (const entry of extraHigherDiscs.values()) {
          keptIds.add(entry.id);
          if (entry.companionTag) keptCompanionSlots.add(normalizeCompanionSlot(entry.companionTag));
        }
      }
    } else {
      // Multi-disc game: pick the freshest revision independently for each disc slot
      const bestByDisc = new Map();
      for (const bucket of activeBuckets) {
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
        if (entry.companionTag) keptCompanionSlots.add(normalizeCompanionSlot(entry.companionTag));
      }
    }

    // Preserve genuine companion discs (e.g. Mission Briefing, The Making of, Premium Fan Disc, Kisekae Disc)
    // unless that companion slot is already part of the kept numbered multi-disc set (e.g. Disc 2 Omake CD)
    if (companionEntries.length > 0 && mainBuckets.length > 0) {
      const bestByCompanion = new Map();
      for (const entry of companionEntries) {
        const cSlot = normalizeCompanionSlot(entry.companionTag);
        if (!cSlot || keptCompanionSlots.has(cSlot)) continue;
        const prev = bestByCompanion.get(cSlot);
        if (!prev || entry.score > prev.score || (entry.score === prev.score && (entry.size || 0) > (prev.size || 0))) {
          bestByCompanion.set(cSlot, entry);
        }
      }
      for (const entry of bestByCompanion.values()) {
        keptIds.add(entry.id);
      }
    }
  }

  function detectNativePortTorrent(parsedItems) {
    if (parsedItems.length < 15) return false;
    const byTag = new Map();
    for (const p of parsedItems) {
      if (p.info.isCrossPlatformReissue && p.info.crossPlatformPortTag) {
        byTag.set(p.info.crossPlatformPortTag, (byTag.get(p.info.crossPlatformPortTag) || 0) + 1);
      }
    }
    let maxTagCount = 0;
    for (const c of byTag.values()) {
      if (c > maxTagCount) maxTagCount = c;
    }
    return (maxTagCount / parsedItems.length) >= 0.75;
  }

  function compute1G1R(items, options) {
    const list = Array.isArray(items) ? items : [];
    const opts = options || {};
    const rawPreset = opts.presetId || opts.regionPreset || "ru-eu-us-w-jp";
    const preset = getRegionPreset(rawPreset);
    const presetId = preset.id;
    const excludeBeta = opts.excludeBeta !== false;
    const excludeUnl = opts.excludeUnl !== false;
    const excludePorts = opts.excludePorts !== false;
    const order = preset.order;

    const parsed = list.map(item => ({
      item,
      id: item.id !== undefined ? item.id : item.name,
      info: parseRomTitleInfo(item.name || "")
    }));
    const isPortCollection = detectNativePortTorrent(parsed);

    const scoreItem = (info) => {
      let score = 0;
      let bestRegRank = 999;
      for (const r of info.regions) {
        const idx = order.indexOf(r);
        if (idx !== -1 && idx < bestRegRank) bestRegRank = idx;
      }
      if (bestRegRank < 999) {
        score += (order.length - bestRegRank) * 1000;
      } else {
        score += 200;
      }
      if (presetId.startsWith("ru") && info.hasRussianLang) score += 600;
      if (info.hasEnglishLang) score += 250;
      score += scoreNativeRevisionQuality(info);
      return score;
    };

    const byTitle = new Map();
    for (const { item, id, info } of parsed) {
      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
        continue;
      }
      if (excludePorts && !isPortCollection && info.isCrossPlatformReissue) {
        continue;
      }
      const score = scoreItem(info);
      if (!byTitle.has(info.titleKey)) byTitle.set(info.titleKey, new Map());
      const relMap = byTitle.get(info.titleKey);
      if (!relMap.has(info.releaseKey)) relMap.set(info.releaseKey, { score, items: [] });
      const relBucket = relMap.get(info.releaseKey);
      if (score > relBucket.score) relBucket.score = score;
      relBucket.items.push({ id, size: item.size || 0, discTag: info.discTag, companionTag: info.companionTag, score });
    }

    const keptIds = new Set();
    for (const [, relMap] of byTitle.entries()) {
      selectBestItemsInGroup([...relMap.values()], keptIds);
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
      mode: "1g1r",
      keptIds,
      selectedIds: keptIds,
      excludedIds,
      keptCount: keptIds.size,
      excludedCount: excludedIds.size,
      skippedCount: excludedIds.size,
      totalCount: list.length,
      keptBytes,
      savedBytes
    };
  }

  function compute1GAR(items, options) {
    const list = Array.isArray(items) ? items : [];
    const opts = options || {};
    const rawPreset = opts.presetId || opts.regionPreset || "jp-us-eu-w";
    const preset = getRegionPreset(rawPreset);
    const excludeBeta = opts.excludeBeta !== false;
    const excludeUnl = opts.excludeUnl !== false;
    const excludePorts = opts.excludePorts !== false;

    const allowedList = Array.isArray(opts.allowedRegions) && opts.allowedRegions.length > 0
      ? [...new Set(opts.allowedRegions.map(r => String(r).toLowerCase().trim()).filter(Boolean))]
      : [...preset.mainRegions];
    const allowedSet = new Set(allowedList);

    const parsed = list.map(item => ({
      item,
      id: item.id !== undefined ? item.id : item.name,
      info: parseRomTitleInfo(item.name || "")
    }));
    const hasAnyRegionalItem = parsed.some(p => p.info.regions.length > 0);
    const isPortCollection = detectNativePortTorrent(parsed);

    const scoreItemForRegion = (info, regionSlot) => {
      let score = scoreNativeRevisionQuality(info);
      if (info.regions.length === 1 && info.regions[0] === regionSlot) {
        score += 25;
      } else if (info.regions.length > 1) {
        score -= (info.regions.length - 1) * 8;
      }
      if (regionSlot === "russia" && info.hasRussianLang) score += 60;
      if ((regionSlot === "europe" || regionSlot === "world" || regionSlot === "usa") && info.hasEnglishLang) {
        score += 35;
      }
      return score;
    };

    const byTitleAndRegion = new Map();
    for (const { item, id, info } of parsed) {
      if ((excludeBeta && info.isBeta) || (excludeUnl && (info.isUnl || info.isBios))) {
        continue;
      }
      if (excludePorts && !isPortCollection && info.isCrossPlatformReissue) {
        continue;
      }

      let targetSlots = [];
      if (info.regions.length > 0) {
        targetSlots = info.regions.filter(r => allowedSet.has(r));
        if (targetSlots.length === 0) continue;
      } else if (!hasAnyRegionalItem) {
        targetSlots = ["_all"];
      } else {
        continue;
      }

      if (!byTitleAndRegion.has(info.titleKey)) byTitleAndRegion.set(info.titleKey, new Map());
      const regionMap = byTitleAndRegion.get(info.titleKey);

      for (const slot of targetSlots) {
        if (!regionMap.has(slot)) regionMap.set(slot, new Map());
        const relMap = regionMap.get(slot);
        const score = scoreItemForRegion(info, slot);
        if (!relMap.has(info.releaseKey)) relMap.set(info.releaseKey, { score, items: [] });
        const relBucket = relMap.get(info.releaseKey);
        if (score > relBucket.score) relBucket.score = score;
        relBucket.items.push({ id, size: item.size || 0, discTag: info.discTag, companionTag: info.companionTag, score });
      }
    }

    const keptIds = new Set();
    for (const [, regionMap] of byTitleAndRegion.entries()) {
      for (const [, relMap] of regionMap.entries()) {
        selectBestItemsInGroup([...relMap.values()], keptIds);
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
      mode: "1gar",
      allowedRegions: allowedList,
      keptIds,
      selectedIds: keptIds,
      excludedIds,
      keptCount: keptIds.size,
      excludedCount: excludedIds.size,
      skippedCount: excludedIds.size,
      totalCount: list.length,
      keptBytes,
      savedBytes
    };
  }

  function splitFileName(pathStr) {
    const normalized = String(pathStr || "").replace(/\\/g, "/");
    const slashIdx = normalized.lastIndexOf("/");
    const dir = slashIdx >= 0 ? normalized.slice(0, slashIdx + 1) : "";
    const file = slashIdx >= 0 ? normalized.slice(slashIdx + 1) : normalized;
    const dotIdx = file.lastIndexOf(".");
    if (dotIdx <= 0) return { dir, base: file, ext: "" };
    return { dir, base: file.slice(0, dotIdx), ext: file.slice(dotIdx) };
  }

  function applyBatchRenamePreview(pathStr, opts) {
    const o = opts || {};
    const { dir, base, ext } = splitFileName(pathStr);
    let nextBase = base;
    if (o.stripTags) {
      nextBase = nextBase.replace(/\s*\([^)]*\)|\s*\[[^\]]*\]/g, "").replace(/\s+/g, " ").trim();
    }
    const findText = String(o.findText || "");
    if (findText.length > 0) {
      nextBase = nextBase.split(findText).join(String(o.replaceText || ""));
    }
    const prefix = String(o.prefix || "");
    const suffix = String(o.suffix || "");
    if (prefix) nextBase = prefix + nextBase;
    if (suffix) nextBase = nextBase + suffix;
    nextBase = nextBase.replace(/[<>:"|?*]/g, "_").trim();
    if (!nextBase) nextBase = base;
    return dir + nextBase + ext;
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
