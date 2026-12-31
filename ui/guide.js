/* STORM TORRENT - Interactive Multilingual Guide (Law 46) */
(function () {
  "use strict";

  const CHAPTERS = [
    {
      id: "main",
      titleKey: "guide_ch_main",
      titleFallback: "Main Workspace",
      img: "/guide/main.png",
      jumpAction: "main",
      jumpKey: "guide_jump_main",
      jumpFallback: "Go to Torrents",
      pins: [
        {
          n: 1, x: 10, y: 34, bx: 1, by: 10, bw: 17, bh: 78,
          tKey: "guide_m1_t", tFallback: "Sidebar Filters and Categories",
          dKey: "guide_m1_d", dFallback: "Filter transfers by state, custom categories, tags, and live STORM MINERVA health."
        },
        {
          n: 2, x: 46, y: 14, bx: 19, by: 10, bw: 80, bh: 8,
          tKey: "guide_m2_t", tFallback: "Action Toolbar",
          dKey: "guide_m2_d", dFallback: "Add torrents or magnets, control queue, create .torrent files, open RSS, stats, and snapshots."
        },
        {
          n: 3, x: 58, y: 27, bx: 19, by: 19, bw: 80, bh: 23,
          tKey: "guide_m3_t", tFallback: "KPI Cards and Speed Graph",
          dKey: "guide_m3_d", dFallback: "Monitor live download/upload rates, switch speed profiles, and inspect real-time spline charts."
        },
        {
          n: 4, x: 55, y: 74, bx: 19, by: 60, bw: 80, bh: 38,
          tKey: "guide_m4_t", tFallback: "Torrent List and Details Drawer",
          dKey: "guide_m4_d", dFallback: "Switch between cards and table views, resize columns, and inspect pieces, files, trackers, and logs."
        },
        {
          n: 5, x: 83, y: 5, bx: 76, by: 1, bw: 15, bh: 6,
          tKey: "guide_m5_t", tFallback: "Compact Mode and Mini-Widget",
          dKey: "guide_m5_d", dFallback: "Switch into compact mode or pin the floating mini-widget on top of other windows."
        }
      ]
    },
    {
      id: "add",
      titleKey: "guide_ch_add",
      titleFallback: "Add Torrent",
      img: "/guide/add.png",
      jumpAction: "add",
      jumpKey: "guide_jump_add",
      jumpFallback: "Open Add Torrent",
      pins: [
        {
          n: 1, x: 20, y: 26, bx: 3, by: 14, bw: 32, bh: 24,
          tKey: "guide_a1_t", tFallback: "Save Path and Recent Folders",
          dKey: "guide_a1_d", dFallback: "Choose destination folders, pick from recent paths, and check free disk space in real time."
        },
        {
          n: 2, x: 64, y: 66, bx: 37, by: 45, bw: 60, bh: 44,
          tKey: "guide_a2_t", tFallback: "Interactive File Tree and Batch Rename",
          dKey: "guide_a2_d", dFallback: "Check files, set priorities, create virtual folders, drag items, and batch-rename paths."
        },
        {
          n: 3, x: 64, y: 34, bx: 37, by: 27, bw: 60, bh: 16,
          tKey: "guide_a3_t", tFallback: "1G1R / 1GAR / DAT ROM Filters",
          dKey: "guide_a3_d", dFallback: "Automatically filter ROM sets by region priority, exclude prototypes/betas, or match DAT files."
        },
        {
          n: 4, x: 20, y: 68, bx: 3, by: 54, bw: 32, bh: 28,
          tKey: "guide_a4_t", tFallback: "Content Layout and Stop Condition",
          dKey: "guide_a4_d", dFallback: "Configure subfolder structure, stop triggers, categories, tags, and sequential order."
        }
      ]
    },
    {
      id: "stats",
      titleKey: "guide_ch_stats",
      titleFallback: "Lifetime Statistics",
      img: "/guide/stats.png",
      jumpAction: "stats",
      jumpKey: "guide_jump_stats",
      jumpFallback: "Open Statistics",
      pins: [
        {
          n: 1, x: 50, y: 25, bx: 6, by: 14, bw: 88, bh: 22,
          tKey: "guide_st1_t", tFallback: "Period Selector and Summary KPIs",
          dKey: "guide_st1_d", dFallback: "Switch 7, 14, or 30 day windows and review today, weekly, monthly, and all-time totals."
        },
        {
          n: 2, x: 50, y: 50, bx: 6, by: 38, bw: 88, bh: 26,
          tKey: "guide_st2_t", tFallback: "Daily Traffic Chart",
          dKey: "guide_st2_d", dFallback: "Hover over daily bars to inspect exact downloaded and uploaded volumes per date."
        },
        {
          n: 3, x: 30, y: 74, bx: 6, by: 66, bw: 44, bh: 18,
          tKey: "guide_st3_t", tFallback: "Top Largest and Top Seeders",
          dKey: "guide_st3_d", dFallback: "Quickly spot your largest downloads and most actively seeded transfers."
        },
        {
          n: 4, x: 70, y: 74, bx: 50, by: 66, bw: 44, bh: 18,
          tKey: "guide_st4_t", tFallback: "Category and Drive Distribution",
          dKey: "guide_st4_d", dFallback: "Analyze storage and bandwidth usage broken down by category and physical drive."
        }
      ]
    },
    {
      id: "settings",
      titleKey: "guide_ch_settings",
      titleFallback: "Settings and Automation",
      img: "/guide/settings.png",
      jumpAction: "settings",
      jumpKey: "guide_jump_settings",
      jumpFallback: "Open Settings",
      pins: [
        {
          n: 1, x: 50, y: 34, bx: 12, by: 20, bw: 76, bh: 30,
          tKey: "guide_s1_t", tFallback: "Themes, Accents, Fonts and 16 Languages",
          dKey: "guide_s1_d", dFallback: "Personalize 13 themes, 13 accent colors, 11 UI fonts, scaling, and full RTL/LTR localization."
        },
        {
          n: 2, x: 36, y: 16, bx: 24, by: 12, bw: 26, bh: 7,
          tKey: "guide_s2_t", tFallback: "Speed Limits, 7x24 Schedule and Game Mode",
          dKey: "guide_s2_d", dFallback: "Paint weekly speed schedules and auto-throttle transfers when games or fullscreen apps run."
        },
        {
          n: 3, x: 64, y: 16, bx: 52, by: 12, bw: 20, bh: 7,
          tKey: "guide_s3_t", tFallback: "Network, Encryption and VPN Kill Switch",
          dKey: "guide_s3_d", dFallback: "Configure MSE/PE encryption, bind to a VPN interface, enable Kill Switch, and test ports."
        },
        {
          n: 4, x: 76, y: 66, bx: 12, by: 52, bw: 76, bh: 32,
          tKey: "guide_s4_t", tFallback: "Mobile PWA and Task Snapshots",
          dKey: "guide_s4_d", dFallback: "Pair your phone over LAN QR code and configure automatic portable task list backups."
        }
      ]
    }
  ];

  const Guide = {
    chapterIdx: 0,
    pinIdx: 0,
    searchQuery: "",

    render(root, helpers) {
      if (!root || !helpers) return;
      const t = (k, fb) => (typeof helpers.tr === "function" ? helpers.tr(k, fb) : (fb || k));
      const esc = typeof helpers.esc === "function"
        ? helpers.esc
        : (s) => String(s ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      const activePin = ch.pins[this.pinIdx] || ch.pins[0];
      const isRtl = document.documentElement.dir === "rtl";

      const html = `<div class="guide-shell">
        <div class="page-head">
          <div>
            <p class="page-sub">${esc(t("guide_sub", "Interactive visual overview of every STORM TORRENT workspace, filter, and tool."))}</p>
          </div>
          <button class="btn-3d btn-primary btn-sm" id="btnGuideJump" type="button">${esc(t(ch.jumpKey, ch.jumpFallback))}</button>
        </div>

        <div class="guide-search-row" style="margin:6px 0 8px;">
          <input class="storm-input" id="guideSearchInput" type="search" value="${esc(this.searchQuery || "")}" placeholder="${esc(t("guide_search_placeholder", "Search guide chapters and steps..."))}" aria-label="${esc(t("guide_search_placeholder", "Search guide"))}" style="width:100%;" />
        </div>
        <div class="guide-tabs">
          ${CHAPTERS.map((c, i) => `<button class="guide-tab ${i === this.chapterIdx ? "active" : ""}" data-gch="${i}" type="button">${esc(t(c.titleKey, c.titleFallback))}</button>`).join("")}
        </div>

        <div class="guide-grid">
          <div class="guide-shot-wrap" id="guideShotWrap">
            <img id="guideShotImg" src="${esc(ch.img)}" alt="${esc(t(ch.titleKey, ch.titleFallback))}" draggable="false"/>
            <div class="guide-shot-fallback hidden" id="guideShotFallback">
              <div class="guide-fallback-badge">STORM TORRENT</div>
              <div class="guide-fallback-title">${esc(t(ch.titleKey, ch.titleFallback))}</div>
            </div>
            ${ch.pins.map((p, i) => {
              const bx = isRtl ? 100 - p.bx - p.bw : p.bx;
              const px = isRtl ? 100 - p.x : p.x;
              return `<div class="guide-box ${i === this.pinIdx ? "active" : ""}" data-gbox="${i}" style="left:${bx}%;top:${p.by}%;width:${p.bw}%;height:${p.bh}%"></div>
                <button class="guide-pin ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" type="button" style="left:${px}%;top:${p.y}%" aria-label="${esc(t(p.tKey, p.tFallback))}">${p.n}</button>`;
            }).join("")}
          </div>

          <div class="guide-steps">
            ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" role="button" tabindex="0">
              <div class="guide-card-num">${p.n}</div>
              <div>
                <h4>${esc(t(p.tKey, p.tFallback))}</h4>
                <p>${esc(t(p.dKey, p.dFallback))}</p>
              </div>
            </div>`).join("")}
            <div class="guide-nav-row">
              <button class="btn-3d btn-sm btn-ghost" id="btnGuidePrev" type="button">${esc(t("guide_prev", "Previous"))}</button>
              <span style="font-size:12px;color:var(--muted)" class="tabular">${activePin.n} / ${ch.pins.length}</span>
              <button class="btn-3d btn-sm btn-primary" id="btnGuideNext" type="button">${esc(t("guide_next", "Next"))}</button>
            </div>
          </div>
        </div>
      </div>`;
      if (window.STORM_PRISM && window.STORM_PRISM.SafeHtml && typeof window.STORM_PRISM.SafeHtml.setSafeHtml === "function") {
        window.STORM_PRISM.SafeHtml.setSafeHtml(root, html);
      } else {
        root.textContent = t("guide_sub", "Guide");
      }

      const imgEl = root.querySelector("#guideShotImg");
      const fbEl = root.querySelector("#guideShotFallback");
      if (imgEl && fbEl) {
        imgEl.addEventListener("error", () => {
          imgEl.classList.add("hidden");
          fbEl.classList.remove("hidden");
        });
      }

      root.querySelectorAll("[data-gch]").forEach((b) => {
        b.onclick = () => {
          this.chapterIdx = Number(b.dataset.gch);
          this.pinIdx = 0;
          this.render(root, helpers);
        };
      });
      root.querySelectorAll("[data-gpin]").forEach((el) => {
        el.onclick = () => {
          this.pinIdx = Number(el.dataset.gpin);
          this.render(root, helpers);
        };
        el.onkeydown = (ev) => {
          if (ev.key === "Enter" || ev.key === " ") {
            ev.preventDefault();
            this.pinIdx = Number(el.dataset.gpin);
            this.render(root, helpers);
          }
        };
      });
      const prev = root.querySelector("#btnGuidePrev");
      if (prev) prev.onclick = () => {
        this.pinIdx = (this.pinIdx - 1 + ch.pins.length) % ch.pins.length;
        this.render(root, helpers);
      };
      const searchInp = root.querySelector("#guideSearchInput");
      if (searchInp) {
        const applyGuideFilter = (qRaw) => {
          const q = String(qRaw || "").trim().toLowerCase();
          this.searchQuery = qRaw || "";
          root.querySelectorAll(".guide-step-card").forEach((card) => {
            const match = !q || (card.textContent || "").toLowerCase().includes(q);
            card.style.display = match ? "" : "none";
          });
          if (q) {
            const matchedChIdx = CHAPTERS.findIndex((c) =>
              t(c.titleKey, c.titleFallback).toLowerCase().includes(q) ||
              c.pins.some((p) => (t(p.tKey, p.tFallback) + " " + t(p.dKey, p.dFallback)).toLowerCase().includes(q))
            );
            if (matchedChIdx >= 0 && matchedChIdx !== this.chapterIdx) {
              this.chapterIdx = matchedChIdx;
              this.pinIdx = 0;
              this.render(root, helpers);
              const reInp = root.querySelector("#guideSearchInput");
              if (reInp) { reInp.focus(); reInp.setSelectionRange(reInp.value.length, reInp.value.length); }
            }
          }
        };
        if (this.searchQuery) applyGuideFilter(this.searchQuery);
        searchInp.addEventListener("input", (ev) => applyGuideFilter(ev.target.value));
      }
      const next = root.querySelector("#btnGuideNext");
      if (next) next.onclick = () => {
        this.pinIdx = (this.pinIdx + 1) % ch.pins.length;
        this.render(root, helpers);
      };
      const jump = root.querySelector("#btnGuideJump");
      if (jump) jump.onclick = () => {
        if (typeof helpers.jump === "function") {
          helpers.jump(ch.jumpAction);
        }
      };
    },

    step(delta, root, helpers) {
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      this.pinIdx = (this.pinIdx + delta + ch.pins.length) % ch.pins.length;
      if (root) this.render(root, helpers);
    }
  };

  window.STORM_GUIDE = Guide;
})();
