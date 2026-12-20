const REPO_URL = "https://github.com/GavinWu1991/StayActive";
const RELEASES_LATEST_URL = `${REPO_URL}/releases/latest`;
const RELEASES_LIST_URL = `${REPO_URL}/releases`;
const RELEASES_API_URL = "https://api.github.com/repos/GavinWu1991/StayActive/releases?per_page=10";

const FALLBACK_RELEASES = [
  {
    tag_name: "v0.1.0",
    name: "StayActive v0.1.0",
    published_at: "2026-09-22T00:00:00Z",
    prerelease: false,
    html_url: `${REPO_URL}/releases/tag/v0.1.0`,
    body: "## StayActive v0.1.0\n\nmacOS MVP build for public trial.\n\n### Highlights\n- Menu bar utility with one-click Stay Active toggle\n- Auto-stop timer presets (10m–3h) and custom end time\n- Optional macOS sleep prevention (wake assertion)\n- English & Simplified Chinese UI",
    assets: [],
  },
];

const I18N = {
  en: {
    "nav.introduction": "Introduction",
    "nav.guidance": "Guidance",
    "nav.releases": "Release Notes",
    "nav.download": "Download",
    "hero.badge": "macOS Menu Bar Utility · Open Source",
    "hero.title": "Stay available, without fighting your mouse.",
    "hero.subtitle":
      "StayActive keeps your Mac awake and collaboration apps active—and automatically pauses the moment you touch your mouse or keyboard.",
    "hero.downloadCta": "Download for macOS",
    "hero.guidanceCta": "Setup Guidance",
    "hero.githubCta": "View on GitHub",
    "hero.meta": "100% local · No Dock clutter · English & 中文",
    "preview.label": "Menu Bar States",
    "preview.off": "Off",
    "preview.active": "Active",
    "preview.paused": "Smart Pause",
    "preview.toggleOn": "✓ Stay Active",
    "preview.toggleOff": "Stay Active",
    "preview.pausedRow": "Paused (user active)",
    "preview.timerRow": "29:45 remaining",
    "preview.timer": "Timer",
    "preview.settings": "Settings...",
    "preview.quit": "Quit",
    "features.title": "Built to stay out of your way",
    "features.subtitle": "Thoughtful defaults and native macOS polish for everyday focus.",
    "features.smartPause.title": "Smart Pause",
    "features.smartPause.desc":
      "Enabled by default. Detects real mouse & keyboard activity, pauses simulation while you work, and resumes after your chosen idle delay.",
    "features.shortcut.title": "Global Shortcut",
    "features.shortcut.desc":
      "Toggle Stay Active from any app with ⌘⇧S, or record your own custom shortcut in Settings.",
    "features.timer.title": "Auto-Stop Timer",
    "features.timer.desc":
      "Pick a 10m–3h preset or set an exact stop time. Watch the live countdown right in the menu bar without closing the menu.",
    "features.tray.title": "Three-State Icon & Dock-Free",
    "features.tray.desc":
      "Glanceable corner badges show Off, Active (▶), and Smart Paused (||). Automatically hides from the Dock when minimized or closed.",
    "features.privacy.title": "Sleep Guard & 100% Local",
    "features.privacy.desc":
      "Optionally holds a macOS wake assertion while running. All activity simulation stays strictly on your Mac—zero network telemetry.",
    "features.nativeUi.title": "Frosted Glass UI",
    "features.nativeUi.desc":
      "Adaptive Light & Dark mode Preferences with Reduce Transparency support and full English & Simplified Chinese localization.",
    "download.title": "Download StayActive",
    "download.subtitle": "Get the latest macOS package directly from GitHub Releases.",
    "download.platform": "macOS 12+ · Apple Silicon & Intel",
    "download.trust.local": "100% Local",
    "download.trust.telemetry": "Zero Telemetry",
    "download.trust.openSource": "Open Source",
    "download.primaryCta": "Download Latest Package",
    "download.allReleases": "All Releases",
    "download.assetsLabel": "Available Packages",
    "download.loadingAssets": "Loading release packages...",
    "download.noAssets": "Open GitHub Releases to download available macOS assets.",
    "download.unsignedNotice": "Builds are not signed by the Mac App Store. Follow the",
    "download.unsignedLink": "first-launch guidance",
    "download.unsignedSuffix": "below to open StayActive and grant Accessibility permission.",
    "guidance.title": "Installation & Guidance",
    "guidance.subtitle": "Up and running on macOS in three steps, plus everyday tips.",
    "install.step1.title": "Download & Install",
    "install.step1.desc":
      "Download the latest macOS .dmg (or .app) above and drag StayActive.app into your Applications folder.",
    "install.step2.title": "Right-Click → Open",
    "install.step2.desc":
      "On first launch, do not double-click. In Finder, right-click StayActive.app → Open → Open to pass macOS Gatekeeper.",
    "install.step3.title": "Grant Accessibility",
    "install.step3.desc":
      "Open System Settings → Privacy & Security → Accessibility and enable StayActive, then toggle it from the menu bar or press ⌘⇧S.",
    "guidance.daily.title": "Menu Bar & Shortcuts",
    "guidance.daily.desc":
      "Click the sun icon in the menu bar or press ⌘⇧S anywhere to toggle Stay Active. Use Timer for 10m–3h presets or a custom stop time; clicking the countdown cancels only the timer while keeping Stay Active running.",
    "guidance.gatekeeper.title": "If macOS Still Blocks Launch",
    "guidance.gatekeeper.desc":
      'Open System Settings → Privacy & Security and click "Open Anyway" near the bottom, or clear the quarantine attribute in Terminal:',
    "guidance.upgrade.title": "Upgrading to a New Version",
    "guidance.upgrade.desc":
      "Quit StayActive before replacing the app in Applications. If simulation stops responding after an upgrade, toggle StayActive off and back on under System Settings → Privacy & Security → Accessibility.",
    "releases.title": "Release Notes",
    "releases.subtitle": "Version history, highlights, and direct package downloads.",
    "releases.loading": "Loading release notes...",
    "releases.latestBadge": "Latest",
    "releases.prereleaseBadge": "Pre-release",
    "releases.viewOnGithub": "View on GitHub",
    "releases.noNotes": "No release notes provided for this version.",
    "footer.source": "Source Code",
    "footer.issues": "Report Issue",
  },
  zh: {
    "nav.introduction": "产品介绍",
    "nav.guidance": "使用指南",
    "nav.releases": "更新日志",
    "nav.download": "下载",
    "hero.badge": "macOS 菜单栏工具 · 开源免费",
    "hero.title": "保持在线，绝不抢占你的鼠标。",
    "hero.subtitle":
      "StayActive 让你的 Mac 保持唤醒并维持协作软件在线状态——并在你操作鼠标或键盘时自动智能暂停。",
    "hero.downloadCta": "下载 macOS 版",
    "hero.guidanceCta": "安装指南",
    "hero.githubCta": "GitHub 仓库",
    "hero.meta": "纯本地运行 · 不占 Dock 栏 · 支持中英文",
    "preview.label": "菜单栏三态预览",
    "preview.off": "未启用",
    "preview.active": "运行中",
    "preview.paused": "智能暂停",
    "preview.toggleOn": "✓ 保持活跃",
    "preview.toggleOff": "保持活跃",
    "preview.pausedRow": "已暂停（用户操作中）",
    "preview.timerRow": "29:45 剩余",
    "preview.timer": "定时器",
    "preview.settings": "设置…",
    "preview.quit": "退出",
    "features.title": "静默守护，恰到好处",
    "features.subtitle": "贴心的默认配置与原生 macOS 磨砂质感。",
    "features.smartPause.title": "智能暂停",
    "features.smartPause.desc":
      "默认开启。实时感知人工鼠标与键盘操作并自动暂停模拟，待你停止操作达到设定时长后自动恢复。",
    "features.shortcut.title": "全局快捷键",
    "features.shortcut.desc":
      "在任意应用中按下 ⌘⇧S 一键开启或关闭，也支持在设置中自定义或清除快捷键。",
    "features.timer.title": "自动停止定时器",
    "features.timer.desc":
      "支持 10 分钟至 3 小时预设或自定义停止时间，菜单栏实时刷新倒计时且不收起菜单。",
    "features.tray.title": "三态角标与无 Dock 常驻",
    "features.tray.desc":
      "右下角角标清晰区分未启用、运行中（▶）与智能暂停（||）；最小化或关闭窗口后自动从 Dock 隐藏。",
    "features.privacy.title": "防休眠与纯本地隐私",
    "features.privacy.desc":
      "可选保持系统唤醒断言。所有模拟活动仅在本地执行，无任何网络上报。",
    "features.nativeUi.title": "毛玻璃原生界面",
    "features.nativeUi.desc":
      "自动适配浅色 / 深色模式与“减少透明度”无障碍设置，完整支持英文与简体中文。",
    "download.title": "下载 StayActive",
    "download.subtitle": "直接从 GitHub Releases 获取最新 macOS 安装包。",
    "download.platform": "macOS 12+ · Apple Silicon 与 Intel",
    "download.trust.local": "纯本地运行",
    "download.trust.telemetry": "零遥测上报",
    "download.trust.openSource": "开源免费",
    "download.primaryCta": "下载最新安装包",
    "download.allReleases": "全部版本",
    "download.assetsLabel": "可下载文件",
    "download.loadingAssets": "正在加载安装包列表...",
    "download.noAssets": "请前往 GitHub Releases 页面下载可用安装包。",
    "download.unsignedNotice": "当前安装包未上架 Mac App Store，请按下方",
    "download.unsignedLink": "首次运行指南",
    "download.unsignedSuffix": "打开应用并授予辅助功能权限。",
    "guidance.title": "安装与使用指南",
    "guidance.subtitle": "三步完成 macOS 安装授权，以及日常使用技巧。",
    "install.step1.title": "下载并安装",
    "install.step1.desc":
      "在上方下载最新 macOS .dmg（或 .app），并将 StayActive.app 拖入“应用程序”文件夹。",
    "install.step2.title": "右键 → 打开",
    "install.step2.desc":
      "首次启动请勿直接双击。请在 Finder 中右键 StayActive.app → 打开 → 确认打开以通过 Gatekeeper 检查。",
    "install.step3.title": "授予辅助功能权限",
    "install.step3.desc":
      "在系统设置 → 隐私与安全性 → 辅助功能中勾选 StayActive，随后即可通过菜单栏或 ⌘⇧S 控制。",
    "guidance.daily.title": "菜单栏与快捷键",
    "guidance.daily.desc":
      "点击菜单栏太阳图标或在任意应用中按下 ⌘⇧S 即可切换开关。定时器支持 10 分钟至 3 小时预设及自定义结束时间；点击倒计时仅取消定时，不会关闭“保持活跃”。",
    "guidance.gatekeeper.title": "若系统仍拦截启动",
    "guidance.gatekeeper.desc":
      "请打开系统设置 → 隐私与安全性，点击底部的“仍要打开”，或在终端执行以下命令移除隔离属性：",
    "guidance.upgrade.title": "升级新版本",
    "guidance.upgrade.desc":
      "替换“应用程序”中的旧版本前请先退出 StayActive。若升级后模拟未生效，请在系统设置 → 隐私与安全性 → 辅助功能中重新开关一次 StayActive。",
    "releases.title": "更新日志",
    "releases.subtitle": "版本历史、核心改动与安装包直链下载。",
    "releases.loading": "正在加载更新日志...",
    "releases.latestBadge": "最新版",
    "releases.prereleaseBadge": "预览版",
    "releases.viewOnGithub": "在 GitHub 查看",
    "releases.noNotes": "该版本暂未提供更新说明。",
    "footer.source": "源代码",
    "footer.issues": "反馈问题",
  },
};

