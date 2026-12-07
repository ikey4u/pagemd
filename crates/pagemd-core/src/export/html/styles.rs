pub const CSS: &str = r#"
*, *::before, *::after {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

:root {
  --color-bg: #ffffff;
  --color-bg-elevated: #f9fafb;
  --color-text: #1c2028;
  --color-heading: #10141c;
  --color-muted: #667085;
  --color-border: #e5e7eb;
  --color-code-bg: #f3f4f6;
  --color-code-text: #1f2937;
  --color-pre-bg: #1c202b;
  --color-pre-text: #d5dce9;
  --color-blockquote-border: #cbd5e1;
  --color-blockquote-bg: rgba(15, 23, 42, 0.025);
  --color-blockquote-text: #475467;
  --color-callout-bg: #f8fafc;
  --color-callout-title: #0f172a;
  --color-callout-body: #334155;
  --color-callout-mix: #ffffff;
  --color-callout-note: #2563eb;
  --color-callout-info: #0891b2;
  --color-callout-tip: #15803d;
  --color-callout-warning: #ca8a04;
  --color-callout-danger: #dc2626;
  --color-callout-muted: #64748b;
  --color-link: #1d4ed8;
  --color-link-hover: #1e40af;
  --color-table-border: #e4e7ec;
  --color-table-header-border: #d0d5dd;
  --color-table-header-from: #f8fafc;
  --color-table-header-to: #f4f6f9;
  --color-table-header-text: #1e293b;
  --color-table-cell: #344054;
  --color-table-row-alt: rgba(15, 23, 42, 0.018);
  --color-table-row-hover: rgba(15, 23, 42, 0.04);
  --color-table-code-bg: #f2f4f7;
  --color-table-code-border: #e4e7ec;
  --color-table-code-text: #1f2937;
  --color-table-shadow: 0 1px 2px rgba(16, 24, 40, 0.04);
  --color-hover: rgba(15, 23, 42, 0.05);
  --color-active: rgba(15, 23, 42, 0.08);
  --color-nav-hover-bg: #f3f4f6;
  --color-nav-active-bg: #eff6ff;
  --color-nav-active-text: #1d4ed8;
  --color-nav-active-bar: #2563eb;
  --color-copy-bg: rgba(255, 255, 255, 0.92);
  --color-success: #15803d;
  --color-success-border: #bbf7d0;
  --color-danger: #b91c1c;
  --color-danger-border: #fecaca;
  --color-danger-soft-bg: #fef2f2;
  --color-danger-soft-text: #dc2626;
  --color-error-panel-text: #991b1b;
  --color-error-panel-bg: linear-gradient(135deg, #fff7f7, #ffffff);
  --color-error-panel-border: #fecaca;
  --color-error-pre-bg: #450a0a;
  --color-hint-shadow: 0 10px 28px rgba(15, 23, 42, 0.12), 0 2px 8px rgba(15, 23, 42, 0.06);
  --color-diagram-fill: #ffffff;
  --mermaid-bg: #ffffff;
  --mermaid-fg: #24292f;
  --mermaid-accent: #0969da;
  --mermaid-line: #57606a;
  --mermaid-muted: #57606a;
  --mermaid-surface: #f6f8fa;
  --mermaid-border: #d0d7de;
  --font-sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", "Noto Sans CJK SC", sans-serif;
  --font-serif: "New York", "Iowan Old Style", "Charter", "Source Serif 4", Georgia, "Songti SC", "STSong", "Noto Serif CJK SC", serif;
  --font-mono: "SF Mono", "JetBrains Mono", "Fira Code", "Cascadia Code", Menlo, Consolas, "PingFang SC", monospace;
  --radius: 8px;
  --radius-lg: 10px;
  --shadow-sm: 0 1px 2px rgba(16, 24, 40, 0.05);
  color-scheme: light;
}

html[data-theme="dark"] {
  /* Soft editorial dark — lifted surfaces, low-glare ink, balanced contrast */
  --color-bg: #181a1f;
  --color-bg-elevated: #20242c;
  --color-text: #d6dae2;
  --color-heading: #eef1f6;
  --color-muted: #98a1b0;
  --color-border: #2e3440;
  --color-code-bg: #242933;
  --color-code-text: #e2e7f0;
  --color-pre-bg: #13161c;
  --color-pre-text: #d6dce8;
  --color-blockquote-border: #4b5568;
  --color-blockquote-bg: rgba(255, 255, 255, 0.028);
  --color-blockquote-text: #b7bfcc;
  --color-callout-bg: #1f232b;
  --color-callout-title: #eaeef5;
  --color-callout-body: #c2c8d4;
  --color-callout-mix: #181a1f;
  --color-callout-note: #7aa2d4;
  --color-callout-info: #6db8c4;
  --color-callout-tip: #7cbc8e;
  --color-callout-warning: #d4a85a;
  --color-callout-danger: #d48484;
  --color-callout-muted: #95a0ae;
  --color-link: #8bb4e8;
  --color-link-hover: #b2cef2;
  --color-table-border: #2e3440;
  --color-table-header-border: #3a4250;
  --color-table-header-from: #222730;
  --color-table-header-to: #20242c;
  --color-table-header-text: #e6eaf2;
  --color-table-cell: #c8ced8;
  --color-table-row-alt: rgba(255, 255, 255, 0.02);
  --color-table-row-hover: rgba(255, 255, 255, 0.045);
  --color-table-code-bg: #262c37;
  --color-table-code-border: #363e4d;
  --color-table-code-text: #dce3ef;
  --color-table-shadow: 0 1px 3px rgba(0, 0, 0, 0.24);
  --color-hover: rgba(255, 255, 255, 0.05);
  --color-active: rgba(255, 255, 255, 0.08);
  --color-nav-hover-bg: #242933;
  --color-nav-active-bg: #283244;
  --color-nav-active-text: #b0c8e6;
  --color-nav-active-bar: #7aa2d4;
  --color-copy-bg: rgba(24, 26, 31, 0.94);
  --color-success: #7cbc8e;
  --color-success-border: #3d5c48;
  --color-danger: #d48484;
  --color-danger-border: #6b3a3a;
  --color-danger-soft-bg: #2c2224;
  --color-danger-soft-text: #e0a8a8;
  --color-error-panel-text: #e0a8a8;
  --color-error-panel-bg: linear-gradient(135deg, #2c2224, #20242c);
  --color-error-panel-border: #6b3a3a;
  --color-error-pre-bg: #1a1214;
  --color-hint-shadow: 0 12px 28px rgba(0, 0, 0, 0.34), 0 2px 6px rgba(0, 0, 0, 0.22);
  --color-diagram-fill: #20242c;
  --mermaid-bg: #181a1f;
  --mermaid-fg: #d6dae2;
  --mermaid-accent: #8bb4e8;
  --mermaid-line: #8e97a6;
  --mermaid-muted: #98a1b0;
  --mermaid-surface: #242933;
  --mermaid-border: #3a4250;
  --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.28);
  color-scheme: dark;
}

html[data-theme="sepia"] {
  /* Warm paper editorial sepia — harmonized for extended reading */
  --color-bg: #fbf5e7;
  --color-bg-elevated: #f4ecdb;
  --color-text: #2c2217;
  --color-heading: #1e160d;
  --color-muted: #7a6852;
  --color-border: #dfd3bc;
  --color-code-bg: #efe6d3;
  --color-code-text: #3a2a19;
  --color-pre-bg: #25201b;
  --color-pre-text: #eae0d0;
  --color-blockquote-border: #cbb99a;
  --color-blockquote-bg: rgba(92, 68, 38, 0.045);
  --color-blockquote-text: #564532;
  --color-callout-bg: #f6eedf;
  --color-callout-title: #23190f;
  --color-callout-body: #473826;
  --color-callout-mix: #fbf5e7;
  --color-callout-note: #8b5a2b;
  --color-callout-info: #2d6f7a;
  --color-callout-tip: #3b7448;
  --color-callout-warning: #b36b16;
  --color-callout-danger: #b43c2f;
  --color-callout-muted: #7a6852;
  --color-link: #8c4a19;
  --color-link-hover: #6e370f;
  --color-table-border: #dfd3bc;
  --color-table-header-border: #cfc0a4;
  --color-table-header-from: #f3ead8;
  --color-table-header-to: #efe4cf;
  --color-table-header-text: #241a0f;
  --color-table-cell: #3b2e1f;
  --color-table-row-alt: rgba(92, 68, 38, 0.03);
  --color-table-row-hover: rgba(92, 68, 38, 0.06);
  --color-table-code-bg: #ece1cb;
  --color-table-code-border: #d8c9ad;
  --color-table-code-text: #3a2a19;
  --color-table-shadow: 0 1px 2px rgba(58, 42, 25, 0.06);
  --color-hover: rgba(74, 53, 28, 0.06);
  --color-active: rgba(74, 53, 28, 0.1);
  --color-nav-hover-bg: #efe6d3;
  --color-nav-active-bg: #eadcc2;
  --color-nav-active-text: #743b11;
  --color-nav-active-bar: #8c4a19;
  --color-copy-bg: rgba(251, 245, 231, 0.94);
  --color-success: #356d42;
  --color-success-border: #b8d3bd;
  --color-danger: #a63429;
  --color-danger-border: #e5b7b1;
  --color-danger-soft-bg: #f8e8e5;
  --color-danger-soft-text: #a63429;
  --color-error-panel-text: #8b281f;
  --color-error-panel-bg: linear-gradient(135deg, #f9ece9, #fbf5e7);
  --color-error-panel-border: #e5b7b1;
  --color-error-pre-bg: #361411;
  --color-hint-shadow: 0 10px 26px rgba(58, 42, 25, 0.14), 0 2px 6px rgba(58, 42, 25, 0.08);
  --color-diagram-fill: #f7efe0;
  --mermaid-bg: #fbf5e7;
  --mermaid-fg: #2c2217;
  --mermaid-accent: #8c4a19;
  --mermaid-line: #7a6852;
  --mermaid-muted: #7a6852;
  --mermaid-surface: #f3ead8;
  --mermaid-border: #d8c9ad;
  --shadow-sm: 0 1px 2px rgba(58, 42, 25, 0.07);
  color-scheme: light;
}

html {
  font-size: 16px;
  -webkit-text-size-adjust: 100%;
}

/* App shell: only sidebar / main / outline scroll — not the page itself. */
html.pagemd-shell,
html.pagemd-shell body {
  height: 100%;
  overflow: hidden;
}

body {
  font-family: var(--font-sans);
  font-size: 1rem;
  line-height: 1.78;
  letter-spacing: -0.004em;
  color: var(--color-text);
  background: var(--color-bg);
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  text-rendering: optimizeLegibility;
  overflow-wrap: break-word;
}

.math-inline svg,
.math-display svg {
  color: var(--color-text);
}

html[data-theme="dark"] .math-inline svg,
html[data-theme="dark"] .math-display svg {
  filter: invert(1) hue-rotate(180deg);
}

html[data-theme="sepia"] .math-inline svg,
html[data-theme="sepia"] .math-display svg {
  opacity: 0.88;
}

.container {
  max-width: 780px;
  margin: 0 auto;
  padding: 2.75rem 2.25rem 4.75rem;
}

.container-with-sidebar {
  max-width: none;
  padding: 0;
  height: 100%;
}

.doc-workspace {
  --leftWidth: clamp(170px, 18vw, 240px);
  --rightWidth: clamp(220px, 20vw, 300px);
  --doc-topbar-height: 2.25rem;
  --doc-chrome-bg: var(--color-bg);
  --doc-chrome-border: var(--color-border);
  --doc-chrome-muted: var(--color-muted);
  height: 100%;
  max-height: 100%;
  display: flex;
  flex-direction: column;
  align-items: stretch;
  overflow: hidden;
  background: var(--color-bg);
}

.doc-topbar {
  flex: 0 0 var(--doc-topbar-height);
  height: var(--doc-topbar-height);
  display: grid;
  grid-template-columns: 4.5rem minmax(0, 1fr) 4.5rem;
  align-items: center;
  gap: 0.35rem;
  padding: 0 0.4rem;
  border-bottom: 1px solid var(--doc-chrome-border);
  background: var(--doc-chrome-bg);
  color: var(--doc-chrome-muted);
  z-index: 40;
}

.doc-topbar-start,
.doc-topbar-end {
  display: flex;
  align-items: center;
  gap: 0.1rem;
  min-width: 0;
}

.doc-topbar-end {
  justify-content: flex-end;
}

.doc-topbar-title {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: center;
  font-size: 0.8125rem;
  font-weight: 500;
  letter-spacing: 0;
  color: var(--color-text);
  opacity: 0.72;
  line-height: 1.2;
}

.doc-topbar-btn {
  appearance: none;
  box-sizing: border-box;
  width: 1.75rem;
  height: 1.75rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--doc-chrome-muted);
  padding: 0;
  cursor: pointer;
  flex: 0 0 auto;
}

.doc-topbar-btn:hover,
.doc-topbar-btn:focus-visible {
  background: var(--color-hover);
  color: var(--color-text);
  outline: none;
}

.doc-topbar-btn[aria-pressed="true"],
.doc-topbar-btn[aria-expanded="true"],
.doc-topbar-btn.is-active {
  color: var(--color-text);
  background: var(--color-active);
}

.doc-topbar-icon {
  width: 15px;
  height: 15px;
  display: block;
}

.doc-theme-icon-sun {
  display: none;
}

html[data-theme="dark"] .doc-theme-icon-moon {
  display: none;
}

html[data-theme="dark"] .doc-theme-icon-sun {
  display: block;
}

.doc-topbar-spacer {
  display: inline-block;
  width: 1.75rem;
  height: 1.75rem;
}

.doc-settings {
  position: relative;
}

.doc-settings-panel {
  position: absolute;
  top: calc(100% + 0.35rem);
  right: 0;
  z-index: 50;
  width: 18rem;
  padding: 0.55rem;
  border: 1px solid var(--doc-chrome-border);
  border-radius: 0.55rem;
  background: var(--doc-chrome-bg);
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.14);
}

.doc-settings-section + .doc-settings-section:not(:empty) {
  margin-top: 0.55rem;
  padding-top: 0.55rem;
  border-top: 1px solid var(--doc-chrome-border);
}

.doc-settings-label {
  margin: 0 0 0.35rem;
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--doc-chrome-muted);
}

