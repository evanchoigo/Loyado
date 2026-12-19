const COPY = {
  en: {
    "nav.routing": "Routing",
    "nav.capabilities": "Capabilities",
    "nav.agents": "AI Agents",
    "nav.install": "Install",
    "hero.title": "A quiet home for your local web apps.",
    "hero.subtitle":
      "Manage every local Node.js project in one macOS app and open them at clean *.localhost names without editing hosts or tracking ports.",
    "hero.cta": "Get Loyado for macOS",
    "stage.tabDemo": "Interactive Demo",
    "stage.tabLight": "Light Mode",
    "stage.tabDark": "Dark Mode",
    "stage.tabTray": "Menu Bar",
    "stage.tabAgent": "AI Agents",
    "stage.captionDemo":
      "Switch projects, launch services with streaming ANSI logs, and connect AI coding agents in one click.",
    "stage.demoStep0":
      "Inspect running local apps, clean *.localhost URLs, and live ANSI logs in one workspace.",
    "stage.demoStep1":
      "Select any stopped project to review its detected framework, script, and auto-port setting.",
    "stage.demoStep2":
      "Start services in one click with automatic port allocation and real-time log streaming.",
    "stage.demoStep3":
      "Install Loyado's MCP Server & Agent Skill into Antigravity, Cursor, Claude Code, and Codex in one click.",
    "stage.demoStep4":
      "Switch seamlessly to native macOS dark appearance for late-night development.",
    "stage.play": "Play demo",
    "stage.pause": "Pause demo",
    "stage.captionLight":
      "Clean daylight workspace with live Vite logs, quick actions, and instant port visibility.",
    "stage.captionDark":
      "Automatic dark appearance synced with macOS for comfortable late-night sessions.",
    "stage.captionTray":
      "Compact menu bar popover to toggle services or open running apps without leaving your editor.",
    "stage.captionAgent":
      "One-click MCP Server and Agent Skill setup for Antigravity, Cursor, Claude Code, and Codex.",
    "routing.title": "Remember app names, never port numbers.",
    "routing.desc":
      "Loyado blends Localhost and Yado (宿, Japanese for host). Every project gets a clean .localhost name while ports stay managed automatically.",
    "routing.tryLabel": "Try naming a local app",
    "routing.p1Title": "Zero /etc/hosts editing",
    "routing.p1Desc":
      "Uses RFC 6761 native *.localhost resolution across Chrome, Safari, Firefox, and Arc with full SPA and WebSocket HMR compatibility.",
    "routing.p2Title": "Optional port-free access",
    "routing.p2Desc":
      "Enable one-click macOS pf port 80 forwarding once so Loyado runs unprivileged while serving every app without port suffixes.",
    "routing.p3Title": "Automatic port discovery",
    "routing.p3Desc":
      "Allocates free ports, passes framework flags automatically, and tracks the real listening port even when a project overrides it.",
    "cap.title": "Built for fast, calm daily development.",
    "cap.desc":
      "Lightweight Rust runtime with everything required to keep local projects organized and predictable.",
    "cap.c1Title": "Unified process lifecycle",
    "cap.c1Desc":
      "Start, stop, and restart Node.js projects from one place. Stopping or quitting cleans up entire Unix process groups with no orphaned servers left behind.",
    "cap.c2Title": "Instant Node.js project detection",
    "cap.c2Desc":
      "Reads package.json scripts, frameworks, and lockfiles for pnpm, bun, yarn, and npm while inheriting your login shell and nvm versions.",
    "cap.c3Title": "Real-time logs and quick actions",
    "cap.c3Desc":
      "Inspect searchable ANSI-colored terminal logs per app and jump directly to your browser, code editor, terminal, or Finder.",
    "cap.c4Title": "Built-in multi-language support",
    "cap.c4Desc":
      "Ships with 8 languages including English, Simplified and Traditional Chinese, Japanese, Korean, Spanish, French, and German.",
    "agents.title": "Zero-config control from your AI Agent.",
    "agents.desc":
      "Loyado embeds a native stdio MCP Server, JSON CLI, and Agent Skill inside its single binary so agents can register, launch, and debug apps automatically.",
    "agents.tabPrompts": "Example Prompts",
    "agents.prompt1": "\"Add this project to Loyado and start it.\"",
    "agents.prompt2": "\"Host this app at admin.localhost in Loyado.\"",
    "agents.prompt3": "\"Check the recent error logs for api in Loyado.\"",
    "install.title": "Build and run in two minutes.",
    "install.desc":
      "Open source under the MIT License. Requires macOS, Node.js 20+, pnpm, and the Rust toolchain.",
    "install.s1": "Clone the repository and install frontend dependencies with pnpm.",
    "install.s2": "Build the native macOS bundle and drag Loyado.app into Applications.",
    "install.s3":
      "Optionally enable port 80 forwarding and one-click AI Agent setup in Preferences.",
    "install.cta": "Explore on GitHub",
    "common.copy": "Copy",
    "common.copied": "Copied",
    "footer.copy": "Loyado. Open source under the MIT License.",
  },
  zh: {
    "nav.routing": "自动路由",
    "nav.capabilities": "核心能力",
    "nav.agents": "AI Agent 联动",
    "nav.install": "快速开始",
    "hero.title": "本地 Web 应用安静停靠的小宿。",
    "hero.subtitle":
      "在 macOS 上集中管理所有本地 Node.js 项目，通过简洁的 *.localhost 域名直接访问，告别修改 hosts 与记忆端口号。",
    "hero.cta": "获取 macOS 版 Loyado",
    "stage.tabDemo": "交互演示",
    "stage.tabLight": "浅色工作台",
    "stage.tabDark": "深色外观",
    "stage.tabTray": "菜单栏",
    "stage.tabAgent": "AI Agent 联动",
    "stage.captionDemo":
      "自由切换项目、一键启停并查看实时彩色日志，同时支持一键接入 AI Agent。",
    "stage.demoStep0":
      "在同一工作台查看运行中的本地应用、简洁的 *.localhost 域名与实时彩色日志。",
    "stage.demoStep1":
      "选中已停止的项目，查看自动识别的框架、启动命令与自动端口配置。",
    "stage.demoStep2":
      "一键启动服务，自动分配空闲端口并实时流式输出终端日志。",
    "stage.demoStep3":
      "一键为 Antigravity、Cursor、Claude Code 与 Codex 写入 MCP Server 和 Agent Skill。",
    "stage.demoStep4":
      "自动适配 macOS 原生深色外观，夜间开发同样清晰舒适。",
    "stage.play": "播放演示",
    "stage.pause": "暂停演示",
    "stage.captionLight":
      "清晰的浅色工作台，支持中文与 8 种主流语言，内置实时日志与快捷入口。",
    "stage.captionDark":
      "自动跟随 macOS 深色外观，深夜开发同样清晰护眼。",
    "stage.captionTray":
      "顶部菜单栏紧凑弹出面板，无需切换窗口即可快速启停服务或打开网页。",
    "stage.captionAgent":
      "一键为 Antigravity、Cursor、Claude Code 与 Codex 写入 MCP Server 与 Agent Skill。",
    "routing.title": "只记应用名，不再记端口号。",
    "routing.desc":
      "Loyado 取自 Localhost 与日语「宿（Yado，意为 Host）」。每个项目都拥有专属的 .localhost 地址，内部端口自动管理。",
    "routing.tryLabel": "试着为你的本地应用起个名字",
    "routing.p1Title": "无需改动 /etc/hosts",
    "routing.p1Desc":
      "基于 RFC 6761 浏览器原生 *.localhost 解析，完整兼容 SPA 路由、Cookie 隔离及 Vite / Next.js WebSocket 热更新。",
    "routing.p2Title": "一键启用免端口号访问",
    "routing.p2Desc":
      "通过一次性 macOS pf 80 端口转发配置，Loyado 本体无需 root 权限即可让所有应用免端口直接访问。",
    "routing.p3Title": "智能端口分配与探测",
    "routing.p3Desc":
      "自动分配空闲端口并适配常见框架参数，即使项目配置了固定端口也能实时探测并自动绑定路由。",
    "cap.title": "轻巧克制，为日常开发而生。",
    "cap.desc":
      "基于 Tauri v2 与 Rust 构建，常驻低占用，让本地多项目管理保持简单可预期。",
    "cap.c1Title": "统一的进程生命周期管理",
    "cap.c1Desc":
      "集中启停与重启本地 Node.js 项目，停止服务或退出应用时按 Unix 进程组彻底回收子进程，杜绝孤儿进程残留。",
    "cap.c2Title": "开箱即用的 Node.js 自动识别",
    "cap.c2Desc":
      "自动读取 package.json 脚本、框架与 pnpm / bun / yarn / npm 锁文件，并继承系统 login shell 与 nvm 环境。",
    "cap.c3Title": "实时终端日志与快捷入口",
    "cap.c3Desc":
      "支持 ANSI 彩色日志、搜索过滤与自动滚动，一键在浏览器、代码编辑器、终端或 Finder 中打开项目。",
    "cap.c4Title": "内置 8 种主流语言",
    "cap.c4Desc":
      "支持自动跟随系统语言，内置简繁中文、英语、日语、韩语、西班牙语、法语与德语。",
    "agents.title": "在 AI Agent 中一句话零配置托管。",
    "agents.desc":
      "单二进制内置原生 Stdio MCP Server、JSON CLI 与 Agent Skill，Agent 只需传入项目路径即可自动添加、启动并排查日志。",
    "agents.tabPrompts": "对话示例",
    "agents.prompt1": "「把这个项目添加到 Loyado 并启动。」",
    "agents.prompt2": "「把当前项目以 admin.localhost 托管到 Loyado。」",
    "agents.prompt3": "「查看 Loyado 里 api 应用最近的报错日志。」",
    "install.title": "两分钟从源码构建运行。",
    "install.desc":
      "基于 MIT 协议开源。需要 macOS、Node.js 20+、pnpm 与 Rust 工具链。",
    "install.s1": "克隆仓库并使用 pnpm 安装前端依赖。",
    "install.s2": "打包原生 macOS 应用并将 Loyado.app 拖入「应用程序」文件夹。",
    "install.s3": "按需在「偏好设置」中一键开启 80 端口免端口路由与 AI Agent 联动。",
    "install.cta": "前往 GitHub 查看源码",
    "common.copy": "复制",
    "common.copied": "已复制",
    "footer.copy": "Loyado · 基于 MIT 协议开源。",
  },
};