function buildTraySvg(state) {
  const opacity = state === "off" ? "0.52" : "1";
  const maskAttr = state === "off" ? "" : ' mask="url(#badge-knockout)"';
  let badge = "";
  if (state === "active") {
    badge = '<polygon points="20.2,19.6 20.2,24.8 24.9,22.2" fill="currentColor" />';
  } else if (state === "paused") {
    badge =
      '<line x1="20.8" y1="19.8" x2="20.8" y2="24.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />' +
      '<line x1="23.6" y1="19.8" x2="23.6" y2="24.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />';
  }

  return `
    <svg width="18" height="18" viewBox="0 0 28 28" fill="none" style="opacity:${opacity}">
      <defs>
        <mask id="badge-knockout">
          <rect width="28" height="28" fill="white" />
          <circle cx="22.2" cy="22.2" r="4.2" fill="black" />
        </mask>
      </defs>
      <rect x="4.5" y="4.5" width="19" height="19" rx="4.8" stroke="currentColor" stroke-width="1.45"${maskAttr} />
      <circle cx="14" cy="14" r="2.75" stroke="currentColor" stroke-width="1.35" />
      <path d="M14 7.75V9.35M14 18.65V20.25M7.75 14H9.35M18.65 14H20.25M9.58 9.58L10.71 10.71M17.29 17.29L18.42 18.42M18.42 9.58L17.29 10.71M10.71 17.29L9.58 18.42" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
      ${badge}
    </svg>
  `;
}