.doc-settings-action {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  width: 100%;
  padding: 0.4rem 0.5rem;
  border: 1px solid transparent;
  border-radius: 0.4rem;
  background: transparent;
  color: var(--doc-chrome-muted);
  font: inherit;
  font-size: 0.8125rem;
  text-align: left;
  cursor: pointer;
}

.doc-settings-action:hover,
.doc-settings-action:focus-visible {
  background: color-mix(in srgb, var(--doc-chrome-muted) 12%, transparent);
  color: var(--mermaid-fg);
}

.doc-settings-action .doc-topbar-icon {
  flex: 0 0 auto;
}

input.doc-nav-check[type="checkbox"] {
  display: none;
  flex: 0 0 auto;
  width: 0.85rem;
  height: 0.85rem;
  margin: 0;
  accent-color: var(--color-nav-active-bar);
}

.doc-sidebar.is-exporting input.doc-nav-check[type="checkbox"] {
  display: inline-block;
}

.doc-sidebar.is-exporting {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  padding-bottom: 0.45rem;
}

.doc-sidebar.is-exporting .doc-nav {
  flex: 1 1 auto;
  min-height: 0;
  overflow: auto;
}

.doc-sidebar.is-exporting .doc-nav-copy {
  display: none;
}

.doc-sidebar.is-exporting .doc-nav-link {
  padding-right: 0.72rem;
}

