(() => {
  'use strict';

  const DEFAULT_RELEASE = {
    version: '0.6.2',
    tag: 'v0.6.2',
    date: '2026-12-23',
    sizeBytes: 5340439,
    zipName: 'Clibo-0.6.2-windows-x64.zip',
    zipUrl: 'https://github.com/wushuang3625/clibo/releases/download/v0.6.2/Clibo-0.6.2-windows-x64.zip',
    shaUrl: 'https://github.com/wushuang3625/clibo/releases/download/v0.6.2/Clibo-0.6.2-windows-x64.zip.sha256',
    sha256: '4e92f43ac62e8da3f1ddb9ac86c3d91bf09049c8b803ab30eb81690496cd1709'
  };

  let releaseInfo = { ...DEFAULT_RELEASE };

  const SLIDES = [
    {
      id: 'clipboard',
      src: 'assets/clipboard.png',
      hotkey: 'Ctrl + Shift + V',
      zh: {
        tab: '剪贴板',
        title: '剪贴板历史',
        desc: '支持文字、链接与 PNG / DIB 图片历史，中文子串搜索、分组、备注与队列粘贴。'
      },
      en: {
        tab: 'Clipboard',
        title: 'Clipboard History',
        desc: 'Store text, links, and PNG / DIB images with substring search, groups, notes, and queue pasting.'
      }
    },
    {
      id: 'json',
      src: 'assets/json-format.png',
      hotkey: '> JSON',
      zh: {
        tab: 'JSON 工作页',
        title: 'JSON 格式化工作页',
        desc: '编辑后自动校验语法，双栏树形展开 / 折叠、嵌套字段搜索，一键复制格式化或压缩结果。'
      },
      en: {
        tab: 'JSON',
        title: 'JSON Workspace',
        desc: 'Live validation, split-pane formatting, expandable tree view, nested field search, and compact copy.'
      }
    },
    {
      id: 'launcher',
      src: 'assets/launcher.png',
      hotkey: 'Alt + S',
      zh: {
        tab: '启动器',
        title: '原生启动器',
        desc: '搜索应用、微软商店应用、文件、浏览器书签与系统操作，支持拼音首字母与网页搜索。'
      },
      en: {
        tab: 'Launcher',
        title: 'Native Launcher',
        desc: 'Search apps, Microsoft Store packages, files, browser bookmarks, and Windows actions natively.'
      }
    },
    {
      id: 'calculator',
      src: 'assets/calculator.png',
      hotkey: '= 128*3',
      zh: {
        tab: '计算器',
        title: '临时计算器',
        desc: '搜索框输入 = 进入计算模式，支持千分位与科学计数法、最近复制数字插入与撤销上一步。'
      },
      en: {
        tab: 'Calculator',
        title: 'Quick Calculator',
        desc: 'Type = to calculate with grouped numbers and scientific notation, recent copied digits, and undo.'
      }
    },
    {
      id: 'timestamp',
      src: 'assets/timestamp.png',
      hotkey: '> Time',
      zh: {
        tab: '时间戳',
        title: '时间戳转换',
        desc: '实时显示当前时间戳，支持秒 / 毫秒切换、日期时间双向转换、UTC 偏移与批量转换。'
      },
      en: {
        tab: 'Timestamp',
        title: 'Timestamp Converter',
        desc: 'Convert seconds and milliseconds, date-time strings, fixed UTC offsets, and multi-line batches.'
      }
    },
    {
      id: 'settings',
      src: 'assets/settings.png',
      hotkey: '> Settings',
      zh: {
        tab: '偏好设置',
        title: '偏好设置',
        desc: '开机自启、琥珀 / 蓝灰双主题、浅色 / 深色外观、快捷键配置以及数据备份与恢复。'
      },
      en: {
        tab: 'Settings',
        title: 'Preferences',
        desc: 'Configure login startup, amber / blue-gray themes, light / dark mode, hotkeys, and backups.'
      }
    }
  ];

  const I18N = {
    zh: {
      'doc.title': 'Clibo — 原生本地剪贴板与效率工作台',
      'doc.desc': 'Clibo 是一款基于 Rust + egui 构建的原生本地剪贴板管理工具。Windows 便携版解压即用，本地 DPAPI 加密，内置启动器、JSON 工作页、即时计算器与时间戳转换。',
      'a11y.skip': '跳转到正文',
      'nav.aria': '主导航',
      'nav.features': '功能',
      'nav.launcher': '启动器',
      'nav.gallery': '预览',
      'nav.privacy': '隐私',
      'nav.download': '下载',
      'nav.releases': '更新',
      'ctrl.palette': '主题色',
      'ctrl.amber': '琥珀主题',
      'ctrl.blue': '蓝灰主题',
      'ctrl.mode': '切换深浅色',
      'ctrl.github': 'GitHub 仓库',
      'ctrl.menu': '展开菜单',
      'hero.badge': 'Rust + egui · Windows 原生便携版 · MIT 开源',
      'hero.title': '快捷、轻量、纯本地的<br><span>剪贴板与效率工作台</span>',
      'hero.desc': '无需 Node、WebView 或安装器，解压即用。数据保存在本地加密库，集成剪贴板历史、启动器、JSON 工作页、计算器与时间戳转换。',
      'hero.cta': '下载 Windows x64 便携版',
      'hero.source': '查看源码',
      'hero.checksum': 'SHA256 校验',
      'hero.releases': '全部版本',
      'hero.shortcutsAria': '核心快捷键',
      'hero.sc1': '呼出面板',
      'hero.sc2': '启动器',
      'hero.sc3': '工具命令',
      'hero.sc4': '即时计算',
      'hero.sc5': '预览抽屉',
      'showcase.tabsAria': '界面视图切换',
      'showcase.themeNote': '展示图为原生琥珀浅色主题实拍；应用内置琥珀 / 蓝灰双主题与深浅外观。',
      'metrics.aria': '核心指标',
      'metrics.size': 'Windows 便携版压缩包，解压即用',
      'metrics.runtime': 'Node / WebView / 外部运行时依赖',
      'metrics.local': '本地处理与加密，不上传剪贴板',
      'metrics.suiteValue': '5 合 1',
      'metrics.suite': '历史 · 启动器 · JSON · 计算 · 时间戳',
      'features.kicker': '核心能力',
      'features.title': '把高频小动作，收进一个顺手的原生面板',
      'features.desc': '所有界面均由 Rust + egui 直接绘制，响应轻快，聚焦日常复制、检索、转换与启动场景。',
      'f1.tag': '剪贴板历史',
      'f1.title': '记录、筛选、排队粘贴，一次到位',
      'f1.desc': '保存文字、链接以及 PNG / DIB 图片历史。提供中文子串搜索、类型筛选、收藏、备注与分组，并支持队列排序、逐条粘贴、合并粘贴和队列恢复。',
      'f1.p1': '文字 / 链接 / 图片',
      'f1.p2': '去空白 / 合并空行',
      'f1.p3': '大小写转换',
      'f1.p4': 'Ctrl+P 预览抽屉',
      'f1.demo1': 'SELECT 用户名称 FROM accounts WHERE enabled = true;',
      'f1.demoMeta': '收藏',
      'f2.tag': 'JSON 工作页',
      'f2.title': '粘贴即校验，树形浏览嵌套字段',
      'f2.desc': '内置双栏 JSON 工作页，编辑后自动校验语法并统计字段数、体积与耗时。支持全部展开 / 折叠、忽略大小写字段检索，以及格式化 / 压缩结果一键复制。',
      'f2.p1': '自动校验',
      'f2.p2': '树形展开 / 折叠',
      'f2.p3': '嵌套字段搜索',
      'f2.p4': '压缩复制',
      'f3.tag': '临时计算器',
      'f3.title': '输入 = 立刻开算',
      'f3.desc': '支持千分位（如 8,007.00）与科学计数法（1.2e-3），自动列出最近复制的数字便于点按插入、连续四则运算和撤销上一步。',
      'f4.tag': '时间戳转换',
      'f4.title': '秒 / 毫秒与时区互转',
      'f4.desc': '实时展示当前时间戳，支持秒与毫秒切换、日期时间双向转换、UTC 与北京固定偏移，以及批量转换视图。',
      'f5.tag': '原生体验',
      'f5.title': '键盘优先，不打扰视线',
      'f5.desc': '全局与面板内快捷键可自定义，支持系统托盘、固定面板、失焦隐藏、单实例以及无需管理员权限的 Windows 登录自启。',
      'f6.tag': '主题与备份',
      'f6.title': '双色主题与安全回滚',
      'f6.desc': '提供琥珀 / 蓝灰两套配色与深浅外观，点击本页右上角即可预览。支持历史手动备份与恢复，恢复前自动创建安全快照。',
      'launcher.kicker': '原生启动器 · Alt + S',
      'launcher.title': '不依赖第三方插件环境的轻量启动器',
      'launcher.desc': '按 Alt + S 呼出悬浮搜索框，搜索应用、微软商店应用、文件、浏览器书签、系统操作与网页。支持英文模糊匹配、中文子串与拼音首字母。',
      'launcher.demoLabel': '交互式命令演示（纯本地模拟）',
      'launcher.placeholder': '输入应用名、file、bm、g、>、sys 或算式...',
      'launcher.inputAria': '启动器模拟搜索框',
      'launcher.clear': '清空',
      'launcher.presetsAria': '示例指令',
      'launcher.resultsAria': '模拟结果',
      'launcher.hintSelect': '选择',
      'launcher.hintRun': '执行 / 复制',
      'launcher.hintManage': '管理',
      'launcher.refTitle': '命令前缀速查',
      'cmd.app': '仅搜索开始菜单与商店应用',
      'cmd.file': '搜索文件/文件夹，可选合并 Everything (es.exe)',
      'cmd.path': '展开完整路径或列出匹配子项',
      'cmd.bm': '搜索 Chrome、Edge、Brave、Firefox 本地书签',
      'cmd.web': 'Google / Bing / 百度搜索（执行后才打开浏览器）',
      'cmd.calc': '本地算式求值，Enter 复制结果',
      'cmd.tool': '仅列出 Clibo 内置工具与刷新索引',
      'cmd.sys': 'Windows 设置、任务管理器、回收站、锁屏、关机与重启',
      'launcher.note': '默认索引桌面、文档与下载目录（可自定义至多 20 个目录，按 F5 刷新）。Ctrl+Enter 打开所在文件夹，Ctrl+Shift+Enter 以管理员身份启动；关机与重启操作会再次确认。',
      'gallery.kicker': '原生界面',
      'gallery.title': '六大工作视图，风格高度统一',
      'gallery.desc': '点击任意截图放大浏览，支持方向键切换与 Esc 关闭。',
      'gallery.zoom': '放大预览',
      'gallery.prev': '上一张',
      'gallery.next': '下一张',
      'gallery.close': '关闭预览',
      'privacy.kicker': '数据与隐私',
      'privacy.title': '剪贴板里往往有敏感信息，所以它只留在你的电脑上',
      'privacy.desc': '没有账号体系，没有云端同步，也不上传任何剪贴板正文、图片或搜索记录。',
      'privacy.encTitle': '本机静态加密',
      'privacy.e1': 'Windows 使用系统 DPAPI 加密剪贴板正文、来源、图片与设置。',
      'privacy.e2': 'macOS 使用 AES-256-GCM 配合系统钥匙串保护本地数据。',
      'privacy.e3': '恢复备份前自动生成安全快照；正文、分组或图片无法解密时自动回滚。',
      'privacy.e4': '界面主题与预览状态单独存储在 ui-state.json。',
      'privacy.pathTitle': '默认数据目录',
      'privacy.customDir': '独立测试 / 演示目录',
      'privacy.platformTitle': '当前平台与边界',
      'privacy.ready': '已发布',
      'privacy.winDesc': '提供免安装便携版 ZIP 与 SHA256 校验文件。',
      'privacy.wip': '开发中',
      'privacy.macDesc': '已包含原生适配代码与 CI 检查，尚未提供 .app 打包、签名和实机验收版本。',
      'privacy.boundary': '当前没有安装器、自动更新和代码签名；请仅从官方 GitHub Releases 下载并核对 SHA256。',
      'download.kicker': '获取 Clibo',
      'download.title': '下载便携版，或从源码构建',
      'download.desc': '解压即运行 Clibo.exe，不需要管理员权限，也不依赖任何前端运行时。',
      'download.latestBadge': '最新正式版',
      'download.shaFile': '下载 .sha256 文件',
      'qs.title': '快速上手',
      'qs.s1': '解压下载的压缩包，直接运行 Clibo.exe。',
      'qs.s2': '点击「记录中」开始采集文字、链接与图片。',
      'qs.s3': '按 Ctrl + Shift + V 呼出面板，Enter 粘贴，Shift + Enter 仅复制。',
      'qs.s4': '按 Alt + S 呼出启动器，输入 > 进入工具命令模式，或在偏好设置中开启开机自启。',
      'build.title': '从源码构建',
      'build.desc': '仓库通过 rust-toolchain.toml 固定 Rust 1.95.0。Windows 需安装 Visual Studio C++ Build Tools，macOS 需安装 Xcode Command Line Tools。',
      'build.checkLabel': '检查与构建',
      'build.exportLabel': '导出 Windows 便携版（需 Node.js）',
      'build.readme': '阅读完整 README',
      'build.issues': '提交 Issue',
      'build.license': 'MIT 许可证',
      'releases.kicker': '版本演进',
      'releases.title': '持续打磨的更新记录',
      'releases.desc': '已发布版本均可通过 GitHub Actions 自动构建、校验并附带 SHA256。',
      'rel.previewLabel': '源码预览 · 尚未发布',
      'rel.latestLabel': '当前发布',
      'rel.v062Title': '批量工具、高级筛选、OCR 与自动备份',
      'rel.v062Desc': '支持 Ctrl/Shift 多选批量操作与 Alt+1~9 快捷粘贴、来源/日期/大小/正则筛选、文件路径列表记录、图片导出与按需 Windows OCR、文本/JSON 差异对比与 SQL 格式化、常用短语模板、暂停采集与可选定时自动备份。',
      'rel.v061Title': '计算器数字格式增强与便携打包文档',
      'rel.v061Desc': '计算器支持识别 8,007.00、1.2e-3 等千分位与科学计数法数值，并拒绝错误分组；补充 Windows 便携版导出与打包 ZIP 说明。',
      'rel.v060Title': '原生启动器与商店应用发现',
      'rel.v060Desc': '新增 Alt + S 启动器、微软商店应用扫描与 32×32 图标提取、> 命令模式过滤、面板内自定义快捷键，以及 Windows 与 macOS CI 测试扩展。',
      'rel.v050Title': '时间戳工作页、登录自启与备份恢复',
      'rel.v050Desc': '加入秒 / 毫秒与固定 UTC 偏移转换、批量转换、无需管理员权限的 Windows 登录自启，以及带安全快照保护的历史手动备份与恢复。',
      'rel.v040Title': 'Rust + egui 原生桌面预览版首发',
      'rel.v040Desc': '提供 Windows x64 无依赖便携版，支持文字、链接、图片历史、全局快捷键、队列粘贴、文字处理、临时计算器与 DPAPI 本地加密。',
      'footer.desc': '基于 Rust + egui 的原生本地剪贴板管理工具 · MIT 开源',
      'footer.top': '返回顶部 ↑',
      'footer.note': '本页面为纯静态 HTML / CSS / JS，托管于 GitHub Pages，不加载第三方追踪脚本。',
      'btn.copy': '复制',
      'btn.copied': '已复制'
    },
    en: {
      'doc.title': 'Clibo — Native Local Clipboard & Utility Workspace',
      'doc.desc': 'Clibo is a native local clipboard manager built with Rust and egui. Portable Windows build with DPAPI encryption, launcher, JSON workspace, calculator, and timestamp converter.',
      'a11y.skip': 'Skip to content',
      'nav.aria': 'Primary navigation',
      'nav.features': 'Features',
      'nav.launcher': 'Launcher',
      'nav.gallery': 'Preview',
      'nav.privacy': 'Privacy',
      'nav.download': 'Download',
      'nav.releases': 'Releases',
      'ctrl.palette': 'Color theme',
      'ctrl.amber': 'Amber theme',
      'ctrl.blue': 'Blue-gray theme',
      'ctrl.mode': 'Toggle light / dark mode',
      'ctrl.github': 'GitHub repository',
      'ctrl.menu': 'Toggle menu',
      'hero.badge': 'Rust + egui · Portable Windows · MIT Licensed',
      'hero.title': 'Fast, light, local-first<br><span>clipboard & utility workspace</span>',
      'hero.desc': 'No Node, WebView, or installer required. Extract and run Clibo.exe with encrypted local history, a native launcher, JSON workspace, calculator, and timestamp converter.',
      'hero.cta': 'Download Windows x64',
      'hero.source': 'View Source',
      'hero.checksum': 'SHA256 Checksum',
      'hero.releases': 'All Releases',
      'hero.shortcutsAria': 'Core shortcuts',
      'hero.sc1': 'Open panel',
      'hero.sc2': 'Launcher',
      'hero.sc3': 'Commands',
      'hero.sc4': 'Calculate',
      'hero.sc5': 'Preview',
      'showcase.tabsAria': 'Switch screenshot view',
      'showcase.themeNote': 'Screenshots show the native Amber Light theme; Clibo includes Amber / Blue-gray palettes in light and dark modes.',
      'metrics.aria': 'Key facts',
      'metrics.size': 'Portable Windows ZIP, extract and run',
      'metrics.runtime': 'Node / WebView / runtime dependencies',
      'metrics.local': 'Local processing, zero clipboard uploads',
      'metrics.suiteValue': '5-in-1',
      'metrics.suite': 'History · Launcher · JSON · Calc · Time',
      'features.kicker': 'Core Features',
      'features.title': 'Everyday copy, lookup, and convert tools in one native panel',
      'features.desc': 'Rendered directly with Rust and egui for crisp responsiveness and zero web runtime overhead.',
      'f1.tag': 'Clipboard History',
      'f1.title': 'Capture, filter, and queue-paste effortlessly',
      'f1.desc': 'Store text, links, and PNG / DIB image history with Chinese substring search, type filters, favorites, notes, groups, sequential pasting, merged pasting, and queue recovery.',
      'f1.p1': 'Text / Links / Images',
      'f1.p2': 'Trim / Merge Blanks',
      'f1.p3': 'Case Transform',
      'f1.p4': 'Ctrl+P Preview Drawer',
      'f1.demo1': 'SELECT username FROM accounts WHERE enabled = true;',
      'f1.demoMeta': 'Pinned',
      'f2.tag': 'JSON Workspace',
      'f2.title': 'Validate live and search nested keys',
      'f2.desc': 'Split-pane JSON editor with automatic validation, key counts, payload size, parse timing, expandable tree nodes, case-insensitive field search, and formatted or compact copy.',
      'f2.p1': 'Live Validation',
      'f2.p2': 'Expand / Collapse Tree',
      'f2.p3': 'Nested Key Search',
      'f2.p4': 'Compact Copy',
      'f3.tag': 'Quick Calculator',
      'f3.title': 'Type = to calculate on the spot',
      'f3.desc': 'Handles grouped thousands (8,007.00) and scientific notation (1.2e-3), surfaces recently copied numbers for quick insertion, and supports chained arithmetic with undo.',
      'f4.tag': 'Timestamp Converter',
      'f4.title': 'Seconds, milliseconds, and UTC offsets',
      'f4.desc': 'Live current timestamp readout with bidirectional date-time conversion, UTC and Beijing offsets, and a batch conversion view.',
      'f5.tag': 'Native Ergonomics',
      'f5.title': 'Keyboard-first and out of the way',
      'f5.desc': 'Customizable global and in-panel shortcuts, system tray, pin mode, focus-loss hide, single-instance lock, and non-admin Windows login startup.',
      'f6.tag': 'Themes & Backups',
      'f6.title': 'Dual palettes with safe rollback',
      'f6.desc': 'Switch between Amber and Blue-gray in light or dark mode—try it right in the header. Manual backup and restore automatically save a safety snapshot first.',
      'launcher.kicker': 'Native Launcher · Alt + S',
      'launcher.title': 'A compact launcher without third-party plugin runtimes',
      'launcher.desc': 'Press Alt + S to search apps, Microsoft Store packages, local files, browser bookmarks, system actions, and the web with fuzzy English, substring Chinese, and pinyin matching.',
      'launcher.demoLabel': 'Interactive command demo (local simulation)',
      'launcher.placeholder': 'Try app, file, bm, g, >, sys, or math...',
      'launcher.inputAria': 'Simulated launcher search input',
      'launcher.clear': 'Clear',
      'launcher.presetsAria': 'Sample queries',
      'launcher.resultsAria': 'Simulated results',
      'launcher.hintSelect': 'Select',
      'launcher.hintRun': 'Run / Copy',
      'launcher.hintManage': 'Manage',
      'launcher.refTitle': 'Command Prefix Reference',
      'cmd.app': 'Search Start Menu and Store apps only',
      'cmd.file': 'Search files/folders; optional Everything (es.exe)',
      'cmd.path': 'Open a full path or list matching children',
      'cmd.bm': 'Search Chrome, Edge, Brave, and Firefox bookmarks',
      'cmd.web': 'Google / Bing / Baidu search (opens browser on Enter)',
      'cmd.calc': 'Evaluate math locally; Enter copies the result',
      'cmd.tool': 'List Clibo built-in tools and index refresh',
      'cmd.sys': 'Settings, Task Manager, Recycle Bin, lock, shutdown, restart',
      'launcher.note': 'Indexes Desktop, Documents, and Downloads by default (up to 20 custom folders, F5 to refresh). Ctrl+Enter opens the containing folder; Ctrl+Shift+Enter launches elevated.',
      'gallery.kicker': 'Native Views',
      'gallery.title': 'Six focused views, one cohesive design system',
      'gallery.desc': 'Click any screenshot to inspect it full-size. Use arrow keys to step through and Esc to close.',
      'gallery.zoom': 'Expand preview',
      'gallery.prev': 'Previous',
      'gallery.next': 'Next',
      'gallery.close': 'Close preview',
      'privacy.kicker': 'Data & Privacy',
      'privacy.title': 'Your clipboard holds sensitive context, so it stays on your machine',
      'privacy.desc': 'No accounts, no cloud sync, and no uploads of copied text, images, or searches.',
      'privacy.encTitle': 'Local Encryption at Rest',
      'privacy.e1': 'Windows uses DPAPI to encrypt clipboard bodies, sources, images, and settings.',
      'privacy.e2': 'macOS uses AES-256-GCM backed by the system Keychain.',
      'privacy.e3': 'Restoring a backup creates a safety snapshot first and rolls back on decryption errors.',
      'privacy.e4': 'Theme and preview preferences are stored separately in ui-state.json.',
      'privacy.pathTitle': 'Default Data Paths',
      'privacy.customDir': 'Isolated Test / Demo Directory',
      'privacy.platformTitle': 'Platform Status & Limits',
      'privacy.ready': 'Released',
      'privacy.winDesc': 'Portable Windows x64 ZIP with SHA256 checksum.',
      'privacy.wip': 'In Progress',
      'privacy.macDesc': 'Native code and CI checks exist; .app bundling, signing, and real-device QA are pending.',
      'privacy.boundary': 'No installer, auto-updater, or code signing yet. Always download from official GitHub Releases and verify SHA256.',
      'download.kicker': 'Get Clibo',
      'download.title': 'Download the portable build or compile from source',
      'download.desc': 'Extract and run Clibo.exe—no admin privileges and no web runtime needed.',
      'download.latestBadge': 'Latest Release',
      'download.shaFile': 'Download .sha256',
      'qs.title': 'Quick Start',
      'qs.s1': 'Extract the ZIP archive and run Clibo.exe.',
      'qs.s2': 'Enable recording to start capturing text, links, and images.',
      'qs.s3': 'Press Ctrl + Shift + V to summon Clibo; Enter pastes, Shift + Enter copies only.',
      'qs.s4': 'Press Alt + S for the launcher, type > for built-in tools, or enable login startup in Preferences.',
      'build.title': 'Build from Source',
      'build.desc': 'Rust 1.95.0 is pinned via rust-toolchain.toml. Windows needs Visual Studio C++ Build Tools; macOS needs Xcode Command Line Tools.',
      'build.checkLabel': 'Verify & build',
      'build.exportLabel': 'Export Windows portable build (Node.js)',
      'build.readme': 'Read full README',
      'build.issues': 'Open an Issue',
      'build.license': 'MIT License',
      'releases.kicker': 'Changelog',
      'releases.title': 'Release timeline',
      'releases.desc': 'Every tagged release is checked, built, and checksummed automatically via GitHub Actions.',
      'rel.previewLabel': 'Source preview · Unreleased',
      'rel.latestLabel': 'Latest',
      'rel.v062Title': 'Batch tools, advanced filters, OCR & scheduled backups',
      'rel.v062Desc': 'Adds Ctrl/Shift multi-select batch actions, Alt+1–9 quick paste, source/date/size/regex filters, file path history, PNG export with on-demand Windows OCR, text/JSON diff, SQL formatting, phrase templates, timed pause, and optional daily/weekly backups.',
      'rel.v061Title': 'Calculator number formats & portable build docs',
      'rel.v061Desc': 'Accepts grouped thousands (8,007.00) and scientific notation (1.2e-3), rejects malformed grouping, and documents portable ZIP packaging.',
      'rel.v060Title': 'Native launcher & Microsoft Store app discovery',
      'rel.v060Desc': 'Introduced the Alt + S launcher, Store app scanning with native 32×32 icons, > command mode, in-panel hotkeys, and expanded Windows/macOS CI checks.',
      'rel.v050Title': 'Timestamp workspace, login startup & backup restore',
      'rel.v050Desc': 'Added seconds/milliseconds and fixed UTC offset conversion, batch conversion, non-admin Windows startup, and manual backup/restore with safety snapshots.',
      'rel.v040Title': 'Initial Rust + egui native desktop preview',
      'rel.v040Desc': 'Delivered the dependency-free Windows x64 portable app with text, link, and image history, global hotkeys, queue paste, text tools, calculator, and DPAPI encryption.',
      'footer.desc': 'Native local clipboard manager built with Rust + egui · MIT Licensed',
      'footer.top': 'Back to top ↑',
      'footer.note': 'Pure static HTML / CSS / JS hosted on GitHub Pages with zero third-party trackers.',
      'btn.copy': 'Copy',
      'btn.copied': 'Copied'
    }
  };

  const DEMO_ITEMS = [
    { kind: 'app', badge: 'VS', title: 'Visual Studio Code', sub: 'Start Menu · Code.exe', keywords: 'vscode code editor 编辑器', typeZh: '应用', typeEn: 'App' },
    { kind: 'app', badge: 'WX', title: '微信 (WeChat)', sub: 'Start Menu · WeChat.exe', keywords: 'weixin wx wechat 微信', typeZh: '应用', typeEn: 'App' },
    { kind: 'app', badge: 'WT', title: 'Windows Terminal', sub: 'Microsoft Store · wt.exe', keywords: 'terminal pwsh powershell 终端', typeZh: '商店应用', typeEn: 'Store App' },
    { kind: 'file', badge: 'MD', title: 'Q4-release-report.md', sub: 'Documents\\notes\\Q4-release-report.md', keywords: 'report release doc 报告 文档', typeZh: '文件', typeEn: 'File' },
    { kind: 'file', badge: 'ZIP', title: 'Clibo-0.6.2-windows-x64.zip', sub: 'Downloads\\Clibo-0.6.2-windows-x64.zip', keywords: 'clibo zip download 下载', typeZh: '文件', typeEn: 'File' },
    { kind: 'file', badge: 'CSV', title: 'daily-metrics-report.csv', sub: 'Desktop\\daily-metrics-report.csv', keywords: 'report metrics csv 报表', typeZh: '文件', typeEn: 'File' },
    { kind: 'bm', badge: '★', title: 'Rust & egui Documentation', sub: 'Edge · docs.rs/egui/latest/egui/', keywords: 'rust egui docs gui 书签', typeZh: '书签', typeEn: 'Bookmark' },
    { kind: 'bm', badge: '★', title: 'Clibo GitHub Repository', sub: 'Chrome · github.com/wushuang3625/clibo', keywords: 'clibo github rust repo', typeZh: '书签', typeEn: 'Bookmark' },
    { kind: 'tool', badge: 'CB', titleZh: '剪贴板历史', titleEn: 'Clipboard History', subZh: '返回剪贴板主面板 (Ctrl+Shift+V)', subEn: 'Return to clipboard panel (Ctrl+Shift+V)', keywords: 'clipboard history 剪贴板 历史', typeZh: '内置工具', typeEn: 'Built-in' },
    { kind: 'tool', badge: '{}', titleZh: 'JSON 工作页', titleEn: 'JSON Workspace', subZh: '校验、格式化与嵌套字段搜索', subEn: 'Validate, format, and search nested keys', keywords: 'json format 工作页 格式化', typeZh: '内置工具', typeEn: 'Built-in' },
    { kind: 'tool', badge: 'TS', titleZh: '时间戳转换', titleEn: 'Timestamp Converter', subZh: '秒 / 毫秒、时区与批量转换', subEn: 'Seconds / ms, UTC offsets, and batches', keywords: 'timestamp time 时间戳 转换', typeZh: '内置工具', typeEn: 'Built-in' },
    { kind: 'tool', badge: '⚙', titleZh: '偏好设置', titleEn: 'Preferences', subZh: '主题、快捷键、启动器与备份', subEn: 'Themes, hotkeys, launcher, and backups', keywords: 'settings preferences 设置 偏好', typeZh: '内置工具', typeEn: 'Built-in' },
    { kind: 'tool', badge: '↻', titleZh: '刷新索引', titleEn: 'Refresh Index', subZh: '重新扫描应用、文件与书签 (F5)', subEn: 'Rescan apps, files, and bookmarks (F5)', keywords: 'refresh index 刷新 索引', typeZh: '内置工具', typeEn: 'Built-in' },
    { kind: 'sys', badge: 'S', titleZh: 'Windows 设置', titleEn: 'Windows Settings', subZh: 'Enter 打开系统设置', subEn: 'Press Enter to open Settings', keywords: 'settings windows 系统 设置', typeZh: '系统', typeEn: 'System' },
    { kind: 'sys', badge: 'TM', titleZh: '任务管理器', titleEn: 'Task Manager', subZh: 'Enter 启动 taskmgr.exe', subEn: 'Press Enter to launch taskmgr.exe', keywords: 'task manager 进程 任务管理器', typeZh: '系统', typeEn: 'System' },
    { kind: 'sys', badge: 'LK', titleZh: '锁定屏幕', titleEn: 'Lock Screen', subZh: '立即锁定当前 Windows 会话', subEn: 'Lock the current Windows session', keywords: 'lock 锁屏 锁定', typeZh: '系统', typeEn: 'System' },
    { kind: 'sys', badge: 'RB', titleZh: '重启电脑', titleEn: 'Restart PC', subZh: '执行前会在界面中再次确认', subEn: 'Requires confirmation inside Clibo', keywords: 'restart reboot 重启', typeZh: '系统', typeEn: 'System' }
  ];

  const THEME_COLORS = {
    'amber:light': '#F1EDE4',
    'amber:dark': '#121110',
    'blue:light': '#F4F5F7',
    'blue:dark': '#17181C'
  };

  const state = {
    lang: readStorage('clibo-site-lang', 'zh'),
    theme: readStorage('clibo-site-theme', 'amber'),
    mode: readStorage('clibo-site-mode', 'light'),
    slideIndex: 0,
    lightboxIndex: -1,
    launcherIndex: 0,
    launcherRows: []
  };

  function readStorage(key, fallback) {
    try {
      const value = localStorage.getItem(key);
      return value || fallback;
    } catch {
      return fallback;
    }
  }

  function writeStorage(key, value) {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Ignore storage failures in restricted browsing modes.
    }
  }

  function t(key) {
    return (I18N[state.lang] && I18N[state.lang][key]) || I18N.zh[key] || key;
  }

  function formatSizeMB(bytes) {
    return `${(bytes / 1_000_000).toFixed(1)} MB`;
  }

  /* Safe recursive-descent math parser (no eval / new Function).
     Supports +, -, *, /, parentheses, scientific notation, and validated thousands grouping. */
  function safeEvalMath(raw) {
    const src = raw.replace(/\s+/g, '');
    if (!src || src.length > 80) return null;
    if (!/^[0-9.,+\-*/()eE]+$/.test(src)) return null;

    let pos = 0;

    function parseNumber() {
      const start = pos;
      let seenDot = false;
      while (pos < src.length && /[0-9.,]/.test(src[pos])) {
        if (src[pos] === '.') {
          if (seenDot) return null;
          seenDot = true;
        }
        pos += 1;
      }
      if (pos === start) return null;
      const mantissa = src.slice(start, pos);
      const parts = mantissa.split('.');
      const intPart = parts[0];
      if (intPart.includes(',') && !/^\d{1,3}(,\d{3})+$/.test(intPart)) return null;
      if (parts.length === 2 && (parts[1].includes(',') || parts[1].length === 0)) return null;
      let numStr = mantissa.replace(/,/g, '');

      if (pos < src.length && (src[pos] === 'e' || src[pos] === 'E')) {
        const eStart = pos;
        pos += 1;
        if (pos < src.length && (src[pos] === '+' || src[pos] === '-')) pos += 1;
        const expDigitsStart = pos;
        while (pos < src.length && /[0-9]/.test(src[pos])) pos += 1;
        if (pos === expDigitsStart) return null;
        numStr += src.slice(eStart, pos);
      }

      const value = Number(numStr);
      return Number.isFinite(value) ? value : null;
    }

    function parseFactor() {
      if (pos >= src.length) return null;
      if (src[pos] === '+') {
        pos += 1;
        return parseFactor();
      }
      if (src[pos] === '-') {
        pos += 1;
        const v = parseFactor();
        return v === null ? null : -v;
      }
      if (src[pos] === '(') {
        pos += 1;
        const v = parseExpr();
        if (v === null || src[pos] !== ')') return null;
        pos += 1;
        return v;
      }
      return parseNumber();
    }

    function parseTerm() {
      let left = parseFactor();
      if (left === null) return null;
      while (pos < src.length && (src[pos] === '*' || src[pos] === '/')) {
        const op = src[pos++];
        const right = parseFactor();
        if (right === null) return null;
        if (op === '/') {
          if (right === 0) return null;
          left /= right;
        } else {
          left *= right;
        }
        if (!Number.isFinite(left)) return null;
      }
      return left;
    }

    function parseExpr() {
      let left = parseTerm();
      if (left === null) return null;
      while (pos < src.length && (src[pos] === '+' || src[pos] === '-')) {
        const op = src[pos++];
        const right = parseTerm();
        if (right === null) return null;
        left = op === '+' ? left + right : left - right;
        if (!Number.isFinite(left)) return null;
      }
      return left;
    }

    const result = parseExpr();
    if (result === null || pos !== src.length) return null;
    return result;
  }

  function formatNumber(value) {
    if (Number.isInteger(value) && Math.abs(value) < 1e15) {
      return value.toLocaleString('en-US');
    }
    return Number(value.toPrecision(10)).toString();
  }

  let toastTimer = null;
  function showToast(msg) {
    const el = document.getElementById('toast');
    if (!el) return;
    el.textContent = msg;
    el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      el.hidden = true;
    }, 2200);
  }

  async function copyText(text, triggerBtn) {
    let ok = false;
    try {
      await navigator.clipboard.writeText(text);
      ok = true;
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      try {
        ok = document.execCommand('copy');
      } catch {
        ok = false;
      }
      ta.remove();
    }

    if (ok) {
      showToast(state.lang === 'zh' ? `已复制：${text.length > 36 ? text.slice(0, 36) + '…' : text}` : `Copied: ${text.length > 36 ? text.slice(0, 36) + '…' : text}`);
      if (triggerBtn) {
        const prev = triggerBtn.dataset.origLabel || triggerBtn.textContent;
        triggerBtn.dataset.origLabel = prev;
        triggerBtn.textContent = t('btn.copied');
        triggerBtn.classList.add('is-copied');
        setTimeout(() => {
          triggerBtn.textContent = t('btn.copy');
          triggerBtn.classList.remove('is-copied');
        }, 1500);
      }
    } else {
      showToast(state.lang === 'zh' ? '复制失败，请手动选择复制' : 'Copy failed — please copy manually');
    }
  }

  function applyTheme() {
    document.documentElement.dataset.theme = state.theme;
    document.documentElement.dataset.mode = state.mode;
    const meta = document.getElementById('meta-theme-color');
    if (meta) {
      meta.setAttribute('content', THEME_COLORS[`${state.theme}:${state.mode}`] || '#F1EDE4');
    }
    document.querySelectorAll('[data-set-theme]').forEach((btn) => {
      btn.classList.toggle('is-active', btn.dataset.setTheme === state.theme);
    });
  }

  function updateReleaseUI() {
    const sizeText = formatSizeMB(releaseInfo.sizeBytes);
    const navVersion = document.getElementById('nav-version');
    const heroBtn = document.getElementById('hero-download-btn');
    const heroMeta = document.getElementById('hero-release-meta');
    const metricSize = document.getElementById('metric-size');
    const dlTitle = document.getElementById('dl-title');
    const dlMeta = document.getElementById('dl-meta');
    const dlZipLink = document.getElementById('dl-zip-link');
    const dlZipLabel = document.getElementById('dl-zip-label');
    const dlShaLink = document.getElementById('dl-sha-link');
    const dlShaValue = document.getElementById('dl-sha-value');
    const dlShaCopy = document.getElementById('dl-sha-copy');

    if (navVersion) navVersion.textContent = releaseInfo.tag;
    if (heroBtn) heroBtn.href = releaseInfo.zipUrl;
    if (heroMeta) {
      heroMeta.textContent = state.lang === 'zh'
        ? `${releaseInfo.tag} · ${sizeText} ZIP · 解压即运行 Clibo.exe`
        : `${releaseInfo.tag} · ${sizeText} ZIP · Extract & run Clibo.exe`;
    }
    if (metricSize) metricSize.textContent = sizeText;
    if (dlTitle) dlTitle.textContent = `Clibo ${releaseInfo.version}`;
    if (dlMeta) {
      dlMeta.textContent = state.lang === 'zh'
        ? `Windows x64 便携版 · ${releaseInfo.date} · ${sizeText}`
        : `Windows x64 Portable · ${releaseInfo.date} · ${sizeText}`;
    }
    if (dlZipLink) dlZipLink.href = releaseInfo.zipUrl;
    if (dlZipLabel) {
      dlZipLabel.textContent = state.lang === 'zh'
        ? `下载 ${releaseInfo.zipName}`
        : `Download ${releaseInfo.zipName}`;
    }
    if (dlShaLink) dlShaLink.href = releaseInfo.shaUrl;
    if (dlShaValue) {
      dlShaValue.textContent = releaseInfo.sha256
        || (state.lang === 'zh' ? '请下载 .sha256 文件查看校验值' : 'Download the .sha256 file to verify');
    }
    if (dlShaCopy) {
      dlShaCopy.dataset.copy = releaseInfo.sha256;
      dlShaCopy.hidden = !releaseInfo.sha256;
    }
  }

  function applyI18n() {
    document.documentElement.lang = state.lang === 'zh' ? 'zh-CN' : 'en';
    document.title = t('doc.title');
    const descMeta = document.querySelector('meta[name="description"]');
    if (descMeta) descMeta.setAttribute('content', t('doc.desc'));

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll('[data-i18n-html]').forEach((el) => {
      const value = t(el.dataset.i18nHtml);
      // Controlled static translation strings only (limited to <br> and <span>).
      el.innerHTML = value;
    });
    document.querySelectorAll('[data-i18n-title]').forEach((el) => {
      el.setAttribute('title', t(el.dataset.i18nTitle));
    });
    document.querySelectorAll('[data-i18n-aria]').forEach((el) => {
      el.setAttribute('aria-label', t(el.dataset.i18nAria));
    });
    document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
      el.setAttribute('placeholder', t(el.dataset.i18nPlaceholder));
    });

    const langBtn = document.getElementById('lang-toggle');
    if (langBtn) {
      langBtn.textContent = state.lang === 'zh' ? 'EN' : '中';
      langBtn.setAttribute('aria-label', state.lang === 'zh' ? 'Switch to English' : '切换为中文');
    }

    renderShowcaseTabs();
    renderShowcase(state.slideIndex, false);
    renderGallery();
    renderLauncherResults();
    updateReleaseUI();
    if (state.lightboxIndex >= 0) renderLightbox(state.lightboxIndex);
  }

  function renderShowcaseTabs() {
    const container = document.getElementById('showcase-tabs');
    if (!container) return;
    container.textContent = '';
    SLIDES.forEach((slide, idx) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'tab-pill' + (idx === state.slideIndex ? ' is-active' : '');
      btn.setAttribute('role', 'tab');
      btn.setAttribute('aria-selected', String(idx === state.slideIndex));
      btn.textContent = slide[state.lang].tab;
      btn.addEventListener('click', () => renderShowcase(idx, true));
      container.appendChild(btn);
    });
  }

  function renderShowcase(index, animate) {
    const safeIdx = ((index % SLIDES.length) + SLIDES.length) % SLIDES.length;
    state.slideIndex = safeIdx;
    const slide = SLIDES[safeIdx];
    const loc = slide[state.lang];

    const img = document.getElementById('showcase-img');
    const title = document.getElementById('showcase-title');
    const hotkey = document.getElementById('showcase-hotkey');
    const counter = document.getElementById('showcase-counter');
    const desc = document.getElementById('showcase-desc');

    if (img) {
      if (animate) {
        img.classList.add('is-switching');
        setTimeout(() => {
          img.src = slide.src;
          img.alt = loc.title;
          img.classList.remove('is-switching');
        }, 120);
      } else {
        img.src = slide.src;
        img.alt = loc.title;
      }
    }
    if (title) title.textContent = loc.title;
    if (hotkey) hotkey.textContent = slide.hotkey;
    if (counter) counter.textContent = `${safeIdx + 1} / ${SLIDES.length}`;
    if (desc) desc.textContent = loc.desc;

    document.querySelectorAll('#showcase-tabs .tab-pill').forEach((btn, idx) => {
      btn.classList.toggle('is-active', idx === safeIdx);
      btn.setAttribute('aria-selected', String(idx === safeIdx));
    });
  }

  function renderGallery() {
    const grid = document.getElementById('gallery-grid');
    if (!grid) return;
    grid.textContent = '';

    SLIDES.forEach((slide, idx) => {
      const loc = slide[state.lang];
      const card = document.createElement('button');
      card.type = 'button';
      card.className = 'gallery-card';
      card.addEventListener('click', () => openLightbox(idx));

      const thumb = document.createElement('div');
      thumb.className = 'gallery-thumb';
      const img = document.createElement('img');
      img.src = slide.src;
      img.alt = loc.title;
      img.width = 780;
      img.height = 580;
      thumb.appendChild(img);

      const meta = document.createElement('div');
      meta.className = 'gallery-meta';
      const top = document.createElement('div');
      top.className = 'gallery-meta-top';
      const strong = document.createElement('strong');
      strong.textContent = loc.title;
      const badge = document.createElement('span');
      badge.textContent = slide.hotkey;
      top.append(strong, badge);

      const p = document.createElement('p');
      p.textContent = loc.desc;
      meta.append(top, p);

      card.append(thumb, meta);
      grid.appendChild(card);
    });
  }

  function openLightbox(index) {
    state.lightboxIndex = index;
    const modal = document.getElementById('lightbox');
    if (!modal) return;
    modal.hidden = false;
    document.body.style.overflow = 'hidden';
    renderLightbox(index);
  }

  function closeLightbox() {
    state.lightboxIndex = -1;
    const modal = document.getElementById('lightbox');
    if (!modal) return;
    modal.hidden = true;
    document.body.style.overflow = '';
  }

  function renderLightbox(index) {
    const safeIdx = ((index % SLIDES.length) + SLIDES.length) % SLIDES.length;
    state.lightboxIndex = safeIdx;
    const slide = SLIDES[safeIdx];
    const loc = slide[state.lang];
    const img = document.getElementById('lightbox-img');
    const title = document.getElementById('lightbox-title');
    const meta = document.getElementById('lightbox-meta');
    const caption = document.getElementById('lightbox-caption');

    if (img) {
      img.src = slide.src;
      img.alt = loc.title;
    }
    if (title) title.textContent = loc.title;
    if (meta) meta.textContent = `${safeIdx + 1} / ${SLIDES.length}`;
    if (caption) caption.textContent = loc.desc;
  }

  function buildLauncherResults(rawQuery) {
    const isZh = state.lang === 'zh';
    const trimmed = rawQuery.trim();
    const lower = trimmed.toLowerCase();

    if (!trimmed) {
      return DEMO_ITEMS.slice(0, 5).map(mapDemoItem);
    }

    if (trimmed.startsWith('>') || trimmed.startsWith('》')) {
      const q = trimmed.slice(1).trim().toLowerCase();
      return DEMO_ITEMS.filter((i) => i.kind === 'tool' && matches(i, q)).map(mapDemoItem);
    }

    if (trimmed.startsWith('=')) {
      const expr = trimmed.slice(1).trim();
      const val = safeEvalMath(expr);
      if (val !== null) {
        const formatted = formatNumber(val);
        return [{
          badge: '=',
          title: formatted,
          sub: isZh ? `${expr} · 按 Enter 复制结果` : `${expr} · Press Enter to copy result`,
          type: isZh ? '计算器' : 'Calculator',
          copyValue: formatted.replace(/,/g, '')
        }];
      }
      return [{
        badge: '=',
        title: isZh ? '继续输入算式…' : 'Enter a valid expression…',
        sub: isZh ? '支持 + - * / ( )、8,007.00 千分位和 1.2e-3 科学计数法' : 'Supports + - * / ( ), grouped thousands, and scientific notation',
        type: isZh ? '计算器' : 'Calculator'
      }];
    }

    const directMath = /[0-9]/.test(trimmed) && /[+\-*/]/.test(trimmed) ? safeEvalMath(trimmed) : null;
    if (directMath !== null) {
      const formatted = formatNumber(directMath);
      return [{
        badge: '=',
        title: formatted,
        sub: isZh ? `${trimmed} · 按 Enter 复制结果` : `${trimmed} · Press Enter to copy result`,
        type: isZh ? '计算器' : 'Calculator',
        copyValue: formatted.replace(/,/g, '')
      }];
    }

    if (/^https?:\/\//i.test(trimmed)) {
      return [{
        badge: '↗',
        title: trimmed,
        sub: isZh ? '演示模式：在真实 Clibo 中按 Enter 用默认浏览器打开' : 'Demo mode: real Clibo opens this URL in your browser',
        type: isZh ? '网址' : 'URL'
      }];
    }

    const webMatch = lower.match(/^(g|b|bd)\s+(.+)$/);
    if (webMatch) {
      const engines = { g: 'Google', b: 'Bing', bd: isZh ? '百度' : 'Baidu' };
      const engine = engines[webMatch[1]];
      const keyword = webMatch[2];
      return [{
        badge: webMatch[1].toUpperCase(),
        title: isZh ? `使用 ${engine} 搜索 “${keyword}”` : `Search ${engine} for “${keyword}”`,
        sub: isZh ? '仅在执行后打开浏览器（演示不会跳转外部站点）' : 'Browser opens only after execution (demo stays local)',
        type: isZh ? '网页搜索' : 'Web Search'
      }];
    }

    if (lower === 'app' || lower.startsWith('app ')) {
      const q = lower.slice(3).trim();
      return DEMO_ITEMS.filter((i) => i.kind === 'app' && matches(i, q)).map(mapDemoItem);
    }

    if (lower === 'file' || lower.startsWith('file ')) {
      const q = lower.slice(4).trim();
      return DEMO_ITEMS.filter((i) => i.kind === 'file' && matches(i, q)).map(mapDemoItem);
    }

    if (lower === 'bm' || lower.startsWith('bm ')) {
      const q = lower.slice(2).trim();
      return DEMO_ITEMS.filter((i) => i.kind === 'bm' && matches(i, q)).map(mapDemoItem);
    }

    if (lower === 'sys' || lower.startsWith('sys ')) {
      const q = lower.slice(3).trim();
      return DEMO_ITEMS.filter((i) => (i.kind === 'sys' || i.kind === 'tool') && matches(i, q)).map(mapDemoItem);
    }

    return DEMO_ITEMS.filter((i) => matches(i, lower)).slice(0, 6).map(mapDemoItem);
  }

  function matches(item, query) {
    if (!query) return true;
    const hay = [
      item.title || '',
      item.titleZh || '',
      item.titleEn || '',
      item.sub || '',
      item.keywords || ''
    ].join(' ').toLowerCase();
    return hay.includes(query);
  }

  function mapDemoItem(item) {
    const isZh = state.lang === 'zh';
    return {
      badge: item.badge,
      title: isZh ? (item.titleZh || item.title) : (item.titleEn || item.title),
      sub: isZh ? (item.subZh || item.sub) : (item.subEn || item.sub),
      type: isZh ? item.typeZh : item.typeEn
    };
  }

  function renderLauncherResults() {
    const input = document.getElementById('launcher-input');
    const list = document.getElementById('launcher-results');
    const count = document.getElementById('launcher-count');
    if (!input || !list || !count) return;

    const rows = buildLauncherResults(input.value);
    state.launcherRows = rows;
    if (state.launcherIndex >= rows.length) state.launcherIndex = 0;

    list.textContent = '';

    if (rows.length === 0) {
      const empty = document.createElement('li');
      empty.className = 'launcher-empty';
      empty.textContent = state.lang === 'zh'
        ? '未匹配到示例项，试试 app、file、bm、g、>、sys、wx 或 = 8,007*2'
        : 'No demo matches. Try app, file, bm, g, >, sys, wx, or = 8,007*2';
      list.appendChild(empty);
      count.textContent = state.lang === 'zh' ? '0 条结果' : '0 results';
      return;
    }

    rows.forEach((row, idx) => {
      const li = document.createElement('li');
      li.className = 'launcher-row' + (idx === state.launcherIndex ? ' is-active' : '');
      li.setAttribute('role', 'option');
      li.setAttribute('aria-selected', String(idx === state.launcherIndex));

      const badge = document.createElement('span');
      badge.className = 'row-badge';
      badge.textContent = row.badge;

      const main = document.createElement('div');
      main.className = 'row-main';
      const title = document.createElement('span');
      title.className = 'row-title';
      title.textContent = row.title;
      const sub = document.createElement('span');
      sub.className = 'row-sub';
      sub.textContent = row.sub;
      main.append(title, sub);

      const type = document.createElement('span');
      type.className = 'row-type';
      type.textContent = row.type;

      li.append(badge, main, type);
      li.addEventListener('mouseenter', () => {
        state.launcherIndex = idx;
        updateLauncherSelection();
      });
      li.addEventListener('click', () => executeLauncherRow(row));
      list.appendChild(li);
    });

    count.textContent = state.lang === 'zh'
      ? `${rows.length} 条结果 · Alt + S`
      : `${rows.length} result${rows.length === 1 ? '' : 's'} · Alt + S`;

    document.querySelectorAll('#launcher-presets .preset-chip').forEach((chip) => {
      chip.classList.toggle('is-active', chip.dataset.query === input.value);
    });
  }

  function updateLauncherSelection() {
    document.querySelectorAll('#launcher-results .launcher-row').forEach((el, idx) => {
      el.classList.toggle('is-active', idx === state.launcherIndex);
      el.setAttribute('aria-selected', String(idx === state.launcherIndex));
    });
  }

  function executeLauncherRow(row) {
    if (!row) return;
    if (row.copyValue) {
      copyText(row.copyValue);
    } else {
      showToast(
        state.lang === 'zh'
          ? `演示操作：${row.title}`
          : `Demo action: ${row.title}`
      );
    }
  }

  function setupObservers() {
    const reveals = document.querySelectorAll('.reveal');
    if ('IntersectionObserver' in window) {
      const io = new IntersectionObserver((entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            io.unobserve(entry.target);
          }
        });
      }, { threshold: 0.12 });
      reveals.forEach((el) => io.observe(el));

      const sections = ['features', 'launcher', 'gallery', 'privacy', 'download', 'releases']
        .map((id) => document.getElementById(id))
        .filter(Boolean);
      const navLinks = document.querySelectorAll('.main-nav a[data-nav]');
      const navObserver = new IntersectionObserver((entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            navLinks.forEach((link) => {
              link.classList.toggle('is-active', link.dataset.nav === entry.target.id);
            });
          }
        });
      }, { rootMargin: '-35% 0px -55% 0px' });
      sections.forEach((s) => navObserver.observe(s));
    } else {
      reveals.forEach((el) => el.classList.add('is-visible'));
    }
  }

  /* Quietly sync latest published release metadata from GitHub when reachable. */
  async function syncLatestRelease() {
    if (!('fetch' in window) || !('AbortController' in window)) return;
    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), 3500);
    try {
      const res = await fetch('https://api.github.com/repos/wushuang3625/clibo/releases/latest', {
        signal: ctrl.signal,
        headers: { Accept: 'application/vnd.github+json' }
      });
      if (!res.ok) return;
      const data = await res.json();
      if (!data || !data.tag_name || !Array.isArray(data.assets)) return;
      const zipAsset = data.assets.find((a) => /windows-x64\.zip$/i.test(a.name));
      if (!zipAsset || !zipAsset.browser_download_url) return;
      const shaAsset = data.assets.find((a) => /\.sha256$/i.test(a.name));
      const digest = typeof zipAsset.digest === 'string' && zipAsset.digest.startsWith('sha256:')
        ? zipAsset.digest.slice(7)
        : (data.tag_name === DEFAULT_RELEASE.tag ? DEFAULT_RELEASE.sha256 : '');

      releaseInfo = {
        version: data.tag_name.replace(/^v/i, ''),
        tag: data.tag_name,
        date: typeof data.published_at === 'string' ? data.published_at.slice(0, 10) : DEFAULT_RELEASE.date,
        sizeBytes: zipAsset.size || DEFAULT_RELEASE.sizeBytes,
        zipName: zipAsset.name,
        zipUrl: zipAsset.browser_download_url,
        shaUrl: shaAsset ? shaAsset.browser_download_url : data.html_url,
        sha256: digest
      };
      updateReleaseUI();
    } catch {
      // Offline or rate-limited: silently keep bundled v0.6.1 metadata.
    } finally {
      clearTimeout(timer);
    }
  }

  function bindEvents() {
    document.querySelectorAll('[data-set-theme]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.theme = btn.dataset.setTheme;
        writeStorage('clibo-site-theme', state.theme);
        applyTheme();
      });
    });

    const modeBtn = document.getElementById('mode-toggle');
    if (modeBtn) {
      modeBtn.addEventListener('click', () => {
        state.mode = state.mode === 'light' ? 'dark' : 'light';
        writeStorage('clibo-site-mode', state.mode);
        applyTheme();
      });
    }

    const langBtn = document.getElementById('lang-toggle');
    if (langBtn) {
      langBtn.addEventListener('click', () => {
        state.lang = state.lang === 'zh' ? 'en' : 'zh';
        writeStorage('clibo-site-lang', state.lang);
        applyI18n();
      });
    }

    const mobileBtn = document.getElementById('mobile-menu-btn');
    const mobileNav = document.getElementById('mobile-nav');
    if (mobileBtn && mobileNav) {
      mobileBtn.addEventListener('click', () => {
        const next = mobileNav.hidden;
        mobileNav.hidden = !next;
        mobileBtn.setAttribute('aria-expanded', String(next));
      });
      mobileNav.querySelectorAll('a').forEach((link) => {
        link.addEventListener('click', () => {
          mobileNav.hidden = true;
          mobileBtn.setAttribute('aria-expanded', 'false');
        });
      });
    }

    document.getElementById('stage-prev')?.addEventListener('click', () => renderShowcase(state.slideIndex - 1, true));
    document.getElementById('stage-next')?.addEventListener('click', () => renderShowcase(state.slideIndex + 1, true));
    document.getElementById('showcase-expand')?.addEventListener('click', () => openLightbox(state.slideIndex));
    document.getElementById('showcase-img')?.addEventListener('click', () => openLightbox(state.slideIndex));

    document.getElementById('lightbox-backdrop')?.addEventListener('click', closeLightbox);
    document.getElementById('lightbox-close')?.addEventListener('click', closeLightbox);
    document.getElementById('lightbox-prev')?.addEventListener('click', () => renderLightbox(state.lightboxIndex - 1));
    document.getElementById('lightbox-next')?.addEventListener('click', () => renderLightbox(state.lightboxIndex + 1));

    document.addEventListener('keydown', (e) => {
      if (state.lightboxIndex < 0) return;
      if (e.key === 'Escape') closeLightbox();
      else if (e.key === 'ArrowLeft') renderLightbox(state.lightboxIndex - 1);
      else if (e.key === 'ArrowRight') renderLightbox(state.lightboxIndex + 1);
    });

    const launcherInput = document.getElementById('launcher-input');
    if (launcherInput) {
      launcherInput.addEventListener('input', () => {
        state.launcherIndex = 0;
        renderLauncherResults();
      });
      launcherInput.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowDown' && state.launcherRows.length) {
          e.preventDefault();
          state.launcherIndex = (state.launcherIndex + 1) % state.launcherRows.length;
          updateLauncherSelection();
        } else if (e.key === 'ArrowUp' && state.launcherRows.length) {
          e.preventDefault();
          state.launcherIndex = (state.launcherIndex - 1 + state.launcherRows.length) % state.launcherRows.length;
          updateLauncherSelection();
        } else if (e.key === 'Enter' && state.launcherRows.length) {
          e.preventDefault();
          executeLauncherRow(state.launcherRows[state.launcherIndex]);
        }
      });
    }

    document.getElementById('launcher-clear')?.addEventListener('click', () => {
      if (!launcherInput) return;
      launcherInput.value = '';
      launcherInput.focus();
      state.launcherIndex = 0;
      renderLauncherResults();
    });

    document.querySelectorAll('#launcher-presets .preset-chip').forEach((chip) => {
      chip.addEventListener('click', () => {
        if (!launcherInput) return;
        launcherInput.value = chip.dataset.query || '';
        state.launcherIndex = 0;
        renderLauncherResults();
      });
    });

    document.querySelectorAll('.copy-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        if (btn.dataset.copy) {
          copyText(btn.dataset.copy, btn);
        } else if (btn.dataset.copyTarget) {
          const target = document.getElementById(btn.dataset.copyTarget);
          if (target) copyText(target.innerText.trim(), btn);
        }
      });
    });
  }

  applyTheme();
  applyI18n();
  bindEvents();
  setupObservers();
  syncLatestRelease();
})();