const AGENT_SNIPPETS = {
  mcp: {
    title: "mcp_config.json",
    code: `{
  "mcpServers": {
    "loyado": {
      "command": "/Applications/Loyado.app/Contents/MacOS/loyado",
      "args": ["--mcp"]
    }
  }
}`,
  },
  cli: {
    title: "Terminal (JSON CLI)",
    code: `# Zero-config add and start current project
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli add /path/to/project

# List managed apps or inspect logs
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli list
"/Applications/Loyado.app/Contents/MacOS/loyado" --cli logs admin --tail 80`,
  },
};

let currentLang = navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en";
let currentView = "demo";
let currentAgentTab = "mcp";
let demoStep = 0;
let demoUserPaused = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches || false;
let demoHovered = false;
let demoTimer = null;

const DEMO_DURATIONS = [2600, 2000, 2600, 2600, 2600];

const stageFrame = document.getElementById("stageFrame");
const demoSlidesWrap = document.getElementById("demoSlides");
const demoSlideEls = Array.from(document.querySelectorAll(".demo-slide"));
const demoControls = document.getElementById("demoControls");
const demoPlayToggle = document.getElementById("demoPlayToggle");
const demoDotEls = Array.from(document.querySelectorAll(".demo-dot"));
const demoStepCounter = document.getElementById("demoStepCounter");
const stageImage = document.getElementById("stageImage");
const stageCaption = document.getElementById("stageCaption");
const slugInput = document.getElementById("slugInput");
const liveRouteUrl = document.getElementById("liveRouteUrl");
const agentCodeBox = document.getElementById("agentCodeBox");
const agentCodeTitle = document.getElementById("agentCodeTitle");
const agentCodeContent = document.getElementById("agentCodeContent");
const agentPromptList = document.getElementById("agentPromptList");
const copyAgentBtn = document.getElementById("copyAgentCode");
const copyInstallBtn = document.getElementById("copyInstallCode");
const installCodeContent = document.getElementById("installCodeContent");
const siteHeader = document.getElementById("siteHeader");