.doc-export-bar {
  display: none;
  flex: 0 0 auto;
  align-items: center;
  gap: 0.5rem;
  margin: 0.4rem 0.15rem 0;
  padding-top: 0.45rem;
  border-top: 1px solid var(--doc-chrome-border);
}

.doc-sidebar.is-exporting .doc-export-bar {
  display: flex;
}

.doc-export-count {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 0.72rem;
  color: var(--color-muted);
}

.doc-export-confirm {
  flex: 0 0 auto;
  border: 0;
  border-radius: 6px;
  background: var(--color-nav-active-bar);
  color: #fff;
  font: inherit;
  font-size: 0.72rem;
  font-weight: 650;
  line-height: 1.2;
  padding: 0.28rem 0.55rem;
  cursor: pointer;
}

.doc-export-confirm:hover,
.doc-export-confirm:focus-visible {
  filter: brightness(1.08);
  outline: none;
}

.doc-export-confirm:disabled {
  opacity: 0.4;
  cursor: default;
  filter: none;
}

.doc-settings-action-text-light {
  display: none;
}

html[data-theme="dark"] [data-theme-toggle] .doc-settings-action-text {
  display: none;
}

html[data-theme="dark"] [data-theme-toggle] .doc-settings-action-text-light {
  display: inline;
}

.mermaid-display[data-mermaid-client] .mermaid,
.mermaid-display .mermaid {
  display: block;
  width: 100%;
  max-width: 100%;
  margin: 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  white-space: pre-wrap;
  overflow: visible;
}

.doc-workspace-body {
  flex: 1 1 auto;
  min-height: 0;
  display: grid;
  grid-template-columns: var(--leftWidth) 8px minmax(0, 1fr) 8px var(--rightWidth);
  align-items: stretch;
  justify-content: center;
  overflow: hidden;
  background: var(--color-bg);
}

html.pagemd-lightbox-open {
  overflow: hidden;
}

.pagemd-lightbox {
  position: fixed;
  inset: 0;
  z-index: 10000;
  display: flex;
  align-items: stretch;
  justify-content: stretch;
  background: color-mix(in srgb, var(--color-bg) 88%, transparent);
  backdrop-filter: blur(10px);
  opacity: 0;
  transition: opacity 140ms ease;
}

.pagemd-lightbox.is-visible {
  opacity: 1;
}

.pagemd-lightbox-viewport {
  position: relative;
  flex: 1 1 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  cursor: grab;
  touch-action: none;
}

.pagemd-lightbox-viewport.is-dragging {
  cursor: grabbing;
}

.pagemd-lightbox-content {
  position: relative;
  flex: 0 0 auto;
  transform: translate3d(0, 0, 0) scale(1);
  transform-origin: center center;
  will-change: transform;
  user-select: none;
  -webkit-user-select: none;
}

.pagemd-lightbox-content svg,
.pagemd-lightbox-content img,
.pagemd-lightbox-raster {
  display: block;
  max-width: none !important;
  max-height: none !important;
  min-width: 0 !important;
  margin: 0;
  background: transparent;
  pointer-events: none;
}

.pagemd-lightbox-content > .diagram-html-display {
  margin: 0;
  overflow: visible;
  max-width: none;
}

.pagemd-lightbox-content .diagram-html-canvas {
  width: max-content;
  max-width: none;
  min-width: 0;
  padding: 0;
}