let currentLang = "en";
let currentPreviewState = "active";
let loadedReleases = FALLBACK_RELEASES;

function escapeHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function formatInlineMarkdown(escapedLine) {
  return escapedLine
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
    .replace(
      /\[([^\]]+)\]\((https:\/\/[^)\s]+)\)/g,
      '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>'
    )
    .replace(
      /(^|[\s(])(https:\/\/[^\s)<]+)/g,
      '$1<a href="$2" target="_blank" rel="noopener noreferrer">$2</a>'
    );
}

function renderMarkdown(md) {
  const dict = I18N[currentLang];
  if (!md || !String(md).trim()) {
    return `<p>${escapeHtml(dict["releases.noNotes"])}</p>`;
  }

  const lines = String(md).replace(/\r\n/g, "\n").split("\n");
  const html = [];
  let inList = false;

  const closeList = () => {
    if (inList) {
      html.push("</ul>");
      inList = false;
    }
  };

  for (const rawLine of lines) {
    const trimmed = rawLine.trim();
    if (!trimmed) {
      closeList();
      continue;
    }

    if (trimmed.startsWith("### ")) {
      closeList();
      html.push(`<h4>${formatInlineMarkdown(escapeHtml(trimmed.slice(4)))}</h4>`);
    } else if (trimmed.startsWith("## ")) {
      closeList();
      html.push(`<h3>${formatInlineMarkdown(escapeHtml(trimmed.slice(3)))}</h3>`);
    } else if (trimmed.startsWith("# ")) {
      closeList();
      html.push(`<h3>${formatInlineMarkdown(escapeHtml(trimmed.slice(2)))}</h3>`);
    } else if (/^[-*]\s+/.test(trimmed)) {
      if (!inList) {
        html.push("<ul>");
        inList = true;
      }
      const itemText = trimmed.replace(/^[-*]\s+/, "");
      html.push(`<li>${formatInlineMarkdown(escapeHtml(itemText))}</li>`);
    } else {
      closeList();
      html.push(`<p>${formatInlineMarkdown(escapeHtml(trimmed))}</p>`);
    }
  }

  closeList();
  return html.join("");
}