function t(key) {
  return COPY[currentLang][key] || COPY.en[key] || key;
}

function getStageAsset(view) {
  if (view === "light") {
    return currentLang === "zh"
      ? "./media/workbench-zh.png"
      : "./media/workbench-light.png";
  }
  if (view === "dark") return "./media/workbench-dark.png";
  if (view === "tray") return "./media/tray-popover.png";
  return "./media/agent-integration.png";
}

function getStageCaptionKey(view) {
  const map = {
    demo: `stage.demoStep${demoStep}`,
    light: "stage.captionLight",
    dark: "stage.captionDark",
    tray: "stage.captionTray",
    agent: "stage.captionAgent",
  };
  return map[view] || "stage.captionDemo";
}

function clearDemoTimer() {
  if (demoTimer !== null) {
    clearTimeout(demoTimer);
    demoTimer = null;
  }
}

function scheduleDemoAdvance() {
  clearDemoTimer();
  if (currentView !== "demo" || demoUserPaused || demoHovered) return;
  demoTimer = setTimeout(() => {
    demoStep = (demoStep + 1) % demoSlideEls.length;
    renderDemoSlide();
    scheduleDemoAdvance();
  }, DEMO_DURATIONS[demoStep] || 2400);
}

function renderDemoSlide() {
  demoSlideEls.forEach((img, idx) => {
    img.classList.toggle("is-active", idx === demoStep);
  });
  demoDotEls.forEach((dot, idx) => {
    const active = idx === demoStep;
    dot.classList.toggle("is-active", active);
    dot.setAttribute("aria-selected", String(active));
  });
  demoStepCounter.textContent = `${demoStep + 1} / ${demoSlideEls.length}`;

  const pauseIcon = demoPlayToggle.querySelector(".icon-pause");
  const playIcon = demoPlayToggle.querySelector(".icon-play");
  if (pauseIcon && playIcon) {
    pauseIcon.hidden = demoUserPaused;
    playIcon.hidden = !demoUserPaused;
  }
  demoPlayToggle.setAttribute("aria-pressed", String(demoUserPaused));
  demoPlayToggle.setAttribute(
    "aria-label",
    demoUserPaused ? t("stage.play") : t("stage.pause")
  );

  if (currentView === "demo") {
    stageCaption.textContent = t(getStageCaptionKey("demo"));
  }
}