.pagemd-lightbox-close {
  position: fixed;
  top: 1rem;
  right: 1rem;
  z-index: 10001;
  width: 2.4rem;
  height: 2.4rem;
  border: 1px solid var(--doc-chrome-border);
  border-radius: 999px;
  background: var(--doc-chrome-bg);
  color: var(--color-text);
  font-size: 1.5rem;
  line-height: 1;
  cursor: pointer;
}

.pagemd-lightbox-close:hover,
.pagemd-lightbox-close:focus-visible {
  background: color-mix(in srgb, var(--doc-chrome-muted) 14%, var(--doc-chrome-bg));
}

.pagemd-lightbox-controls {
  position: fixed;
  left: 50%;
  bottom: 1.25rem;
  z-index: 10001;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.35rem 0.45rem;
  border: 1px solid var(--doc-chrome-border);
  border-radius: 999px;
  background: var(--doc-chrome-bg);
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.16);
  user-select: none;
}

.pagemd-lightbox-btn,
.pagemd-lightbox-zoom {
  min-width: 2rem;
  height: 2rem;
  padding: 0 0.55rem;
  border: none;
  border-radius: 999px;
  background: transparent;
  color: var(--color-text);
  font: inherit;
  font-size: 0.95rem;
  cursor: pointer;
}

.pagemd-lightbox-btn:hover,
.pagemd-lightbox-zoom:hover,
.pagemd-lightbox-btn:focus-visible,
.pagemd-lightbox-zoom:focus-visible {
  background: color-mix(in srgb, var(--doc-chrome-muted) 14%, transparent);
}

.pagemd-lightbox-zoom {
  min-width: 3.4rem;
  font-variant-numeric: tabular-nums;
}

@media (min-width: 1200px) {
  .doc-workspace {
    --leftWidth: clamp(200px, 18vw, 260px);
  }
}

@media (min-width: 1600px) {
  .doc-workspace {
    --leftWidth: clamp(220px, 17vw, 300px);
    --rightWidth: clamp(260px, 18vw, 340px);
  }
}

.doc-workspace.outline-hidden .doc-workspace-body {
  /* Right pane is display:none; trailing 0 tracks stay empty. */
  grid-template-columns: var(--leftWidth) 8px minmax(0, 1fr) 0 0;
}

.doc-workspace.nav-hidden .doc-workspace-body {
  /* Left pane is display:none, so remaining children start at column 1. */
  grid-template-columns: minmax(0, 1fr) 8px var(--rightWidth);
}

.doc-workspace.nav-hidden.outline-hidden .doc-workspace-body {
  grid-template-columns: minmax(0, 1fr);
}

.doc-workspace-single .doc-workspace-body {
  grid-template-columns: minmax(0, 1fr) 8px var(--rightWidth);
}

.doc-workspace-single.outline-hidden .doc-workspace-body {
  grid-template-columns: minmax(0, 1fr) 0 0;
}

.doc-workspace-single .doc-sidebar,
.doc-workspace-single .doc-resizer-left,
.doc-workspace-single [data-nav-toggle] {
  display: none;
}

.doc-pane {
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  background: var(--color-bg);
}

.doc-sidebar {
  padding: 0.65rem 0.45rem 1rem;
  border-right: 1px solid var(--doc-chrome-border);
}

.doc-outline {
  padding: 0.65rem 0.45rem 1rem;
  border-left: 1px solid var(--doc-chrome-border);
}

.doc-workspace.outline-hidden .doc-outline,
.doc-workspace.outline-hidden .doc-resizer-right {
  display: none;
}

.doc-workspace.nav-hidden .doc-sidebar,
.doc-workspace.nav-hidden .doc-resizer-left {
  display: none;
}

.doc-pane-header {
  position: static;
  z-index: 1;
  margin: 0;
  padding: 0;
  border-bottom: 0;
  background: transparent;
  backdrop-filter: none;
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--color-muted);
}

.doc-nav {
  display: flex;
  flex-direction: column;
  gap: 0.08rem;
}

.doc-nav-tree {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.08rem;
}

.doc-nav-tree .doc-nav-tree {
  margin: 0.08rem 0 0.12rem;
  padding-left: 0.45rem;
  border-left: 1px solid var(--color-border);
}

.doc-nav-folder.is-collapsed > .doc-nav-tree {
  display: none;
}

.doc-nav-folder-row {
  display: flex;
  align-items: center;
  gap: 0.15rem;
  min-height: 1.45rem;
  padding: 0.08rem 0.2rem 0.08rem 0.05rem;
  border-radius: 8px;
  color: var(--color-muted);
}

.doc-nav-folder-row:hover {
  background: var(--color-hover);
  color: var(--color-text);
}

.doc-nav-folder-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.1rem;
  height: 1.1rem;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: inherit;
  cursor: pointer;
  padding: 0;
  flex: 0 0 auto;
}

.doc-nav-folder-toggle:hover,
.doc-nav-folder-toggle:focus-visible {
  background: var(--color-active);
  outline: none;
}

.doc-nav-folder-chevron {
  display: block;
  width: 0.42rem;
  height: 0.42rem;
  border-right: 1.5px solid currentColor;
  border-bottom: 1.5px solid currentColor;
  transform: rotate(-45deg) translate(-0.04rem, -0.02rem);
  transition: transform 120ms ease;
}

.doc-nav-folder.is-expanded > .doc-nav-folder-row .doc-nav-folder-chevron {
  transform: rotate(45deg) translate(-0.02rem, -0.04rem);
}

.doc-nav-folder-label {
  overflow: hidden;
  min-width: 0;
  font-size: 0.72rem;
  font-weight: 650;
  letter-spacing: 0.02em;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.doc-nav-folder[data-nav-root] > .doc-nav-folder-row .doc-nav-folder-label {
  font-weight: 700;
  color: var(--color-text);
}

.doc-nav-file {
  list-style: none;
}

.doc-nav-row {
  position: relative;
  display: flex;
  align-items: center;
  gap: 0.28rem;
}

.doc-nav-link {
  position: relative;
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  overflow: hidden;
  min-width: 0;
  padding: 0.38rem 2.8rem 0.38rem 0.72rem;
  border-radius: 8px;
  color: var(--color-muted);
  font-size: 0.78rem;
  font-weight: 500;
  line-height: 1.25;
  transition: background 120ms ease, box-shadow 120ms ease;
}

.doc-nav-label {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.doc-nav-link::before {
  content: "";
  position: absolute;
  left: 0.28rem;
  top: 0.45rem;
  bottom: 0.45rem;
  width: 2px;
  border-radius: 999px;
  background: transparent;
  transition: background 120ms ease;
}

.doc-nav-link:hover,
.doc-nav-row:hover .doc-nav-link {
  background: var(--color-nav-hover-bg);
  color: var(--color-text);
  text-decoration: none;
}

.doc-nav-link.is-active {
  background: var(--color-nav-active-bg);
  color: var(--color-nav-active-text);
  font-weight: 650;
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color-nav-active-bar) 22%, transparent);
}

