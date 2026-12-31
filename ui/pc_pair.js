(() => {
  "use strict";

  const state = {
    pairCode: "",
    expiresAtMs: 0,
    countdownTimer: null,
    pollTimer: null,
    lastIpcInfoAt: 0,
    pendingGenSeq: 0,
    pendingRevokeSeq: 0
  };

  function tr(key, fallback) {
    if (typeof window.STORM_TR === "function") {
      const val = window.STORM_TR(key, window.STORM_CURRENT_LANG);
      if (val && val !== key) return val;
    }
    return fallback !== undefined ? fallback : key;
  }

  function showToast(kind, msg) {
    if (!msg) return;
    if (typeof window.__stormToast === "function") {
      window.__stormToast(kind, msg);
    }
  }

  function getWebPort() {
    const inp = document.getElementById("setWebPort");
    const val = inp ? Number(inp.value) : NaN;
    if (Number.isFinite(val) && val >= 1024 && val <= 65535) return val;
    return 18090;
  }

  function getHttpBaseUrl() {
    const proto = window.location.protocol;
    const host = window.location.hostname;
    if ((proto === "http:" || proto === "https:") && host && host !== "storm.localhost") {
      return "";
    }
    return `http://127.0.0.1:${getWebPort()}`;
  }

  function sendIpc(cmd, payload = {}) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      try {
        window.ipc.postMessage(JSON.stringify({ cmd, payload }));
        return true;
      } catch (err) { console.debug("[STORM]", err); }
    }
    return false;
  }

  async function copyText(text, isSecret) {
    const val = String(text || "").trim();
    if (!val || val === "------") return;
    if (isSecret && window.STORM_PRISM && window.STORM_PRISM.ClipboardGuard && typeof window.STORM_PRISM.ClipboardGuard.copySecret === "function") {
      try {
        await window.STORM_PRISM.ClipboardGuard.copySecret(val, 30000);
        showToast("success", tr("toast_saved", "Copied"));
        return;
      } catch (err) { console.debug("[STORM:clipGuard]", err); }
    }
    try {
      if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
        await navigator.clipboard.writeText(val);
        showToast("success", tr("toast_saved", "Copied"));
        return;
      }
    } catch (err) { console.debug("[STORM]", err); }
    const ta = document.createElement("textarea");
    ta.value = val;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand("copy");
      showToast("success", tr("toast_saved", "Copied"));
    } catch (err) { console.debug("[STORM]", err); }
    ta.remove();
  }

  function resolveExpiresAtMs(data) {
    if (!data || typeof data !== "object") return 0;
    const rawExp = data.expires_at_ms ?? data.expiresAtMs ?? data.expires_at ?? data.expiresAt;
    if (typeof rawExp === "number" && Number.isFinite(rawExp) && rawExp > 0) {
      return rawExp < 1e12 ? rawExp * 1000 : rawExp;
    }
    if (typeof rawExp === "string" && rawExp.trim()) {
      const parsed = Date.parse(rawExp);
      if (!Number.isNaN(parsed)) return parsed;
    }
    const ttl = Number(data.ttl_secs ?? data.expires_in_secs ?? data.expires_in ?? 0);
    if (Number.isFinite(ttl) && ttl > 0) {
      return Date.now() + ttl * 1000;
    }
    return 0;
  }

  function updateCountdownDisplay() {
    const cdEl = document.getElementById("pcPairCodeCountdown");
    const codeEl = document.getElementById("pcPairCodeValue");
    if (!cdEl) return;
    if (!state.pairCode || !state.expiresAtMs) {
      cdEl.textContent = "--:--";
      return;
    }
    const remMs = state.expiresAtMs - Date.now();
    if (remMs <= 0) {
      state.pairCode = "";
      state.expiresAtMs = 0;
      if (codeEl) codeEl.value = "------";
      cdEl.textContent = "00:00";
      if (state.countdownTimer) {
        clearInterval(state.countdownTimer);
        state.countdownTimer = null;
      }
      return;
    }
    const totalSecs = Math.ceil(remMs / 1000);
    const mins = Math.floor(totalSecs / 60);
    const secs = totalSecs % 60;
    cdEl.textContent = `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }

  function startCountdownTimer() {
    if (state.countdownTimer) {
      clearInterval(state.countdownTimer);
      state.countdownTimer = null;
    }
    updateCountdownDisplay();
    if (state.pairCode && state.expiresAtMs > Date.now()) {
      state.countdownTimer = setInterval(updateCountdownDisplay, 1000);
    }
  }

  function renderTailscaleUrls(urls) {
    const box = document.getElementById("pcTailscaleUrls");
    if (!box) return;
    if (window.STORM_PRISM && window.STORM_PRISM.SafeHtml && typeof window.STORM_PRISM.SafeHtml.setSafeHtml === "function") {
      window.STORM_PRISM.SafeHtml.setSafeHtml(box, "");
    } else {
      box.replaceChildren();
    }
    const list = Array.isArray(urls) ? urls.filter(Boolean) : [];
    if (list.length === 0) {
      const span = document.createElement("span");
      span.className = "pill-tag";
      span.textContent = "-";
      box.appendChild(span);
      return;
    }
    for (const item of list) {
      const str = String(item).trim();
      if (!str) continue;
      const fullUrl = /^https?:\/\//i.test(str) ? str : `http://${str}:${getWebPort()}`;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "pill-tag";
      btn.style.cursor = "pointer";
      btn.style.fontFamily = "var(--mono-family)";
      btn.textContent = fullUrl;
      btn.setAttribute("data-storm-tip", tr("qr_copy_url", "Copy"));
      btn.addEventListener("click", () => copyText(fullUrl, false));
      box.appendChild(btn);
    }
  }

  function applyPairInfo(data) {
    if (!data || typeof data !== "object") return;
    const lanBadge = document.getElementById("pcLanDiscoveryBadge");
    if (lanBadge) {
      const enabled = data.lan_discovery_enabled !== false && data.udp_discovery_enabled !== false && data.lan_discovery !== false;
      lanBadge.classList.toggle("is-safe", enabled);
      lanBadge.classList.toggle("is-warning", !enabled);
    }

    const port = Number(data.web_port || getWebPort());
    const rawTs = data.tailscale_urls || data.tailscale_ips || data.vpn_urls || data.vpn_ips || [];
    const tsUrls = Array.isArray(rawTs)
      ? rawTs.map((u) => (/^https?:\/\//i.test(String(u)) ? String(u) : `http://${u}:${port}`))
      : [];
    renderTailscaleUrls(tsUrls);

    const devCount = Number(
      data.paired_devices_count ??
      data.devices_count ??
      (Array.isArray(data.paired_devices) ? data.paired_devices.length : (Array.isArray(data.devices) ? data.devices.length : 0))
    );
    const countEl = document.getElementById("pcPairedDevicesCount");
    if (countEl && Number.isFinite(devCount)) {
      countEl.textContent = String(Math.max(0, devCount));
    }

    const activeCode = String(data.pair_code || data.code || "").trim();
    const expMs = resolveExpiresAtMs(data);
    if (activeCode && (!expMs || expMs > Date.now())) {
      state.pairCode = activeCode;
      state.expiresAtMs = expMs || (Date.now() + 300000);
      const codeEl = document.getElementById("pcPairCodeValue");
      if (codeEl) codeEl.value = activeCode;
      startCountdownTimer();
    }
  }

  function applyPairGenerated(data) {
    if (!data || typeof data !== "object") return;
    const code = String(data.pair_code || data.code || data.pin || "").trim();
    if (!code) return;
    state.pairCode = code;
    state.expiresAtMs = resolveExpiresAtMs(data) || (Date.now() + 300000);
    const codeEl = document.getElementById("pcPairCodeValue");
    if (codeEl) codeEl.value = code;
    startCountdownTimer();
    if (data.paired_devices_count != null) {
      applyPairInfo({ paired_devices_count: data.paired_devices_count });
    }
    showToast("success", code);
  }

  function applyPairRevoked(data) {
    const countEl = document.getElementById("pcPairedDevicesCount");
    if (countEl) {
      const nextCount = data && data.paired_devices_count != null ? Number(data.paired_devices_count) : 0;
      countEl.textContent = String(Math.max(0, nextCount));
    }
    showToast("success", tr("toast_saved", "Saved"));
  }

  window.__stormPairInfo = (data) => {
    state.lastIpcInfoAt = Date.now();
    applyPairInfo(data);
  };

  window.__stormPairGenerated = (data) => {
    state.pendingGenSeq += 1;
    applyPairGenerated(data);
  };

  window.__stormPairRevoked = (data) => {
    state.pendingRevokeSeq += 1;
    applyPairRevoked(data);
  };

  async function refreshPairInfo() {
    const sentIpc = sendIpc("pair_info", {});
    const waitMs = sentIpc ? 250 : 0;
    const reqTs = Date.now();
    setTimeout(async () => {
      if (sentIpc && state.lastIpcInfoAt >= reqTs) return;
      try {
        const res = await fetch(`${getHttpBaseUrl()}/api/storm/lan-info`, { cache: "no-store" });
        if (res.ok) {
          const data = await res.json();
          applyPairInfo(data);
        }
      } catch (err) { console.debug("[STORM]", err); }
    }, waitMs);
  }

  async function generatePairCode() {
    const seq = ++state.pendingGenSeq;
    const sentIpc = sendIpc("pair_generate", {});
    const waitMs = sentIpc ? 350 : 0;
    setTimeout(async () => {
      if (sentIpc && state.pendingGenSeq !== seq) return;
      try {
        const res = await fetch(`${getHttpBaseUrl()}/api/storm/pair/generate`, { method: "POST" });
        if (!res.ok) {
          showToast("error", tr("toast_error", "Error"));
          return;
        }
        const data = await res.json();
        applyPairGenerated(data);
      } catch (_) {
        showToast("error", tr("toast_error", "Error"));
      }
    }, waitMs);
  }

  async function revokePairDevices() {
    const seq = ++state.pendingRevokeSeq;
    const sentIpc = sendIpc("pair_revoke", {});
    const waitMs = sentIpc ? 350 : 0;
    setTimeout(async () => {
      if (sentIpc && state.pendingRevokeSeq !== seq) return;
      try {
        const res = await fetch(`${getHttpBaseUrl()}/api/storm/pair/devices`, { method: "DELETE" });
        if (!res.ok) {
          showToast("error", tr("toast_error", "Error"));
          return;
        }
        const data = await res.json().catch(() => ({ paired_devices_count: 0 }));
        applyPairRevoked(data);
      } catch (_) {
        showToast("error", tr("toast_error", "Error"));
      }
    }, waitMs);
  }

  function init() {
    if (!document.getElementById("pcPairingCard")) return;

    document.getElementById("btnGeneratePairCode")?.addEventListener("click", generatePairCode);
    document.getElementById("btnCopyPairCode")?.addEventListener("click", () => {
      const code = document.getElementById("pcPairCodeValue")?.value || state.pairCode;
      copyText(code, true);
    });
    document.getElementById("btnRevokePairDevices")?.addEventListener("click", revokePairDevices);

    function isPairPanelActive() {
      if (document.hidden) return false;
      const stab = document.getElementById("stabMobile");
      const modal = document.getElementById("settingsModal");
      return Boolean(stab && stab.classList.contains("active") && modal && !modal.classList.contains("hidden"));
    }

    function stopPoll() {
      if (state.pollTimer) {
        clearInterval(state.pollTimer);
        state.pollTimer = null;
      }
    }

    function syncPoll() {
      if (isPairPanelActive()) {
        if (!state.pollTimer) {
          state.pollTimer = setInterval(() => {
            if (!isPairPanelActive()) {
              stopPoll();
              return;
            }
            refreshPairInfo();
          }, 15000);
        }
      } else {
        stopPoll();
      }
    }

    document.getElementById("btnSettings")?.addEventListener("click", () => {
      setTimeout(() => { refreshPairInfo(); syncPoll(); }, 120);
    });
    document.querySelector('[data-stab="stabMobile"]')?.addEventListener("click", () => {
      setTimeout(() => { refreshPairInfo(); syncPoll(); }, 80);
    });
    document.querySelectorAll('[data-close-modal="settingsModal"]').forEach((btn) => {
      btn.addEventListener("click", () => setTimeout(syncPoll, 80));
    });
    document.addEventListener("visibilitychange", () => {
      if (document.hidden) {
        stopPoll();
      } else if (isPairPanelActive()) {
        refreshPairInfo();
        syncPoll();
      }
    });
    const settingsModalEl = document.getElementById("settingsModal");
    if (settingsModalEl && typeof MutationObserver !== "undefined") {
      const mo = new MutationObserver(() => syncPoll());
      mo.observe(settingsModalEl, { attributes: true, attributeFilter: ["class"] });
    }
    const stabMobileEl = document.getElementById("stabMobile");
    if (stabMobileEl && typeof MutationObserver !== "undefined") {
      const mo2 = new MutationObserver(() => syncPoll());
      mo2.observe(stabMobileEl, { attributes: true, attributeFilter: ["class"] });
    }

    setTimeout(() => { refreshPairInfo(); syncPoll(); }, 400);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init, { once: true });
  } else {
    init();
  }
})();