function renderStage() {
  const isDemo = currentView === "demo";
  demoSlidesWrap.hidden = !isDemo;
  demoControls.hidden = !isDemo;
  stageImage.hidden = isDemo;
  stageFrame.classList.toggle("tray-mode", currentView === "tray");

  if (isDemo) {
    renderDemoSlide();
    scheduleDemoAdvance();
  } else {
    clearDemoTimer();
    stageImage.src = getStageAsset(currentView);
    stageCaption.textContent = t(getStageCaptionKey(currentView));
  }

  document.querySelectorAll("[data-view]").forEach((btn) => {
    btn.setAttribute(
      "aria-selected",
      String(btn.getAttribute("data-view") === currentView)
    );
  });
}

function renderAgentTab() {
  document.querySelectorAll("[data-agent]").forEach((btn) => {
    btn.setAttribute(
      "aria-selected",
      String(btn.getAttribute("data-agent") === currentAgentTab)
    );
  });

  if (currentAgentTab === "prompts") {
    agentCodeBox.hidden = true;
    agentPromptList.hidden = false;
  } else {
    agentCodeBox.hidden = false;
    agentPromptList.hidden = true;
    const snip = AGENT_SNIPPETS[currentAgentTab];
    agentCodeTitle.textContent = snip.title;
    agentCodeContent.textContent = snip.code;
  }
}

function applyLanguage(lang) {
  currentLang = lang === "zh" ? "zh" : "en";
  document.documentElement.lang = currentLang === "zh" ? "zh-CN" : "en";
  document.title =
    currentLang === "zh"
      ? "Loyado | 本地 Web 应用安静停靠的小宿"
      : "Loyado | Local Web App Manager for macOS";

  document.querySelectorAll("[data-lang]").forEach((btn) => {
    btn.setAttribute(
      "aria-pressed",
      String(btn.getAttribute("data-lang") === currentLang)
    );
  });

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  });

  renderStage();
}

function normalizeSlug(raw) {
  const clean = raw
    .toLowerCase()
    .replace(/[^a-z0-9-]+/g, "-")
    .replace(/-+/g, "-")
    .replace(/^-+|-+$/g, "");
  return clean || "my-app";
}

slugInput.addEventListener("input", () => {
  liveRouteUrl.textContent = `http://${normalizeSlug(slugInput.value)}.localhost`;
});

document.querySelectorAll("[data-lang]").forEach((btn) => {
  btn.addEventListener("click", () => {
    applyLanguage(btn.getAttribute("data-lang"));
  });
});

document.querySelectorAll("[data-view]").forEach((btn) => {
  btn.addEventListener("click", () => {
    currentView = btn.getAttribute("data-view");
    renderStage();
  });
});

demoPlayToggle.addEventListener("click", () => {
  demoUserPaused = !demoUserPaused;
  renderDemoSlide();
  scheduleDemoAdvance();
});

demoDotEls.forEach((dot) => {
  dot.addEventListener("click", () => {
    demoStep = Number(dot.getAttribute("data-step")) || 0;
    renderDemoSlide();
    scheduleDemoAdvance();
  });
});

stageFrame.addEventListener("mouseenter", () => {
  demoHovered = true;
  clearDemoTimer();
});

stageFrame.addEventListener("mouseleave", () => {
  demoHovered = false;
  scheduleDemoAdvance();
});

document.querySelectorAll("[data-agent]").forEach((btn) => {
  btn.addEventListener("click", () => {
    currentAgentTab = btn.getAttribute("data-agent");
    renderAgentTab();
  });
});

async function copyText(text, btn) {
  try {
    await navigator.clipboard.writeText(text);
    btn.textContent = t("common.copied");
    setTimeout(() => {
      btn.textContent = t("common.copy");
    }, 1500);
  } catch {
    // ignore
  }
}

copyAgentBtn.addEventListener("click", () => {
  copyText(agentCodeContent.textContent || "", copyAgentBtn);
});

copyInstallBtn.addEventListener("click", () => {
  copyText(installCodeContent.textContent || "", copyInstallBtn);
});

window.addEventListener(
  "scroll",
  () => {
    siteHeader.classList.toggle("scrolled", window.scrollY > 12);
  },
  { passive: true }
);

applyLanguage(currentLang);
renderAgentTab();