.doc-nav-link.is-active::before {
  background: var(--color-nav-active-bar);
}

.doc-nav-copy {
  position: absolute;
  top: 50%;
  right: 0.35rem;
  transform: translateY(-50%);
  z-index: 1;
  max-width: 2.25rem;
  overflow: hidden;
  border: 1px solid transparent;
  border-radius: 999px;
  background: var(--color-copy-bg);
  color: var(--color-muted);
  cursor: pointer;
  font: inherit;
  font-size: 0.62rem;
  font-weight: 700;
  line-height: 1;
  opacity: 0;
  padding: 0.22rem 0.34rem;
  text-overflow: clip;
  transition: opacity 120ms ease, border-color 120ms ease, background 120ms ease;
  white-space: nowrap;
}

.doc-nav-row:hover .doc-nav-copy,
.doc-nav-copy:focus-visible,
.doc-nav-copy.is-copied,
.doc-nav-copy.is-copy-failed {
  opacity: 1;
}

.doc-nav-copy:hover,
.doc-nav-copy:focus-visible {
  border-color: color-mix(in srgb, var(--color-link) 35%, var(--color-border));
  background: var(--color-bg);
  color: var(--color-link);
  outline: none;
}

.doc-nav-copy.is-copied {
  max-width: none;
  border-color: var(--color-success-border);
  color: var(--color-success);
}

.doc-nav-copy.is-copy-failed {
  max-width: none;
  border-color: var(--color-danger-border);
  color: var(--color-danger);
}

.doc-resizer {
  cursor: col-resize;
  background: transparent;
  transition: background 120ms ease;
}

.doc-resizer:hover,
.doc-resizing .doc-resizer {
  background: color-mix(in srgb, var(--color-link) 28%, transparent);
}

.doc-resizing {
  cursor: col-resize;
  user-select: none;
}

.doc-main {
  width: 100%;
  min-width: 0;
  min-height: 0;
  height: 100%;
  overflow-y: auto;
  overflow-x: hidden;
  background: var(--color-bg);
}

.doc-panel {
  display: none;
  max-width: 980px;
  margin: 0 auto;
  padding: 2rem 3rem 4rem;
}

.doc-panel.is-active {
  display: block;
}

