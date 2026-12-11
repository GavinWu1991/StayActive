const RELEASES_LATEST_URL = "https://github.com/GavinWu1991/StayActive/releases/latest";
const RELEASES_API_URL = "https://api.github.com/repos/GavinWu1991/StayActive/releases/latest";

const I18N = {
  en: {
    "nav.features": "Features",
    "nav.install": "Quick Start",
    "nav.download": "Download",
    "hero.badge": "macOS Menu Bar Utility · Open Source",
    "hero.title": "Stay available, without fighting your mouse.",
    "hero.subtitle":
      "StayActive keeps your Mac awake and collaboration apps active—and automatically pauses the moment you touch your mouse or keyboard.",
    "hero.downloadCta": "Download for macOS",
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
    "install.title": "Quick Start",
    "install.subtitle": "Up and running on macOS in three steps.",
    "install.step1.title": "Download the Release",
    "install.step1.desc":
      "Grab the latest macOS .dmg or .app from GitHub Releases and drag StayActive into Applications.",
    "install.step2.title": "Right-Click → Open",
    "install.step2.desc":
      "On first launch, right-click StayActive.app → Open to bypass macOS Gatekeeper for unsigned builds.",
    "install.step3.title": "Grant Accessibility",
    "install.step3.desc":
      "Enable StayActive in System Settings → Privacy & Security → Accessibility, then toggle it from the menu bar or press ⌘⇧S.",
    "footer.source": "Source Code",
    "footer.releases": "Releases",
    "footer.issues": "Report Issue",
  },
  zh: {
    "nav.features": "功能特性",
    "nav.install": "快速开始",
    "nav.download": "下载",
    "hero.badge": "macOS 菜单栏工具 · 开源免费",
    "hero.title": "保持在线，绝不抢占你的鼠标。",
    "hero.subtitle":
      "StayActive 让你的 Mac 保持唤醒并维持协作软件在线状态——并在你操作鼠标或键盘时自动智能暂停。",
    "hero.downloadCta": "下载 macOS 版",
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
    "install.title": "快速开始",
    "install.subtitle": "三步即可在 macOS 上使用。",
    "install.step1.title": "下载安装包",
    "install.step1.desc":
      "前往 GitHub Releases 下载最新 macOS .dmg 或 .app，并将 StayActive 拖入“应用程序”。",
    "install.step2.title": "右键 → 打开",
    "install.step2.desc":
      "首次启动请右键点击 StayActive.app → 打开，以通过 macOS Gatekeeper 安全提示。",
    "install.step3.title": "授予辅助功能权限",
    "install.step3.desc":
      "在系统设置 → 隐私与安全性 → 辅助功能中勾选 StayActive，随后即可通过菜单栏或 ⌘⇧S 控制。",
    "footer.source": "源代码",
    "footer.releases": "版本发布",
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
}

async function resolveLatestRelease() {
  try {
    const res = await fetch(RELEASES_API_URL, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) return;
    const data = await res.json();
    const tag = data.tag_name;
    const dmgAsset = Array.isArray(data.assets)
      ? data.assets.find((a) => typeof a.name === "string" && a.name.endsWith(".dmg"))
      : null;
    const downloadUrl = dmgAsset ? dmgAsset.browser_download_url : data.html_url || RELEASES_LATEST_URL;

    document.querySelectorAll(".js-download-link").forEach((link) => {
      link.href = downloadUrl;
    });
    if (tag) {
      document.querySelectorAll(".js-version-badge").forEach((badge) => {
        badge.textContent = tag;
      });
    }
  } catch {
    // Fallback to RELEASES_LATEST_URL already set in HTML.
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
  resolveLatestRelease();
});
