export const en = {
  // Common
  "common.cancel": "Cancel",
  "common.done": "Done",
  "common.save": "Save",
  "common.saving": "Saving...",
  "common.copy": "Copy",
  "common.copied": "Copied",
  "common.loading": "Loading Loyado...",
  "common.loadFailed": "Failed to load configuration: {error}",
  "common.settingsSaved": "Settings saved",
  "common.appSaved": "Saved \"{name}\"",
  "common.appRemoved": "Removed \"{name}\"",
  "common.confirmDelete":
    "Remove \"{name}\" from Loyado? (Local project files will not be deleted)",

  // Status
  "status.running": "Running",
  "status.starting": "Starting",
  "status.stopped": "Stopped",
  "status.error": "Exited with error",

  // Sidebar
  "sidebar.addAppTitle": "Add local app (⌘N)",
  "sidebar.searchPlaceholder": "Filter apps or domains...",
  "sidebar.clearFilter": "Clear filter",
  "sidebar.noApps": "No apps added yet",
  "sidebar.noMatch": "No matching apps",
  "sidebar.startService": "Start service",
  "sidebar.stopService": "Stop service",
  "sidebar.port80Enabled": "Port-free routing active",
  "sidebar.port80Setup": "Enable port-free routing",
  "sidebar.port80EnabledTip":
    "Port 80 forwarding is active. Access *.localhost without port numbers.",
  "sidebar.port80DisabledTip":
    "Port 80 forwarding is not enabled. Currently using gateway port :{port}. Click to configure.",
  "sidebar.gatewayPort": "Gateway :{port}",
  "sidebar.agentTitle": "AI Agent Integration (MCP / Skill)",
  "sidebar.settingsTitle": "Preferences (⌘,)",

  // Empty state
  "empty.title": "Manage local web apps in one place",
  "empty.desc":
    "Pick a Node.js project folder. Loyado automatically detects package.json scripts and assigns a dedicated .localhost domain so you never hunt folders or ports again.",
  "empty.cta": "Add first app",

  // App workspace
  "workspace.openInBrowser": "Open in browser",
  "workspace.copyUrl": "Copy URL",
  "workspace.restart": "Restart",
  "workspace.stop": "Stop",
  "workspace.startService": "Start",
  "workspace.editConfig": "Edit app config",
  "workspace.deleteApp": "Remove app",
  "workspace.actionBrowser": "Browser",
  "workspace.actionEditor": "Editor",
  "workspace.actionTerminal": "Terminal",
  "workspace.actionFinder": "Finder",
  "workspace.noCommand": "No command configured",
  "workspace.fixedPort": "Fixed :{port}",
  "workspace.autoPort": "Auto port",

  // Log console
  "logs.title": "Console logs",
  "logs.linesCount": "{count} lines",
  "logs.filteredCount": "{filtered} / {total} lines",
  "logs.searchPlaceholder": "Search logs...",
  "logs.clearSearch": "Clear search",
  "logs.follow": "Follow",
  "logs.followOnTip": "Auto-scroll enabled",
  "logs.followOffTip": "Jump to bottom and follow",
  "logs.copyLogs": "Copy logs",
  "logs.clearLogs": "Clear logs",
  "logs.emptyWaiting":
    "Start \"{name}\" to stream live terminal output here",
  "logs.emptyNoMatch": "No matching log entries",

  // App form modal
  "form.editTitle": "Edit app configuration",
  "form.addTitle": "Add local web app",
  "form.projectDir": "Project directory",
  "form.chooseFolder": "Choose folder",
  "form.detectedPkg": "Detected package.json{framework} · {count} scripts",
  "form.noPkg": "No package.json detected. You can use a custom start command.",
  "form.appName": "App name",
  "form.appNamePlaceholder": "e.g. Admin Console",
  "form.subdomain": "Route name (subdomain)",
  "form.previewUrl": "Access URL: {url}",
  "form.startMethod": "Start method",
  "form.custom": "Custom",
  "form.customCmdPlaceholder": "e.g. node server.js or npx vite",
  "form.scriptBody": "Script: {command}",
  "form.portStrategy": "Internal port strategy",
  "form.portAuto": "Smart auto",
  "form.portFixed": "Fixed port",
  "form.portAutoHint":
    "Allocates a free port, injects PORT (and --port for Vite), and dynamically detects the real listening port.",
  "form.portFixedHint":
    "Injects and routes directly to this port (make sure your app listens on the same port).",
  "form.advancedToggle": "Extra arguments & environment variables (optional)",
  "form.extraArgs": "Extra CLI arguments",
  "form.envVars": "Environment variables (one KEY=VALUE per line)",
  "form.saveChanges": "Save changes",
  "form.addApp": "Add app",
  "form.errNoDir": "Please select a project directory",
  "form.errNoName": "Please enter an app name",
  "form.errNoSlug": "Please enter a valid route name",
  "form.errNoCustomCmd": "Please enter a custom start command",
  "form.errBadPort": "Fixed port must be between 1024 and 65535",

  // Settings modal
  "settings.title": "Preferences",
  "settings.tabGeneral": "General & Routing",
  "settings.tabAgent": "AI Agent Integration",
  "settings.port80Title": "Port-free routing (Port 80 forwarding)",
  "settings.port80Desc":
    "Uses macOS native pf firewall to forward local port 80 to Loyado gateway (:{port}), enabling direct http://<app>.localhost access even after reboot.",
  "settings.port80Checking": "Checking status...",
  "settings.port80Active": "Active · 127.0.0.1:80 → :{port}",
  "settings.port80Inactive": "Not enabled (gateway port required)",
  "settings.port80Uninstall": "Uninstall rules",
  "settings.port80Reconfigure": "Reconfigure",
  "settings.port80Enable": "Enable port-free routing",
  "settings.port80ViewScript": "View pf setup script",
  "settings.port80EnabledNotice":
    "Port 80 forwarding is now active. You can visit http://<app>.localhost directly.",
  "settings.port80WrittenNotice":
    "pf rules written. Make sure Loyado proxy is running.",
  "settings.port80DisabledNotice": "Removed macOS pf port 80 forwarding rules.",
  "settings.appearance": "Appearance",
  "settings.appearanceDesc": "Match macOS appearance or choose light/dark mode",
  "settings.themeSystem": "System",
  "settings.themeLight": "Light",
  "settings.themeDark": "Dark",
  "settings.language": "Language",
  "settings.languageDesc": "Choose display language or follow system locale",
  "settings.languageAuto": "Follow system",
  "settings.autostart": "Launch at login",
  "settings.autostartDesc":
    "Automatically start Loyado in the menu bar when you sign in to macOS",
  "settings.autostartError": "Failed to update launch at login: {error}",
  "settings.defaultEditor": "Default code editor",
  "settings.autoEditor": "Auto-detect installed editor",
  "settings.notInstalled": " (not installed)",
  "settings.defaultTerminal": "Default terminal",
  "settings.proxyPort": "Internal gateway port",
  "settings.proxyPortDesc":
    "Restart Loyado after changing (reconfigure port 80 forwarding if enabled)",
  "settings.errBadProxyPort": "Gateway port must be between 1024 and 65535",
  "settings.saveSettings": "Save settings",

  // Agent integration
  "agent.title": "Zero-config AI Agent integration (MCP Server + Skill)",
  "agent.desc":
    "After one-click setup, ask your AI Agent to add or start a project in Loyado or inspect error logs. Loyado auto-detects package.json, assigns a .localhost domain, and syncs live.",
  "agent.loading": "Detecting local AI Agent configurations...",
  "agent.statusInstalledBoth": "MCP + Skill configured",
  "agent.statusInstalledSkill": "Skill configured",
  "agent.statusPartial": "Partially configured",
  "agent.statusDetected": "Detected on this Mac",
  "agent.statusNotConfigured": "Not configured",
  "agent.remove": "Remove",
  "agent.syncUpdate": "Sync update",
  "agent.oneClickSetup": "One-click setup",
  "agent.installedNotice":
    "Installed Loyado MCP Server & Skill for {name} (reload MCP or start a new chat if already running).",
  "agent.removedNotice": "Removed Loyado integration from {name}.",
  "agent.genericMcpTitle": "Generic MCP Server config (Stdio)",
  "agent.copyConfig": "Copy config",
  "agent.copiedJson": "Copied JSON",
  "agent.viewSkill": "View Agent Skill (SKILL.md)",
  "agent.copySkill": "Copy SKILL.md",
  "agent.copiedSkill": "Copied Skill",
  "agent.desc.antigravity":
    "Writes global MCP Server config & loyado Skill for all workspaces",
  "agent.desc.cursor": "Writes ~/.cursor/mcp.json & Cursor global Skill",
  "agent.desc.claude-code":
    "Writes ~/.claude.json MCP config & ~/.claude/skills/loyado Skill",
  "agent.desc.codex":
    "Writes ~/.codex/skills/loyado Skill with built-in CLI support",

  // Tray popover
  "tray.runningCount": "{running}/{total} running",
  "tray.noApps": "No local apps yet",
  "tray.openDetailTip": "Click to open details in main window",
  "tray.openBrowserTip": "Open in browser",
  "tray.stopTip": "Stop service",
  "tray.startTip": "Start service",
  "tray.openMainWindow": "Open window",
  "tray.quit": "Quit",
} as const;

export type TranslationKey = keyof typeof en;
export type TranslationDict = Record<TranslationKey, string>;