.doc-lazy-placeholder {
  color: var(--color-muted, #64748b);
  font-size: 0.95rem;
  padding: 2rem 0;
}

.doc-outline-list {
  display: none;
}

.doc-outline-list.is-active {
  display: flex;
  flex-direction: column;
  gap: 0.05rem;
}

.doc-outline-link {
  display: block;
  overflow: hidden;
  padding: 0.35rem 0.35rem;
  border-radius: 8px;
  color: var(--color-muted);
  font-size: 0.82rem;
  line-height: 1.35;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.doc-outline-link.depth-2 { padding-left: 0.85rem; }
.doc-outline-link.depth-3 { padding-left: 1.3rem; }
.doc-outline-link.depth-4,
.doc-outline-link.depth-5 { padding-left: 1.75rem; }

.doc-outline-link:hover {
  background: var(--color-nav-hover-bg);
  color: var(--color-link);
  text-decoration: none;
}

.doc-outline-link.is-active {
  background: var(--color-nav-active-bg);
  color: var(--color-nav-active-text);
  font-weight: 700;
}

.doc-outline-empty {
  padding: 0.5rem 0.35rem;
  color: var(--color-muted);
  font-size: 0.82rem;
}

h1, h2, h3, h4, h5, h6 {
  font-weight: 660;
  line-height: 1.32;
  letter-spacing: -0.018em;
  margin-top: 2rem;
  margin-bottom: 0.75rem;
  color: var(--color-heading);
  scroll-margin-top: 1.25rem;
}

h1 {
  font-size: 1.9rem;
  font-weight: 720;
  letter-spacing: -0.025em;
  line-height: 1.25;
  margin-top: 0;
  margin-bottom: 1.1rem;
}

h2 {
  font-size: 1.42rem;
  font-weight: 680;
  margin-top: 2.25rem;
  margin-bottom: 0.72rem;
}

h3 {
  font-size: 1.18rem;
  font-weight: 660;
  margin-top: 1.8rem;
  margin-bottom: 0.58rem;
}

h4 {
  font-size: 1.04rem;
  font-weight: 640;
  margin-top: 1.45rem;
  margin-bottom: 0.45rem;
}

h5 {
  font-size: 0.96rem;
  font-weight: 640;
  margin-top: 1.25rem;
  margin-bottom: 0.4rem;
}

h6 {
  font-size: 0.875rem;
  font-weight: 620;
  letter-spacing: 0.01em;
  color: var(--color-muted);
  margin-top: 1.15rem;
  margin-bottom: 0.35rem;
}

h1 + h2,
h2 + h3,
h3 + h4 {
  margin-top: 0.9rem;
}

p {
  margin-bottom: 1.05rem;
}

p:last-child {
  margin-bottom: 0;
}

a {
  color: var(--color-link);
  text-decoration: none;
  text-underline-offset: 0.18em;
  transition: color 120ms ease;
}
a:hover {
  color: var(--color-link-hover);
  text-decoration: underline;
}

strong { font-weight: 650; color: var(--color-heading); }
em { font-style: italic; }
del { text-decoration: line-through; color: var(--color-muted); }

code {
  font-family: var(--font-mono);
  font-size: 0.86em;
  color: var(--color-code-text);
  background: var(--color-code-bg);
  border: 1px solid color-mix(in srgb, var(--color-border) 82%, transparent);
  border-radius: 5px;
  padding: 0.14em 0.4em;
}

pre {
  background: var(--color-pre-bg);
  color: var(--color-pre-text);
  border: 1px solid color-mix(in srgb, var(--color-border) 65%, transparent);
  border-radius: var(--radius-lg, 10px);
  padding: 1.05rem 1.3rem;
  overflow-x: auto;
  margin: 1.35rem 0;
  font-size: 0.855rem;
  line-height: 1.66;
  box-shadow: var(--shadow-sm);
}

pre code {
  background: none;
  border: none;
  border-radius: 0;
  padding: 0;
  font-size: inherit;
  color: inherit;
}

blockquote {
  border-left: 3px solid var(--color-blockquote-border);
  background: var(--color-blockquote-bg);
  padding: 0.65rem 1.15rem;
  margin: 1.3rem 0;
  border-radius: 0 var(--radius) var(--radius) 0;
  color: var(--color-blockquote-text);
}

blockquote > :last-child,
blockquote p:last-child {
  margin-bottom: 0;
}

.callout {
  --callout-accent: var(--color-callout-note);
  margin: 1.35rem 0;
  border: 1px solid color-mix(in srgb, var(--callout-accent) 22%, var(--color-border));
  border-left: 3.5px solid var(--callout-accent);
  border-radius: var(--radius-lg, 10px);
  background: color-mix(in srgb, var(--callout-accent) 5.5%, var(--color-callout-mix));
  box-shadow: var(--shadow-sm);
  overflow: hidden;
}

.callout-title {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.72rem 1rem 0.3rem;
  color: var(--color-callout-title);
  font-size: 0.94rem;
  font-weight: 660;
  line-height: 1.4;
}

.callout-title::before {
  content: "";
  width: 0.52rem;
  height: 0.52rem;
  border-radius: 999px;
  background: var(--callout-accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--callout-accent) 14%, transparent);
  flex: 0 0 auto;
}

.callout-body {
  padding: 0.2rem 1.05rem 0.82rem 2.02rem;
  color: var(--color-callout-body);
  font-size: 0.955rem;
}

.callout-body > :last-child {
  margin-bottom: 0;
}

.callout-info,
.callout-abstract {
  --callout-accent: var(--color-callout-info);
}

.callout-tip,
.callout-success {
  --callout-accent: var(--color-callout-tip);
}

.callout-warning,
.callout-caution,
.callout-important,
.callout-question {
  --callout-accent: var(--color-callout-warning);
}

.callout-danger,
.callout-failure,
.callout-bug {
  --callout-accent: var(--color-callout-danger);
}

.callout-example,
.callout-quote {
  --callout-accent: var(--color-callout-muted);
}

.md-fold-chevron {
  display: inline-block;
  width: 0.42rem;
  height: 0.42rem;
  margin-right: 0.15rem;
  border-right: 1.6px solid currentColor;
  border-bottom: 1.6px solid currentColor;
  transform: rotate(-45deg);
  transition: transform 140ms ease;
  flex: 0 0 auto;
  opacity: 0.72;
}

.md-details,
details.callout-fold {
  cursor: default;
}

.md-details-summary,
details.callout-fold > .callout-title {
  list-style: none;
  cursor: pointer;
  user-select: none;
}

.md-details-summary::-webkit-details-marker,
details.callout-fold > .callout-title::-webkit-details-marker {
  display: none;
}

.md-details-summary::marker,
details.callout-fold > .callout-title::marker {
  content: "";
}

.md-details[open] > .md-details-summary .md-fold-chevron,
details.callout-fold[open] > .callout-title .md-fold-chevron {
  transform: rotate(45deg);
}

.md-details {
  margin: 1.25rem 0;
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  background: var(--color-bg-elevated);
  box-shadow: var(--shadow-sm);
  overflow: hidden;
}

.md-details-summary {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.7rem 1rem;
  color: var(--color-heading);
  font-weight: 700;
  line-height: 1.4;
}

details.callout-fold:not([open]) > .callout-title {
  padding-bottom: 0.75rem;
}

.md-details-summary:hover {
  background: var(--color-hover);
}

.md-details-body {
  padding: 0 1rem 0.9rem 1.85rem;
  color: var(--color-text);
  border-top: 1px solid var(--color-border);
}

.md-details-body > :first-child {
  margin-top: 0.75rem;
}

.md-details-body > :last-child {
  margin-bottom: 0;
}

ul, ol {
  padding-left: 1.55rem;
  margin-bottom: 1.05rem;
}

ul { list-style-type: disc; }
ol { list-style-type: decimal; }

li {
  margin-bottom: 0.32rem;
  padding-left: 0.15rem;
}

li::marker {
  color: var(--color-muted);
}

li > p {
  margin-bottom: 0.45rem;
}

li > p:last-child {
  margin-bottom: 0;
}

li > ul, li > ol {
  margin-top: 0.32rem;
  margin-bottom: 0;
}

/* Written conventions: [TOC], definition lists, table captions, and the
   inline HTML a document may hold (kbd, mark, sized images). */
nav.toc {
  margin: 1.25rem 0 1.75rem;
  padding: 0.85rem 1.1rem;
  border: 1px solid var(--color-table-border);
  border-radius: var(--radius-lg, 10px);
  background: var(--color-bg-elevated);
  font-size: 0.92rem;
}
nav.toc ul {
  margin: 0;
  padding-left: 1.1rem;
  list-style: none;
}
nav.toc > ul {
  padding-left: 0;
}
nav.toc li {
  margin: 0.22rem 0;
}
nav.toc a {
  text-decoration: none;
}
nav.toc a:hover {
  text-decoration: underline;
}
dl {
  margin: 1.1rem 0;
}
dt {
  font-weight: 650;
  color: var(--color-heading);
  margin-top: 0.8rem;
}
dd {
  margin: 0.22rem 0 0 1.35rem;
  color: var(--color-text);
}
caption {
  caption-side: top;
  padding: 0.55rem 0.9rem;
  text-align: left;
  font-size: 0.85rem;
  color: var(--color-muted);
}
kbd {
  padding: 0.12em 0.42em;
  border: 1px solid var(--color-table-border);
  border-bottom-width: 2px;
  border-radius: 5px;
  background: var(--color-bg-elevated);
  font-family: var(--font-mono);
  font-size: 0.83em;
}
mark {
  padding: 0.04em 0.22em;
  border-radius: 3px;
  background: rgba(245, 198, 48, 0.34);
  color: inherit;
}
img[width],
img[style*="width"] {
  height: auto;
  max-width: 100%;
}

.table-wrap {
  width: fit-content;
  max-width: 100%;
  overflow-x: auto;
  margin: 1.4rem auto;
  border-radius: var(--radius-lg, 10px);
  box-shadow: var(--color-table-shadow);
  border: 1px solid var(--color-table-border);
  background: var(--color-bg-elevated);
}

table {
  display: table;
  width: auto;
  min-width: 0;
  max-width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  font-size: 0.915rem;
  line-height: 1.58;
}

thead {
  background: linear-gradient(180deg, var(--color-table-header-from), var(--color-table-header-to));
}

th {
  font-weight: 650;
  text-align: left;
  padding: 0.65rem 0.95rem;
  border-bottom: 1px solid var(--color-table-header-border);
  white-space: nowrap;
  color: var(--color-table-header-text);
  letter-spacing: 0.005em;
}

td {
  padding: 0.62rem 0.95rem;
  border-bottom: 1px solid var(--color-table-border);
  color: var(--color-table-cell);
  vertical-align: top;
}

td code {
  white-space: nowrap;
  background: var(--color-table-code-bg);
  border-color: var(--color-table-code-border);
  color: var(--color-table-code-text);
}

tr:last-child td {
  border-bottom: none;
}

tbody tr:nth-child(even) {
  background: var(--color-table-row-alt);
}

tbody tr:hover td {
  background: var(--color-table-row-hover);
}

col.left { text-align: left; }
col.right { text-align: right; }
col.center { text-align: center; }

th.left, td.left { text-align: left; }
th.right, td.right { text-align: right; font-variant-numeric: tabular-nums; }
th.center, td.center { text-align: center; }

hr {
  border: none;
  border-top: 1px solid var(--color-border);
  margin: 2.15rem 0;
}

[align="center"],
center {
  text-align: center;
}

[align="right"] {
  text-align: right;
}

[align="left"] {
  text-align: left;
}

img {
  max-width: 100%;
  height: auto;
  border-radius: var(--radius);
  display: block;
  margin: 1.15rem auto;
  cursor: zoom-in;
}

/* Side-by-side images, linked badge strips, and floated images */
p:has(img ~ img) img,
center:has(img ~ img) img,
div:not(.container):has(> img ~ img) > img,
p:has(a > img):has(a ~ a > img) img,
center:has(a > img):has(a ~ a > img) img {
  display: inline-block;
  vertical-align: middle;
  margin: 0.35rem 0.32rem;
}

p:has(img ~ img) {
  text-align: center;
}

p[align="left"]:has(img ~ img) {
  text-align: left;
}

p[align="right"]:has(img ~ img) {
  text-align: right;
}

img[align="left"] {
  float: left;
  margin: 0.25rem 1.15rem 0.75rem 0;
}

img[align="right"] {
  float: right;
  margin: 0.25rem 0 0.75rem 1.15rem;
}

figure {
  margin: 1.65rem auto;
  max-width: 100%;
}

figure > svg {
  display: block;
  max-width: 100%;
  height: auto;
  margin-left: auto;
  margin-right: auto;
}

figure figcaption,
.pagemd-figure figcaption {
  margin-top: 0.55rem;
  text-align: center;
  overflow-wrap: anywhere;
  font-size: 0.86rem;
  line-height: 1.5;
  color: var(--color-muted);
}

.pagemd-figure {
  margin: 1.65rem 0;
  min-width: 0;
}

.math-inline {
  display: inline;
  margin: 0 0.08em;
}

/* Each formula's SVG carries its own em height and baseline drop; this is
   the size of SVGs made before that. */
.math-inline svg {
  height: 1.1em;
  width: auto;
  max-width: none;
  vertical-align: -0.25em;
}

.math-display {
  display: flex;
  justify-content: center;
  align-items: center;
  margin: 1.25rem 0;
  overflow-x: auto;
  padding: 0.35rem 0;
}

.math-display svg {
  height: auto;
  width: auto;
  max-width: 100%;
}

.container svg {
  cursor: zoom-in;
}

.math-inline svg,
.math-display svg,
.doc-topbar svg,
.doc-sidebar svg,
.doc-outline svg {
  cursor: auto;
}

.math-error {
  color: var(--color-danger-soft-text);
  background: var(--color-danger-soft-bg);
  border: 1px solid var(--color-danger-border);
  border-radius: 3px;
  padding: 0.15em 0.4em;
}

.mermaid-display {
  margin: 1.75rem 0;
  padding: 0.75rem 0;
  overflow-x: hidden;
  border: none;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}

/* Bezel SVG tokens follow the document theme, including script-free exports. */
.mermaid-display {
  --bezel-bg: var(--mermaid-bg);
  --bezel-fg: var(--mermaid-fg);
  --bezel-muted: var(--mermaid-muted);
  --bezel-line: var(--mermaid-line);
  --bezel-surface: var(--mermaid-surface);
  --bezel-surface-alt: var(--mermaid-surface);
  --bezel-border: var(--mermaid-border);
  --bezel-accent: var(--mermaid-accent);
}

.mermaid-canvas {
  display: block;
  width: max-content;
  max-width: 80%;
  min-width: 0;
  margin: 0 auto;
  padding: 0.35rem 0;
  border-radius: 0;
  background: transparent;
}

.mermaid-display svg {
  /* Native size by default; JS shrinks only when wider than 80% of the column. */
  display: block;
  max-width: 100%;
  height: auto;
  margin: 0 auto;
}

/* Keep renderer-native fills/strokes; diagram types have different SVG semantics. */

.mermaid-error {
  color: var(--color-error-panel-text);
  background: var(--color-error-panel-bg);
  border-color: var(--color-error-panel-border);
}

.mermaid-error pre {
  margin: 0.75rem 0 0;
  background: var(--color-error-pre-bg);
}

.plantuml-display {
  margin: 1.5rem 0;
  padding: 0;
  overflow-x: auto;
  border: none;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
  text-align: center;
}

.plantuml-canvas {
  min-width: max-content;
  display: flex;
  justify-content: center;
  width: max-content;
  margin: 0 auto;
  padding: 0.75rem;
  border: 1px solid #d0d7de;
  border-radius: 0.5rem;
  background: #ffffff;
}

.plantuml-canvas svg {
  max-width: 100%;
  height: auto;
}

.plantuml-image {
  display: inline-block;
  max-width: 100%;
  height: auto;
  margin: 0;
  border-radius: 0;
  background: transparent;
}

.plantuml-error {
  color: var(--color-error-panel-text);
  background: var(--color-error-panel-bg);
  border-color: var(--color-error-panel-border);
  text-align: left;
}

.plantuml-error pre {
  margin: 0.75rem 0 0;
  background: var(--color-error-pre-bg);
}

.diagram-html-display {
  margin: 1.5rem 0;
  overflow-x: auto;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--color-text);
}