function formatDate(isoString) {
  if (!isoString) return "";
  const date = new Date(isoString);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleDateString(currentLang === "zh" ? "zh-CN" : "en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function formatBytes(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return "";
  const mb = bytes / (1024 * 1024);
  if (mb >= 1) return `${mb.toFixed(1)} MB`;
  const kb = bytes / 1024;
  return `${Math.round(kb)} KB`;
}

function normalizeRelease(raw) {
  const assets = Array.isArray(raw.assets)
    ? raw.assets
        .map((a) => ({
          name: a.name || "",
          size: Number(a.size) || 0,
          download_url: a.download_url || a.browser_download_url || "",
        }))
        .filter((a) => a.name && a.download_url)
    : [];

  return {
    tag_name: raw.tag_name || "",
    name: raw.name || raw.tag_name || "StayActive",
    published_at: raw.published_at || "",
    prerelease: Boolean(raw.prerelease),
    html_url: raw.html_url || RELEASES_LIST_URL,
    body: raw.body || "",
    assets,
  };
}

function pickPrimaryAsset(assets) {
  if (!Array.isArray(assets) || assets.length === 0) return null;
  return (
    assets.find((a) => a.name.endsWith(".dmg")) ||
    assets.find((a) => a.name.endsWith(".app.tar.gz")) ||
    assets.find((a) => a.name.endsWith(".zip")) ||
    assets[0]
  );
}

function renderAssetLinks(assets) {
  return assets
    .map((asset) => {
      const sizeStr = formatBytes(asset.size);
      const sizeHtml = sizeStr ? `<span class="asset-size">${escapeHtml(sizeStr)}</span>` : "";
      return `
        <a
          class="asset-link"
          href="${escapeHtml(asset.download_url)}"
          target="_blank"
          rel="noopener noreferrer"
        >
          <span>↓ ${escapeHtml(asset.name)}</span>
          ${sizeHtml}
        </a>
      `;
    })
    .join("");
}

function renderReleasesSection() {
  const dict = I18N[currentLang];
  const releases = loadedReleases.length > 0 ? loadedReleases : FALLBACK_RELEASES;
  const latest = releases[0];

  const primaryAsset = pickPrimaryAsset(latest.assets);
  const primaryUrl = primaryAsset ? primaryAsset.download_url : latest.html_url || RELEASES_LATEST_URL;

  document.querySelectorAll(".js-download-link").forEach((link) => {
    link.href = primaryUrl;
  });

  if (latest.tag_name) {
    document.querySelectorAll(".js-version-badge").forEach((badge) => {
      badge.textContent = latest.tag_name;
    });
  }

  const dateEl = document.getElementById("download-release-date");
  if (dateEl) {
    dateEl.textContent = formatDate(latest.published_at) || "macOS";
  }

  const downloadAssetsEl = document.getElementById("download-assets");
  if (downloadAssetsEl) {
    if (latest.assets.length > 0) {
      downloadAssetsEl.innerHTML = renderAssetLinks(latest.assets);
    } else {
      downloadAssetsEl.innerHTML = `
        <a
          class="asset-link"
          href="${escapeHtml(latest.html_url || RELEASES_LATEST_URL)}"
          target="_blank"
          rel="noopener noreferrer"
        >
          <span>${escapeHtml(dict["download.noAssets"])}</span>
        </a>
      `;
    }
  }

  const listEl = document.getElementById("releases-list");
  if (listEl) {
    listEl.innerHTML = releases
      .map((rel, index) => {
        const badgeLabel = rel.prerelease
          ? dict["releases.prereleaseBadge"]
          : index === 0
            ? dict["releases.latestBadge"]
            : "";
        const badgeClass = rel.prerelease ? "release-badge release-badge-pre" : "release-badge";
        const badgeHtml = badgeLabel ? `<span class="${badgeClass}">${escapeHtml(badgeLabel)}</span>` : "";
        const dateStr = formatDate(rel.published_at);
        const assetsHtml =
          rel.assets.length > 0
            ? `<div class="release-assets">${renderAssetLinks(rel.assets)}</div>`
            : "";

        return `
          <article class="release-card">
            <div class="release-header">
              <div class="release-title-group">
                <h3 class="release-title">${escapeHtml(rel.name)}</h3>
                ${rel.tag_name ? `<span class="release-badge">${escapeHtml(rel.tag_name)}</span>` : ""}
                ${badgeHtml}
              </div>
              <div class="release-title-group">
                ${dateStr ? `<span class="release-date">${escapeHtml(dateStr)}</span>` : ""}
                <a
                  class="btn btn-glass btn-sm"
                  href="${escapeHtml(rel.html_url)}"
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  ${escapeHtml(dict["releases.viewOnGithub"])}
                </a>
              </div>
            </div>
            <div class="release-body">${renderMarkdown(rel.body)}</div>
            ${assetsHtml}
          </article>
        `;
      })
      .join("");
  }
}

function renderPreview() {
  const dict = I18N[currentLang];
  const iconEl = document.getElementById("preview-tray-icon");
  const toggleEl = document.getElementById("preview-menu-toggle");
  const pausedEl = document.getElementById("preview-menu-paused");
  const timerEl = document.getElementById("preview-menu-timer");

  if (iconEl) iconEl.innerHTML = buildTraySvg(currentPreviewState);
  if (toggleEl) {
    toggleEl.textContent =
      currentPreviewState === "off" ? dict["preview.toggleOff"] : dict["preview.toggleOn"];
  }
  if (pausedEl) {
    pausedEl.style.display = currentPreviewState === "paused" ? "flex" : "none";
  }
  if (timerEl) {
    timerEl.style.display = currentPreviewState === "off" ? "none" : "flex";
  }

  document.querySelectorAll(".state-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.state === currentPreviewState);
  });
}