.diagram-html-canvas {
  min-width: 0;
  width: 100%;
  padding: 0.25rem 0;
}

.diagram-html-canvas svg {
  display: block;
  max-width: 100%;
  height: auto;
}

.footnote {
  display: flex;
  flex-flow: row nowrap;
  align-items: baseline;
  gap: 0.55rem;
  width: 100%;
  max-width: 100%;
  box-sizing: border-box;
  font-size: 0.855rem;
  line-height: 1.62;
  color: var(--color-muted);
  border-top: 1px solid color-mix(in srgb, var(--color-border) 85%, transparent);
  margin: 1.75rem 0 0;
  padding: 0.85rem 0 0;
}

.footnote + .footnote {
  border-top: none;
  margin-top: 0.42rem;
  padding-top: 0;
}

/* FootnoteDisplay::Tooltip — definitions stay in DOM for ids/titles, but must not
   reserve layout or inflate scrollHeight (visually-hidden absolute boxes still do). */
.footnote.footnote--tooltip-source {
  display: none !important;
}

.footnote-marker {
  flex-shrink: 0;
  color: var(--color-link);
  font-weight: 600;
}

.footnote-content {
  flex: 1 1 auto;
  min-width: 0;
  overflow-wrap: anywhere;
  word-break: break-word;
}

.footnote-content > :first-child {
  margin-top: 0;
}

.footnote-content > :last-child {
  margin-bottom: 0;
}

.footnote-content p {
  display: block;
  margin: 0;
}

.footnote-content code {
  white-space: normal;
  overflow-wrap: anywhere;
  word-break: break-all;
}

.footnote-ref {
  line-height: 1;
  vertical-align: super;
  font-size: 0.78em;
}

.footnote-ref-link {
  display: inline;
  padding: 0 0.1em;
  color: var(--color-link);
  font-weight: 600;
  text-decoration-line: underline;
  text-decoration-style: dotted;
  text-decoration-color: color-mix(in srgb, var(--color-link) 60%, transparent);
  text-decoration-thickness: 1px;
  text-underline-offset: 0.2em;
  border-radius: 2px;
}

.footnote-ref-link:hover,
.footnote-ref-link:focus-visible {
  color: var(--color-link-hover);
  background: color-mix(in srgb, var(--color-link) 8%, transparent);
  text-decoration-line: underline;
  text-decoration-style: dotted;
  text-decoration-color: var(--color-link-hover);
  outline: none;
}

.footnote-hint {
  --footnote-hint-arrow-left: 50%;
  position: fixed;
  z-index: 10000;
  max-width: min(22rem, calc(100vw - 1.5rem));
  padding: 0.7rem 0.9rem;
  font-size: 0.875rem;
  line-height: 1.55;
  color: var(--color-text);
  background: var(--color-bg-elevated);
  border: 1px solid color-mix(in srgb, var(--color-border) 88%, var(--color-link));
  border-radius: 10px;
  box-shadow: var(--color-hint-shadow);
  pointer-events: none;
  user-select: none;
  opacity: 0;
  transform: translateY(4px);
  transition: opacity 0.16s ease, transform 0.16s ease;
}

.footnote-hint.is-visible {
  opacity: 1;
  transform: translateY(0);
  pointer-events: auto;
  user-select: text;
  cursor: text;
}

.footnote-hint::before {
  content: "";
  position: absolute;
  left: var(--footnote-hint-arrow-left);
  width: 10px;
  height: 10px;
  background: var(--color-bg-elevated);
  border: 1px solid color-mix(in srgb, var(--color-border) 88%, var(--color-link));
  transform: translateX(-50%) rotate(45deg);
}

.footnote-hint.is-above::before {
  bottom: -6px;
  border-top: none;
  border-left: none;
}

.footnote-hint.is-visible.is-above::after {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  bottom: -12px;
  height: 12px;
}

.footnote-hint.is-below::before {
  top: -6px;
  border-bottom: none;
  border-right: none;
}

.footnote-hint.is-visible.is-below::after {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  top: -12px;
  height: 12px;
}

.footnote-hint p {
  margin: 0;
}

.footnote-hint code {
  font-size: 0.85em;
}

.footnote-hint a {
  color: var(--color-link);
}

input[type="checkbox"] {
  vertical-align: middle;
  margin-right: 0.35rem;
}

@media (max-width: 640px) {
  html.pagemd-shell,
  html.pagemd-shell body {
    height: auto;
    overflow: visible;
  }
  .container {
    padding: 1.5rem 1rem 3rem;
  }
  .container-with-sidebar {
    max-width: 100%;
    height: auto;
  }
  .doc-workspace {
    height: auto;
    max-height: none;
    overflow: visible;
  }
  .doc-topbar {
    position: sticky;
    top: 0;
  }
  .doc-workspace-body {
    display: block;
    height: auto;
    overflow: visible;
  }
  .doc-pane {
    position: static;
    height: auto;
    max-height: none;
    border: 1px solid var(--color-border);
    margin: 1rem;
  }
  .doc-outline {
    display: none;
  }
  .doc-resizer {
    display: none;
  }
  .doc-main {
    height: auto;
    overflow: visible;
  }
  .doc-panel {
    max-width: 100%;
    padding: 1.5rem 1rem 3rem;
  }
  .doc-topbar-btn[data-outline-toggle] {
    display: none;
  }
  h1 { font-size: 1.75rem; }
  h2 { font-size: 1.35rem; }
}

@media print {
  .container { max-width: 100%; padding: 0; }
  .doc-workspace { display: block; }
  .doc-topbar,
  .doc-sidebar,
  .doc-outline,
  .doc-resizer,
  .pagemd-lightbox { display: none !important; }
  .doc-main { max-width: none; }
  .doc-panel { display: block; max-width: 100%; padding: 0; }
  .doc-section + .doc-section {
    margin-top: 2rem;
    padding-top: 2rem;
    border-top: 2px solid var(--color-border);
  }
  pre { white-space: pre-wrap; word-break: break-all; }
  a { color: var(--color-text); }
  details.md-details,
  details.callout-fold {
    display: block;
  }
  details.md-details > .md-details-body,
  details.callout-fold > .callout-body {
    display: block !important;
  }
  .md-fold-chevron {
    display: none;
  }
}
"#;