function applyLanguage(lang) {
  currentLang = lang === "zh" ? "zh" : "en";
  localStorage.setItem("stayactive-lang", currentLang);
  document.documentElement.lang = currentLang === "zh" ? "zh-CN" : "en";

  const dict = I18N[currentLang];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key && dict[key]) {
      el.textContent = dict[key];
    }
  });

  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });

  renderPreview();
  renderReleasesSection();
}

async function resolveReleases() {
  try {
    const localRes = await fetch("./releases.json", { cache: "no-store" });
    if (localRes.ok) {
      const localData = await localRes.json();
      if (Array.isArray(localData.releases) && localData.releases.length > 0) {
        loadedReleases = localData.releases.map(normalizeRelease);
        renderReleasesSection();
        if (loadedReleases[0].assets.length > 0) {
          return;
        }
      }
    }
  } catch {
    // Fall back to GitHub API below.
  }

  try {
    const apiRes = await fetch(RELEASES_API_URL, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!apiRes.ok) return;
    const apiData = await apiRes.json();
    if (Array.isArray(apiData) && apiData.length > 0) {
      const published = apiData.filter((r) => !r.draft).map(normalizeRelease);
      if (published.length > 0) {
        loadedReleases = published;
        renderReleasesSection();
      }
    }
  } catch {
    // Keep manifest or built-in fallback release data.
  }
}

document.addEventListener("DOMContentLoaded", () => {
  const saved = localStorage.getItem("stayactive-lang");
  const initialLang =
    saved === "zh" || saved === "en"
      ? saved
      : navigator.language.toLowerCase().startsWith("zh")
        ? "zh"
        : "en";

  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => applyLanguage(btn.dataset.lang));
  });

  document.querySelectorAll(".state-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      currentPreviewState = btn.dataset.state || "active";
      renderPreview();
    });
  });

  applyLanguage(initialLang);
  resolveReleases();
});
