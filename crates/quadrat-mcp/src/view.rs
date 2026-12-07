//! Composable MCP App HTML view shell: base/fallback/popover CSS, popover controller
//! (`POPOVER_JS`), JSON-RPC 2.0 host bridge (`MCP_BRIDGE_JS`), and ready-to-use view page builder.

use quadrat_ui::{ZOOM_LINES_CSS, ZOOM_LINES_JS};
use serde_json::json;

use crate::{APP_PROTOCOL_VERSION, APP_PROTOCOL_VERSIONS};

/// Base layout rules for rendering charts inside an MCP App iframe.
pub const VIEW_BASE_CSS: &str = r#"
html, body {
  margin: 0;
  width: 100%;
  background: var(--w-bg);
  color: var(--w-text-primary);
  overflow-x: hidden;
}

#view-root {
  width: 100%;
  min-width: 0;
}

.w-spaces {
  width: 100%;
  grid-template-columns: minmax(0, 1fr);
}

.w-space {
  width: 100%;
  max-width: 100%;
  overflow-x: auto;
  scrollbar-width: thin;
}

.w-view-wait {
  margin: 0;
  padding: 10px 12px;
  font-family: var(--w-font-sans);
  color: var(--w-text-secondary);
}

[data-peek-pinned="true"] .w-chart-mark {
  outline: 1px solid var(--w-accent-border);
  outline-offset: 2px;
}
"#;

/// Fallback text container styles used when an MCP App host fails UI protocol or capability
/// negotiation and the iframe degrades to plain text.
pub const FALLBACK_CSS: &str = r#"
.w-view-fallback-text {
  margin: 0 12px 12px;
  padding: 9px 10px;
  border: 1px solid var(--w-border);
  border-radius: var(--w-r-none);
  background: var(--w-surface-1);
  font-family: var(--w-font-mono);
  font-size: 11px;
  line-height: 1.48;
  color: var(--w-text-primary);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
}
"#;

/// Popover styles for instant 1D leaf peek cards (`data-peek` JSON payloads).
pub const POPOVER_CSS: &str = r#"
.w-popover[hidden] {
  display: none;
}

.w-popover {
  position: fixed;
  z-index: 120;
  box-sizing: border-box;
  min-width: 210px;
  max-width: min(340px, calc(100vw - 16px));
  max-height: calc(100vh - 16px);
  overflow-y: auto;
  padding: 9px 11px;
  background: color-mix(in srgb, var(--w-surface-1) 56%, transparent);
  backdrop-filter: blur(8px) saturate(160%);
  -webkit-backdrop-filter: blur(8px) saturate(160%);
  border: 1px solid color-mix(in srgb, var(--w-border-strong) 85%, transparent);
  box-shadow: 0 10px 28px rgba(0, 0, 0, 0.16), inset 0 1px 0 rgba(255, 255, 255, 0.5);
  font-family: var(--w-font-sans);
  font-size: 11.5px;
  line-height: 1.4;
  color: var(--w-text-primary);
  font-variant-numeric: tabular-nums;
}

.w-popover[data-pinned="true"] {
  border-color: var(--w-accent-border);
}

.w-popover-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  padding-bottom: 6px;
  margin-bottom: 6px;
  border-bottom: 1px solid var(--w-border);
}

.w-popover-title-wrap {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.w-popover-subtitle {
  font-size: 10px;
  color: var(--w-text-muted);
}

.w-popover-title {
  font-family: var(--w-font-mono);
  font-size: 11px;
  font-weight: 600;
  color: var(--w-text-strong);
  overflow-wrap: anywhere;
}

.w-popover-head-right {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.w-popover-badge {
  font-family: var(--w-font-mono);
  font-size: 10.5px;
  padding: 1px 5px;
  border: 1px solid var(--w-accent-border);
  color: var(--w-series);
  white-space: nowrap;
}

.w-popover-close {
  all: unset;
  cursor: pointer;
  padding: 0 3px;
  font-size: 13px;
  line-height: 1;
  color: var(--w-text-muted);
}

.w-popover-close:hover {
  color: var(--w-text-strong);
}

.w-popover-rows {
  display: grid;
  grid-template-columns: max-content minmax(0, 1fr);
  column-gap: 12px;
  row-gap: 3px;
  margin: 0;
}

.w-popover-key {
  color: var(--w-text-muted);
  font-size: 11px;
  white-space: nowrap;
}

.w-popover-val {
  margin: 0;
  text-align: right;
  font-family: var(--w-font-mono);
  font-size: 11px;
  color: var(--w-text-primary);
  overflow-wrap: anywhere;
}

.w-popover-val[data-tone="accent"] {
  color: var(--w-series);
  font-weight: 600;
}

.w-popover-val[data-tone="dim"] {
  color: var(--w-text-dim);
}

.w-popover-notes {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-top: 7px;
  padding-top: 6px;
  border-top: 1px solid var(--w-border);
}

.w-popover-note {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.w-popover-note-text {
  font-size: 11px;
  color: var(--w-text-secondary);
  overflow-wrap: anywhere;
}
"#;

/// Composes all shared MCP view stylesheets ([`ZOOM_LINES_CSS`], [`VIEW_BASE_CSS`],
/// [`FALLBACK_CSS`], [`POPOVER_CSS`]).
#[must_use]
pub fn view_styles_css() -> String {
    [ZOOM_LINES_CSS, VIEW_BASE_CSS, FALLBACK_CSS, POPOVER_CSS].join("\n")
}

/// Composable popover controller installing `window.__quadratMcpPopover.attach(rootEl, popEl)`.
///
/// Handles hover preview, click/keyboard (`Enter`/`Space`) pinning on `[data-peek-leaf="true"]`,
/// focus preview, `Escape` / outside-click dismissal, and viewport-clamped positioning.
pub const POPOVER_JS: &str = r#"
(() => {
  if (window.__quadratMcpPopover) return;

  const attach = (root, pop) => {
    let hoverEl = null;
    let pinnedEl = null;
    let hideTimer = null;

    const clearHide = () => {
      if (hideTimer !== null) {
        clearTimeout(hideTimer);
        hideTimer = null;
      }
    };

    const close = () => {
      clearHide();
      if (pinnedEl) {
        pinnedEl.removeAttribute('data-peek-pinned');
        pinnedEl = null;
      }
      hoverEl = null;
      if (pop) {
        pop.hidden = true;
        pop.removeAttribute('data-pinned');
        pop.replaceChildren();
      }
    };

    const place = (anchor) => {
      if (!pop || !anchor || !anchor.isConnected) return;
      const rect = anchor.getBoundingClientRect();
      pop.hidden = false;
      pop.style.visibility = 'hidden';
      pop.style.left = '0px';
      pop.style.top = '0px';
      const vw = document.documentElement.clientWidth || window.innerWidth;
      const vh = document.documentElement.clientHeight || window.innerHeight;
      const popW = pop.offsetWidth;
      const popH = pop.offsetHeight;
      const pad = 8;
      const gap = 6;
      let top;
      let left;
      if (rect.bottom + gap + popH <= vh - pad) {
        top = rect.bottom + gap;
        left = Math.max(pad, Math.min(vw - popW - pad, rect.left));
      } else if (rect.top - gap - popH >= pad) {
        top = rect.top - gap - popH;
        left = Math.max(pad, Math.min(vw - popW - pad, rect.left));
      } else if (rect.right + gap + popW <= vw - pad) {
        left = rect.right + gap;
        top = Math.max(pad, Math.min(vh - popH - pad, rect.top));
      } else if (rect.left - gap - popW >= pad) {
        left = rect.left - gap - popW;
        top = Math.max(pad, Math.min(vh - popH - pad, rect.top));
      } else {
        left = Math.max(pad, Math.min(vw - popW - pad, rect.left));
        top = Math.max(pad, Math.min(vh - popH - pad, rect.bottom + gap));
      }
      pop.style.left = Math.round(left) + 'px';
      pop.style.top = Math.round(top) + 'px';
      pop.style.visibility = 'visible';
    };

    const show = (anchor, pinned) => {
      if (!pop || !anchor) return;
      const raw = anchor.dataset && anchor.dataset.peek;
      if (!raw) return;
      let data;
      try {
        data = JSON.parse(raw);
      } catch {
        return;
      }
      clearHide();
      if (pinnedEl && pinnedEl !== anchor) {
        pinnedEl.removeAttribute('data-peek-pinned');
      }
      if (pinned) {
        pinnedEl = anchor;
        anchor.setAttribute('data-peek-pinned', 'true');
        pop.setAttribute('data-pinned', 'true');
      } else {
        pop.removeAttribute('data-pinned');
      }
      hoverEl = anchor;
      pop.replaceChildren();
      if (data.title || data.badge || pinned) {
        const head = document.createElement('div');
        head.className = 'w-popover-head';
        const titleWrap = document.createElement('div');
        titleWrap.className = 'w-popover-title-wrap';
        if (data.subtitle) {
          const sub = document.createElement('span');
          sub.className = 'w-popover-subtitle';
          sub.textContent = data.subtitle;
          titleWrap.appendChild(sub);
        }
        if (data.title) {
          const t = document.createElement('span');
          t.className = 'w-popover-title';
          t.textContent = data.title;
          titleWrap.appendChild(t);
        }
        head.appendChild(titleWrap);
        const right = document.createElement('div');
        right.className = 'w-popover-head-right';
        if (data.badge) {
          const badge = document.createElement('span');
          badge.className = 'w-popover-badge';
          badge.textContent = data.badge;
          right.appendChild(badge);
        }
        if (pinned) {
          const btn = document.createElement('button');
          btn.type = 'button';
          btn.className = 'w-popover-close';
          btn.setAttribute('aria-label', 'Close');
          btn.textContent = '\u00d7';
          btn.addEventListener('click', (e) => {
            e.stopPropagation();
            close();
          });
          right.appendChild(btn);
        }
        head.appendChild(right);
        pop.appendChild(head);
      }
      if (Array.isArray(data.rows) && data.rows.length) {
        const dl = document.createElement('dl');
        dl.className = 'w-popover-rows';
        for (const pair of data.rows) {
          if (!Array.isArray(pair) || pair.length < 2) continue;
          const dt = document.createElement('dt');
          dt.className = 'w-popover-key';
          dt.textContent = pair[0];
          const dd = document.createElement('dd');
          dd.className = 'w-popover-val';
          if (pair[1] === 'yes') {
            dd.textContent = '\u2713';
            dd.dataset.tone = 'accent';
          } else if (pair[1] === 'no') {
            dd.textContent = '\u00d7';
            dd.dataset.tone = 'dim';
          } else {
            dd.textContent = pair[1];
          }
          dl.appendChild(dt);
          dl.appendChild(dd);
        }
        pop.appendChild(dl);
      }
      if (Array.isArray(data.notes) && data.notes.length) {
        const notes = document.createElement('div');
        notes.className = 'w-popover-notes';
        for (const pair of data.notes) {
          if (!Array.isArray(pair) || pair.length < 2) continue;
          const wrap = document.createElement('div');
          wrap.className = 'w-popover-note';
          const k = document.createElement('span');
          k.className = 'w-popover-key';
          k.textContent = pair[0];
          const v = document.createElement('span');
          v.className = 'w-popover-note-text';
          v.textContent = pair[1];
          wrap.appendChild(k);
          wrap.appendChild(v);
          notes.appendChild(wrap);
        }
        pop.appendChild(notes);
      }
      place(anchor);
    };

    const scheduleHide = () => {
      clearHide();
      hideTimer = setTimeout(() => {
        if (!pinnedEl) close();
      }, 120);
    };

    const togglePin = (anchor) => {
      if (!anchor) return;
      if (pinnedEl === anchor) close();
      else show(anchor, true);
    };

    if (root) {
      root.addEventListener('pointerover', (event) => {
        if (pinnedEl) return;
        const target = event.target && event.target.closest && event.target.closest('[data-peek]');
        if (!target) return;
        clearHide();
        if (target !== hoverEl) show(target, false);
      });

      root.addEventListener('pointerout', (event) => {
        if (pinnedEl || !hoverEl) return;
        const related = event.relatedTarget;
        if (related && (hoverEl.contains(related) || (pop && pop.contains(related)))) return;
        scheduleHide();
      });

      root.addEventListener('focusin', (event) => {
        if (pinnedEl) return;
        const target = event.target && event.target.closest && event.target.closest('[data-peek]');
        if (target) show(target, false);
      });

      root.addEventListener('focusout', (event) => {
        if (pinnedEl) return;
        const related = event.relatedTarget;
        if (related && pop && pop.contains(related)) return;
        scheduleHide();
      });
    }

    if (pop) {
      pop.addEventListener('pointerenter', clearHide);
      pop.addEventListener('pointerleave', () => {
        if (!pinnedEl) scheduleHide();
      });
    }

    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && (pinnedEl || hoverEl)) {
        close();
        return;
      }
      if (event.key === 'Enter' || event.key === ' ') {
        const peekLeaf = event.target && event.target.closest && event.target.closest('[data-peek-leaf="true"]');
        if (peekLeaf) {
          event.preventDefault();
          togglePin(peekLeaf);
        }
      }
    });

    document.addEventListener('click', (event) => {
      if (!pinnedEl) return;
      if (pop && pop.contains(event.target)) return;
      if (pinnedEl.contains(event.target)) return;
      close();
    });

    window.addEventListener('resize', () => {
      if (pinnedEl && pop && !pop.hidden) place(pinnedEl);
    });

    return {
      close,
      show,
      place,
      scheduleHide,
      clearHide,
      togglePin,
      getPinned: () => pinnedEl,
    };
  };

  window.__quadratMcpPopover = { attach };
})();
"#;

/// Composable MCP Apps JSON-RPC 2.0 host bridge installing `window.__quadratMcpBridge.create(opts)`.
///
/// Handles `event.source === window.parent` filtering, `ui/initialize` protocol version and
/// `serverTools` capability validation, capability-gated `openLink` and `report`, `ui/resource-teardown`
/// and `ping` replies, theme/variable syncing, `size-changed` notifications, and `.w-view-fallback-text`
/// degradation when negotiation fails.
pub const MCP_BRIDGE_JS: &str = r#"
(() => {
  if (window.__quadratMcpBridge) return;

  const hasCap = (caps, name) => Boolean(
    caps &&
    typeof caps === 'object' &&
    (caps[name] === true || (caps[name] && typeof caps[name] === 'object'))
  );

  const extractToolResultText = (params) => {
    if (!params || !Array.isArray(params.content)) return '';
    return params.content
      .filter((item) => item && item.type === 'text' && typeof item.text === 'string')
      .map((item) => item.text)
      .join('\n')
      .trim();
  };

  const reason = (error) => {
    if (typeof error === 'string') return error;
    if (error && typeof error.message === 'string') return error.message;
    return String(error);
  };

  const applyTheme = (context) => {
    if (context && (context.theme === 'light' || context.theme === 'dark')) {
      document.documentElement.dataset.theme = context.theme;
      document.documentElement.style.colorScheme = context.theme;
    }
    const vars = context && context.styles && context.styles.variables;
    if (vars && typeof vars === 'object') {
      for (const [k, v] of Object.entries(vars)) {
        if (typeof v === 'string') document.documentElement.style.setProperty(k, v);
      }
    }
  };

  const create = (opts) => {
    const cfg = opts || {};
    const root = cfg.root;
    const PATIENCE_MS = typeof cfg.patienceMs === 'number' ? cfg.patienceMs : 4000;
    const VIEW_PROTOCOL_VERSION = cfg.protocolVersion || '2026-01-26';
    const VIEW_PROTOCOL_VERSIONS =
      Array.isArray(cfg.protocolVersions) && cfg.protocolVersions.length
        ? cfg.protocolVersions
        : [VIEW_PROTOCOL_VERSION];
    const fallbackHint = cfg.fallbackHint || 'Use the assistant text view.';

    const waits = new Map();
    let next = 1;
    let viewState = 'pending';
    let protocolMatched = false;
    let hostCapabilities = {};
    let fallbackReason = '';
    let fallbackText = '';

    const post = (message) => window.parent.postMessage({ jsonrpc: '2.0', ...message }, '*');
    const ask = (method, params) => new Promise((resolve, reject) => {
      const id = next++;
      waits.set(id, { resolve, reject });
      post({ id, method, params });
    });
    const tell = (method, params) => post({ method, params });

    const sized = () => {
      if (!protocolMatched || !root) return;
      const h = typeof cfg.measureHeight === 'function'
        ? cfg.measureHeight()
        : root.getBoundingClientRect().height;
      tell('ui/notifications/size-changed', { height: Math.ceil(h) });
    };

    const say = (text) => {
      if (!root) return;
      if (cfg.prependStatus) {
        let line = root.querySelector && root.querySelector(':scope > .w-view-wait');
        if (!line) {
          line = document.createElement('p');
          line.className = 'w-view-wait';
          if (typeof root.prepend === 'function') root.prepend(line);
          else root.appendChild(line);
        }
        line.textContent = text;
      } else {
        const p = document.createElement('p');
        p.className = 'w-view-wait';
        p.textContent = text;
        root.replaceChildren(p);
      }
      sized();
    };

    const slow = (message) => {
      const timer = setTimeout(() => say(message), PATIENCE_MS);
      return () => clearTimeout(timer);
    };

    const validateHostHandshake = (result) => {
      if (!result || typeof result !== 'object') {
        return {
          ok: false,
          protocolMatched: false,
          reason: 'host returned an empty ui/initialize response',
        };
      }
      const negotiated = result.protocolVersion;
      if (typeof negotiated !== 'string' || !VIEW_PROTOCOL_VERSIONS.includes(negotiated)) {
        const got = typeof negotiated === 'string' && negotiated ? negotiated : 'none';
        return {
          ok: false,
          protocolMatched: false,
          reason: 'host negotiated unsupported UI protocol \'' + got + '\' (expected ' + VIEW_PROTOCOL_VERSIONS.join(', ') + ')',
        };
      }
      const caps = result.hostCapabilities;
      if (!hasCap(caps, 'serverTools')) {
        return {
          ok: false,
          protocolMatched: true,
          reason: "host did not advertise required 'serverTools' capability",
        };
      }
      return { ok: true, protocolMatched: true, hostCapabilities: caps };
    };

    const renderTextFallback = () => {
      if (typeof cfg.onBeforeFallback === 'function') cfg.onBeforeFallback();
      if (!root) return;
      root.replaceChildren();
      const line = document.createElement('p');
      line.className = 'w-view-wait';
      line.setAttribute('data-fallback', 'text');
      line.textContent = fallbackText
        ? 'Interactive view unavailable (' + fallbackReason + '). Showing text view:'
        : 'Interactive view unavailable (' + fallbackReason + '). ' + fallbackHint;
      root.appendChild(line);
      if (fallbackText) {
        const pre = document.createElement('pre');
        pre.className = 'w-view-fallback-text';
        pre.textContent = fallbackText;
        root.appendChild(pre);
      }
      sized();
    };

    const enterTextFallback = (why, hostContext, matched) => {
      viewState = 'fallback';
      protocolMatched = Boolean(matched);
      fallbackReason = why;
      if (hostContext) applyTheme(hostContext);
      renderTextFallback();
    };

    const openLink = (url) => {
      if (viewState === 'ready' && hasCap(hostCapabilities, 'openLinks')) {
        ask('ui/open-link', { url }).catch(() => {});
      }
    };

    const report = (text) => {
      if (viewState === 'ready' && typeof text === 'string' && hasCap(hostCapabilities, 'updateModelContext')) {
        ask('ui/update-model-context', {
          content: [{ type: 'text', text }],
        }).catch(() => {});
      }
    };

    window.addEventListener('message', (event) => {
      if (event.source !== window.parent) return;
      const message = event.data;
      if (!message || message.jsonrpc !== '2.0') return;
      if (message.method === undefined) {
        if (message.id !== undefined && waits.has(message.id)) {
          const wait = waits.get(message.id);
          waits.delete(message.id);
          if (message.error) wait.reject(new Error(reason(message.error)));
          else wait.resolve(message.result);
        }
        return;
      }
      switch (message.method) {
        case 'ui/notifications/host-context-changed':
          applyTheme(message.params);
          break;
        case 'ui/notifications/tool-input':
          if (typeof cfg.onToolInput === 'function') {
            cfg.onToolInput(message.params && message.params.arguments, viewState);
          }
          break;
        case 'ui/notifications/tool-result': {
          const trText = extractToolResultText(message.params);
          if (trText) fallbackText = trText;
          if (viewState === 'fallback') {
            if (trText) renderTextFallback();
            break;
          }
          if (typeof cfg.onToolResult === 'function') {
            cfg.onToolResult(message.params, viewState);
          }
          break;
        }
        case 'ui/resource-teardown':
          if (typeof cfg.onTeardown === 'function') cfg.onTeardown();
          if (message.id !== undefined) post({ id: message.id, result: {} });
          break;
        case 'ping':
          if (message.id !== undefined) post({ id: message.id, result: {} });
          break;
        default:
          if (message.id !== undefined) {
            post({ id: message.id, error: { code: -32601, message: 'Method not found' } });
          }
      }
    });

    const initialize = () => {
      const greeted = slow('Waiting for the host to answer the view.');
      return ask('ui/initialize', {
        protocolVersion: VIEW_PROTOCOL_VERSION,
        appInfo: { name: cfg.appName || 'quadrat-mcp', version: cfg.appVersion || '0' },
        appCapabilities: {},
      }).then((result) => {
        const check = validateHostHandshake(result);
        if (!check.ok) {
          enterTextFallback(check.reason, result && result.hostContext, check.protocolMatched);
          return false;
        }
        viewState = 'ready';
        protocolMatched = true;
        hostCapabilities = check.hostCapabilities;
        applyTheme(result.hostContext);
        tell('ui/notifications/initialized', {});
        sized();
        if (typeof cfg.onReady === 'function') cfg.onReady(result);
        return true;
      }).catch((error) => {
        enterTextFallback('the host refused ui/initialize: ' + reason(error), null, false);
        return false;
      }).finally(greeted);
    };

    return {
      ask,
      tell,
      post,
      theme: applyTheme,
      sized,
      say,
      slow,
      reason,
      hasCap: (name) => hasCap(hostCapabilities, name),
      openLink,
      report,
      validateHostHandshake,
      enterTextFallback,
      renderTextFallback,
      initialize,
      getState: () => viewState,
      isReady: () => viewState === 'ready',
      getCapabilities: () => hostCapabilities,
    };
  };

  window.__quadratMcpBridge = {
    create,
    hasCap,
    extractToolResultText,
    reason,
    applyTheme,
  };
})();
"#;

/// Default MCP view shell script composing [`POPOVER_JS`] and [`MCP_BRIDGE_JS`] for standard
/// single-tool chart/space views configured via `window.__quadratMcpConfig`.
pub const VIEW_SHELL_JS: &str = r#"
(() => {
  const cfg = window.__quadratMcpConfig || {};
  const root = document.getElementById('view-root');
  const pop = document.getElementById('view-popover');
  const popover = window.__quadratMcpPopover.attach(root, pop);

  let pendingDraw = false;
  let open = [];
  let charts = [];
  let extraArgs = {};
  let turn = 0;

  const scheduleZoomLines = () => {
    if (window.__quadratScheduleZoomLines) window.__quadratScheduleZoomLines();
  };

  const applyArgs = (args) => {
    if (!args || typeof args !== 'object') return;
    extraArgs = { ...args };
    delete extraArgs.open;
    delete extraArgs.charts;
    if (Array.isArray(args.open)) {
      open = args.open.filter((id) => typeof id === 'string');
    } else if (args.open !== undefined) {
      open = [];
    }
    if (Array.isArray(args.charts)) {
      charts = args.charts.filter((id) => typeof id === 'string');
    } else if (args.charts !== undefined) {
      charts = [];
    }
  };

  const bridge = window.__quadratMcpBridge.create({
    root,
    protocolVersion: cfg.protocolVersion,
    protocolVersions: cfg.protocolVersions,
    appName: cfg.appName,
    appVersion: cfg.appVersion,
    onBeforeFallback: () => popover.close(),
    onToolInput: (args, state) => {
      applyArgs(args);
      if (state === 'ready') draw(false);
      else if (state === 'pending') pendingDraw = true;
    },
    onToolResult: (params, state) => {
      const sc = params && params.structuredContent;
      if (sc && typeof sc.html === 'string') {
        if (state === 'ready') {
          popover.close();
          root.innerHTML = sc.html;
          bridge.sized();
          scheduleZoomLines();
        } else if (state === 'pending') {
          pendingDraw = true;
        }
      }
    },
    onReady: () => {
      if (pendingDraw) {
        pendingDraw = false;
        draw(false);
      } else {
        setTimeout(() => { if (bridge.isReady() && turn === 0) draw(false); }, 600);
      }
    },
  });

  const draw = (byPress) => {
    if (!bridge.isReady()) {
      if (bridge.getState() === 'pending') pendingDraw = true;
      return;
    }
    const mine = ++turn;
    const stop = bridge.slow('Waiting for the view server.');
    const args = { ...extraArgs, open };
    if (charts.length) args.charts = charts;
    bridge.ask('tools/call', { name: cfg.pageTool, arguments: args }).then((result) => {
      if (mine !== turn) return;
      const sc = result && result.structuredContent;
      if (sc && typeof sc.html === 'string') {
        popover.close();
        root.innerHTML = sc.html;
        bridge.sized();
        scheduleZoomLines();
        if (byPress && typeof sc.said === 'string') {
          bridge.report(sc.said);
        }
      } else if (result && Array.isArray(result.content) && result.content[0] && result.content[0].text) {
        bridge.say(result.content[0].text);
      }
    }).catch((error) => {
      if (mine === turn) bridge.say('Could not render view: ' + bridge.reason(error));
    }).finally(stop);
  };

  document.addEventListener('click', (event) => {
    const link = event.target && event.target.closest && event.target.closest('a[href]');
    if (link) {
      event.preventDefault();
      bridge.openLink(link.href);
      return;
    }
    const peek = event.target && event.target.closest && event.target.closest('[data-peek]');
    if (peek && !event.target.closest('[data-press], [data-branch], [data-opens]')) {
      event.stopPropagation();
      popover.togglePin(peek);
      return;
    }
    const pressed = event.target && event.target.closest && event.target.closest('[data-press], [data-branch], [data-opens]');
    if (!pressed) return;
    popover.close();
    const branchId = pressed.dataset.branch || pressed.dataset.opens;
    const id = branchId ? '+' + branchId : pressed.dataset.press;
    if (!id) return;
    const at = open.indexOf(id);
    if (at < 0) open.push(id);
    else open.splice(at, 1);
    draw(true);
  });

  new ResizeObserver(() => {
    bridge.sized();
    scheduleZoomLines();
  }).observe(root);

  bridge.initialize();
})();
"#;

/// Configuration for building an MCP App HTML view shell via [`render_view_page`].
#[derive(Debug, Clone, Copy)]
pub struct ViewShellConfig<'a> {
    pub title: &'a str,
    pub lang: &'a str,
    pub app_name: &'a str,
    pub app_version: &'a str,
    pub page_tool: &'a str,
    pub css: &'a str,
    pub waiting_text: &'a str,
}

/// Renders a complete MCP App HTML view shell (`text/html;profile=mcp-app`) composing
/// [`ZOOM_LINES_CSS`], [`VIEW_BASE_CSS`], [`FALLBACK_CSS`], [`POPOVER_CSS`], [`ZOOM_LINES_JS`],
/// [`POPOVER_JS`], [`MCP_BRIDGE_JS`], and [`VIEW_SHELL_JS`].
#[must_use]
pub fn render_view_page(config: &ViewShellConfig<'_>) -> String {
    let js_config = escape_inline_json(
        &json!({
            "protocolVersion": APP_PROTOCOL_VERSION,
            "protocolVersions": APP_PROTOCOL_VERSIONS,
            "appName": config.app_name,
            "appVersion": config.app_version,
            "pageTool": config.page_tool,
        })
        .to_string(),
    );
    let title = escape_html(config.title);
    let lang = escape_html(config.lang);
    let waiting = escape_html(config.waiting_text);
    let safe_css = escape_style_content(config.css);
    [
        "<!doctype html>\n<html lang=\"",
        lang.as_str(),
        "\">\n<head>\n<meta charset=\"utf-8\">\n<title>",
        title.as_str(),
        "</title>\n<style>",
        safe_css.as_str(),
        ZOOM_LINES_CSS,
        VIEW_BASE_CSS,
        FALLBACK_CSS,
        POPOVER_CSS,
        "</style>\n</head>\n<body>\n<div id=\"view-root\"><p class=\"w-view-wait\">",
        waiting.as_str(),
        "</p></div>\n<div id=\"view-popover\" class=\"w-popover\" role=\"dialog\" aria-label=\"Details\" hidden></div>\n<script>window.__quadratMcpConfig=",
        js_config.as_str(),
        ";",
        ZOOM_LINES_JS,
        POPOVER_JS,
        MCP_BRIDGE_JS,
        VIEW_SHELL_JS,
        "</script>\n</body>\n</html>\n",
    ]
    .concat()
}

/// Escapes HTML special characters for safe attribute and text interpolation.
#[must_use]
pub fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Escapes `<`, `>`, and `&` inside a serialized JSON literal embedded in an inline `<script>`.
#[must_use]
pub fn escape_inline_json(raw: &str) -> String {
    raw.replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

/// Prevents a closing `</style` sequence (in any ASCII casing) inside caller CSS from breaking
/// out of an HTML `<style>` raw-text element.
#[must_use]
pub fn escape_style_content(css: &str) -> String {
    let bytes = css.as_bytes();
    let needle = b"</style";
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + needle.len() <= bytes.len()
            && bytes[i..i + needle.len()].eq_ignore_ascii_case(needle)
        {
            out.push_str("<\\/");
            out.push_str(&css[i + 2..i + needle.len()]);
            i += needle.len();
        } else if let Some(ch) = css[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use quadrat_ui::{ThemePreset, quadrat_rules_css_for};

    use super::*;

    #[test]
    fn render_view_page_embeds_composable_parts() {
        let css = quadrat_rules_css_for(ThemePreset::Monochrome, true);
        let html = render_view_page(&ViewShellConfig {
            title: "example",
            lang: "ko",
            app_name: "example-app",
            app_version: "0.1.0",
            page_tool: "example_page",
            css: &css,
            waiting_text: "불러오는 중\u{2026}",
        });
        assert!(html.starts_with("<!doctype html>\n<html lang=\"ko\">"));
        assert!(html.contains("<title>example</title>"));
        assert!(html.contains("\"pageTool\":\"example_page\""));
        assert!(html.contains("\"protocolVersion\":\"2026-01-26\""));
        assert!(html.contains("drawZoomLines"));
        assert!(html.contains("__quadratMcpPopover"));
        assert!(html.contains("__quadratMcpBridge"));
        assert!(html.contains("ui/initialize"));
        assert!(html.contains("ui/notifications/size-changed"));
        assert!(html.contains("ui/open-link"));
        assert!(html.contains("word-break: keep-all;"));
        assert!(html.contains("@media print"));
        assert!(html.contains(".w-view-fallback-text"));
        assert!(html.contains("validateHostHandshake"));

        let combined_css = view_styles_css();
        assert!(combined_css.contains(".w-zoom-overlay"));
        assert!(combined_css.contains(".w-view-wait"));
        assert!(combined_css.contains(".w-view-fallback-text"));
        assert!(combined_css.contains(".w-popover"));
    }

    fn run_shell_handshake(
        init_response_json: &str,
        tool_result_text: Option<&str>,
    ) -> serde_json::Value {
        let css = quadrat_rules_css_for(ThemePreset::Monochrome, true);
        let page = render_view_page(&ViewShellConfig {
            title: "example",
            lang: "en",
            app_name: "example-app",
            app_version: "0.1.0",
            page_tool: "example_page",
            css: &css,
            waiting_text: "Loading\u{2026}",
        });
        let Some(script_start) = page.rfind("<script>") else {
            panic!("render_view_page must contain <script>");
        };
        let Some(script_end) = page.rfind("</script>") else {
            panic!("render_view_page must contain </script>");
        };
        let js_body = &page[script_start + "<script>".len()..script_end];
        let tool_result_js = tool_result_text.map_or_else(
            || "null".to_owned(),
            |t| serde_json::to_string(t).unwrap_or_else(|_| "null".to_owned()),
        );
        let harness = format!(
            r#"
const vm = require('node:vm');
const posted = [];
const listeners = {{}};
const makeEl = (tag) => ({{
  tagName: tag.toUpperCase(),
  className: '',
  hidden: false,
  dataset: {{}},
  style: {{ setProperty() {{}} }},
  children: [],
  _text: '',
  _html: '',
  set textContent(v) {{ this._text = String(v); this._html = ''; this.children = []; }},
  get textContent() {{
    if (this._text) return this._text;
    return this.children.map((c) => c.textContent).join('\n');
  }},
  set innerHTML(v) {{ this._html = String(v); this._text = ''; this.children = []; }},
  get innerHTML() {{ return this._html; }},
  appendChild(child) {{ this.children.push(child); return child; }},
  replaceChildren(...items) {{ this.children = items; this._text = ''; this._html = ''; }},
  querySelector() {{ return null; }},
  querySelectorAll() {{ return []; }},
  getBoundingClientRect() {{ return {{ height: 100, width: 400, top: 0, left: 0, bottom: 100, right: 400 }}; }},
  setAttribute(k, v) {{ if (k.startsWith('data-')) this.dataset[k.slice(5)] = String(v); }},
  removeAttribute(k) {{ if (k.startsWith('data-')) delete this.dataset[k.slice(5)]; }},
  addEventListener() {{}},
  contains() {{ return false; }},
}});
const root = makeEl('div');
const pop = makeEl('div');
pop.hidden = true;
const docEl = {{ dataset: {{}}, style: {{ colorScheme: '', setProperty() {{}} }}, clientWidth: 800, clientHeight: 600 }};
const parentWin = {{
  postMessage(msg) {{
    posted.push(msg);
    if (msg.method === 'ui/initialize' && msg.id !== undefined) {{
      Promise.resolve().then(() => {{
        const reply = {init_response_json};
        for (const fn of (listeners.message || [])) {{
          fn({{ source: parentWin, data: {{ jsonrpc: '2.0', id: msg.id, ...reply }} }});
        }}
        const trText = {tool_result_js};
        if (trText !== null) {{
          for (const fn of (listeners.message || [])) {{
            fn({{
              source: parentWin,
              data: {{
                jsonrpc: '2.0',
                method: 'ui/notifications/tool-result',
                params: {{ content: [{{ type: 'text', text: trText }}] }},
              }},
            }});
          }}
        }}
      }});
    }}
  }},
}};
const timers = [];
const sandbox = {{
  window: null,
  document: {{
    documentElement: docEl,
    readyState: 'complete',
    body: root,
    getElementById(id) {{
      if (id === 'view-root') return root;
      if (id === 'view-popover') return pop;
      return null;
    }},
    querySelectorAll() {{ return []; }},
    createElement: makeEl,
    addEventListener() {{}},
  }},
  MutationObserver: class {{ observe() {{}} takeRecords() {{ return []; }} }},
  ResizeObserver: class {{ observe() {{}} }},
  setTimeout(fn, ms) {{ const t = {{ fn, ms, cleared: false }}; timers.push(t); return t; }},
  clearTimeout(t) {{ if (t) t.cleared = true; }},
  Promise,
  Map,
  Set,
  Array,
  Object,
  JSON,
  Error,
  Math,
  String,
  Boolean,
}};
sandbox.window = {{
  parent: parentWin,
  innerWidth: 800,
  innerHeight: 600,
  addEventListener(type, fn) {{ (listeners[type] = listeners[type] || []).push(fn); }},
}};
vm.runInNewContext({js_literal}, sandbox);
Promise.resolve()
  .then(() => Promise.resolve())
  .then(() => Promise.resolve())
  .then(() => {{
    for (const t of timers) {{
      if (!t.cleared && t.ms <= 1000) t.fn();
    }}
  }})
  .then(() => Promise.resolve())
  .then(() => {{
    process.stdout.write(JSON.stringify({{
      posted,
      rootText: root.textContent,
      theme: docEl.dataset.theme || null,
    }}));
  }});
"#,
            js_literal = serde_json::to_string(js_body).unwrap_or_else(|_| "\"\"".to_owned()),
        );
        let Ok(output) = std::process::Command::new("node")
            .arg("-e")
            .arg(&harness)
            .output()
        else {
            panic!("node must be available to execute VIEW_SHELL_JS handshake test");
        };
        assert!(
            output.status.success(),
            "node harness failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        match serde_json::from_str::<serde_json::Value>(&stdout) {
            Ok(v) => v,
            Err(err) => panic!("invalid harness JSON ({err}): {stdout}"),
        }
    }

    #[test]
    fn shell_rejects_mismatched_ui_protocol_and_falls_back_to_text() {
        let mismatch = run_shell_handshake(
            r#"{"result":{"protocolVersion":"2025-11-25","hostCapabilities":{"serverTools":{}},"hostContext":{"theme":"dark"}}}"#,
            Some("FALLBACK TEXT"),
        );
        let methods: Vec<&str> = mismatch["posted"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.get("method").and_then(serde_json::Value::as_str))
            .collect();
        assert!(!methods.contains(&"ui/notifications/initialized"));
        assert!(!methods.contains(&"tools/call"));
        assert!(!methods.contains(&"ui/notifications/size-changed"));
        let root_text = mismatch["rootText"].as_str().unwrap_or("");
        assert!(root_text.contains("FALLBACK TEXT"), "{root_text}");
        assert!(root_text.contains("2025-11-25"), "{root_text}");
    }

    #[test]
    fn shell_rejects_missing_server_tools_capability_and_falls_back_to_text() {
        let missing_cap = run_shell_handshake(
            r#"{"result":{"protocolVersion":"2026-01-26","hostCapabilities":{},"hostContext":{"theme":"light"}}}"#,
            Some("FALLBACK TEXT"),
        );
        let methods: Vec<&str> = missing_cap["posted"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.get("method").and_then(serde_json::Value::as_str))
            .collect();
        assert!(!methods.contains(&"ui/notifications/initialized"));
        assert!(!methods.contains(&"tools/call"));
        let root_text = missing_cap["rootText"].as_str().unwrap_or("");
        assert!(root_text.contains("FALLBACK TEXT"), "{root_text}");
        assert!(root_text.contains("serverTools"), "{root_text}");
    }

    #[test]
    fn shell_accepts_compatible_ui_protocol_and_capabilities() {
        let ok = run_shell_handshake(
            r#"{"result":{"protocolVersion":"2026-01-26","hostCapabilities":{"serverTools":{},"updateModelContext":{"text":{}}},"hostContext":{"theme":"dark"}}}"#,
            Some("FALLBACK TEXT"),
        );
        let methods: Vec<&str> = ok["posted"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.get("method").and_then(serde_json::Value::as_str))
            .collect();
        assert!(methods.contains(&"ui/notifications/initialized"));
        assert!(methods.contains(&"tools/call"));
        assert_eq!(ok["theme"], "dark");
    }

    #[test]
    fn render_view_page_escapes_script_and_style_breakouts() {
        let html = render_view_page(&ViewShellConfig {
            title: "A & <B>",
            lang: "en\" x=\"1",
            app_name: "</script><img onerror=1>",
            app_version: "0.1.0",
            page_tool: "tool</script>name",
            css: "body {}</StYlE><script>alert(1)</script>",
            waiting_text: "Wait <now>",
        });
        assert!(
            !html.contains("</script><img") && !html.contains("tool</script>"),
            "js_config must escape closing script tags: {html}"
        );
        assert_eq!(
            html.to_ascii_lowercase().matches("</style").count(),
            1,
            "config.css must not close the <style> block prematurely: {html}"
        );
        assert!(
            !html.contains("</StYlE>"),
            "config.css must escape closing style tags: {html}"
        );
        assert!(html.contains("<title>A &amp; &lt;B&gt;</title>"), "{html}");
        assert!(
            html.contains("<html lang=\"en&quot; x=&quot;1\">"),
            "{html}"
        );
    }

    #[test]
    fn every_mcp_stylesheet_obeys_chart_ui_invariants() {
        let sheets = [
            ("VIEW_BASE_CSS", VIEW_BASE_CSS),
            ("FALLBACK_CSS", FALLBACK_CSS),
            ("POPOVER_CSS", POPOVER_CSS),
        ];
        for (name, css) in sheets {
            assert!(
                !css.contains("text-transform"),
                "{name} re-cases its text via text-transform"
            );
            for sign in ["positive", "negative"] {
                let selector = format!("[data-dir=\"{sign}\"]");
                assert!(
                    !css.contains(&selector),
                    "{name} styles an amount by its sign ({selector})"
                );
            }
            for line in css.lines() {
                if let Some(rest) = line.trim().strip_prefix("border-radius:") {
                    let value = rest.trim().trim_end_matches(';').trim();
                    assert!(
                        value == "50%" || (value.starts_with("var(--w-r-") && value.ends_with(')')),
                        "{name} has a corner radius that is not a token: '{value}'"
                    );
                }
            }
            let mut rest = css;
            while let Some(at) = rest.find("var(--w-") {
                let after = &rest[at + "var(".len()..];
                let end = after.find([')', ',', ' ']).unwrap_or(after.len());
                let token = &after[..end];
                assert!(
                    quadrat_ui::THEME_CSS.contains(&format!("{token}:")),
                    "{name} references unknown token {token} in THEME_CSS"
                );
                assert!(
                    quadrat_ui::MONOCHROME_THEME_CSS.contains(&format!("{token}:")),
                    "{name} references unknown token {token} in MONOCHROME_THEME_CSS"
                );
                rest = &after[end..];
            }
        }
    }

    #[test]
    fn shell_ignores_messages_from_foreign_source() {
        let css = quadrat_rules_css_for(ThemePreset::Monochrome, true);
        let page = render_view_page(&ViewShellConfig {
            title: "example",
            lang: "en",
            app_name: "example-app",
            app_version: "0.1.0",
            page_tool: "example_page",
            css: &css,
            waiting_text: "Loading\u{2026}",
        });
        let Some(script_start) = page.rfind("<script>") else {
            panic!("render_view_page must contain <script>");
        };
        let Some(script_end) = page.rfind("</script>") else {
            panic!("render_view_page must contain </script>");
        };
        let js_body = &page[script_start + "<script>".len()..script_end];
        let harness = format!(
            r#"
const vm = require('node:vm');
const listeners = {{}};
const makeEl = (tag) => ({{
  tagName: tag.toUpperCase(),
  className: '',
  hidden: false,
  dataset: {{}},
  style: {{ setProperty() {{}} }},
  children: [],
  _html: '',
  set textContent(v) {{ this._text = String(v); }},
  get textContent() {{ return this._text || ''; }},
  set innerHTML(v) {{ this._html = String(v); }},
  get innerHTML() {{ return this._html; }},
  appendChild(c) {{ this.children.push(c); return c; }},
  replaceChildren(...items) {{ this.children = items; }},
  querySelector() {{ return null; }},
  querySelectorAll() {{ return []; }},
  getBoundingClientRect() {{ return {{ height: 100, width: 400, top: 0, left: 0, bottom: 100, right: 400 }}; }},
  setAttribute(k, v) {{ if (k.startsWith('data-')) this.dataset[k.slice(5)] = String(v); }},
  removeAttribute(k) {{ if (k.startsWith('data-')) delete this.dataset[k.slice(5)]; }},
  addEventListener() {{}},
  contains() {{ return false; }},
}});
const root = makeEl('div');
const pop = makeEl('div');
pop.hidden = true;
const docEl = {{ dataset: {{}}, style: {{ colorScheme: '', setProperty() {{}} }}, clientWidth: 800, clientHeight: 600 }};
const parentWin = {{
  postMessage(msg) {{
    if (msg.method === 'ui/initialize' && msg.id !== undefined) {{
      Promise.resolve().then(() => {{
        for (const fn of (listeners.message || [])) {{
          fn({{
            source: parentWin,
            data: {{
              jsonrpc: '2.0',
              id: msg.id,
              result: {{ protocolVersion: '2026-01-26', hostCapabilities: {{ serverTools: {{}} }}, hostContext: {{ theme: 'dark' }} }},
            }},
          }});
        }}
        Promise.resolve().then(() => {{
          const foreignWin = {{}};
          for (const fn of (listeners.message || [])) {{
            fn({{
              source: foreignWin,
              data: {{
                jsonrpc: '2.0',
                method: 'ui/notifications/tool-result',
                params: {{ structuredContent: {{ html: '<p>INJECTED</p>' }} }},
              }},
            }});
          }}
        }});
      }});
    }}
  }},
}};
const sandbox = {{
  window: null,
  document: {{
    documentElement: docEl,
    readyState: 'complete',
    body: root,
    getElementById(id) {{ return id === 'view-root' ? root : id === 'view-popover' ? pop : null; }},
    querySelectorAll() {{ return []; }},
    createElement: makeEl,
    addEventListener() {{}},
  }},
  MutationObserver: class {{ observe() {{}} takeRecords() {{ return []; }} }},
  ResizeObserver: class {{ observe() {{}} }},
  setTimeout() {{ return 1; }},
  clearTimeout() {{}},
  Promise, Map, Set, Array, Object, JSON, Error, Math, String, Boolean,
}};
sandbox.window = {{
  parent: parentWin,
  innerWidth: 800,
  innerHeight: 600,
  addEventListener(type, fn) {{ (listeners[type] = listeners[type] || []).push(fn); }},
}};
vm.runInNewContext({js_literal}, sandbox);
Promise.resolve()
  .then(() => Promise.resolve())
  .then(() => Promise.resolve())
  .then(() => {{
    process.stdout.write(JSON.stringify({{ rootHtml: root.innerHTML }}));
  }});
"#,
            js_literal = serde_json::to_string(js_body).unwrap_or_else(|_| "\"\"".to_owned()),
        );
        let Ok(output) = std::process::Command::new("node")
            .arg("-e")
            .arg(&harness)
            .output()
        else {
            panic!("node must be available");
        };
        assert!(
            output.status.success(),
            "node harness failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
            panic!("invalid JSON: {}", String::from_utf8_lossy(&output.stdout));
        };
        assert_eq!(parsed["rootHtml"], "");
    }

    #[test]
    fn shell_toggles_peek_popover_via_enter_space_and_escape() {
        let css = quadrat_rules_css_for(ThemePreset::Monochrome, true);
        let page = render_view_page(&ViewShellConfig {
            title: "example",
            lang: "en",
            app_name: "example-app",
            app_version: "0.1.0",
            page_tool: "example_page",
            css: &css,
            waiting_text: "Loading\u{2026}",
        });
        let Some(script_start) = page.rfind("<script>") else {
            panic!("render_view_page must contain <script>");
        };
        let Some(script_end) = page.rfind("</script>") else {
            panic!("render_view_page must contain </script>");
        };
        let js_body = &page[script_start + "<script>".len()..script_end];
        let harness = format!(
            r#"
const vm = require('node:vm');
const docListeners = {{}};
const makeEl = (tag) => ({{
  tagName: tag.toUpperCase(),
  className: '',
  hidden: false,
  isConnected: true,
  offsetWidth: 200,
  offsetHeight: 80,
  dataset: {{}},
  style: {{ setProperty() {{}} }},
  children: [],
  appendChild(c) {{ this.children.push(c); return c; }},
  replaceChildren(...items) {{ this.children = items; }},
  querySelector() {{ return null; }},
  querySelectorAll() {{ return []; }},
  getBoundingClientRect() {{ return {{ height: 20, width: 20, top: 10, left: 10, bottom: 30, right: 30 }}; }},
  setAttribute(k, v) {{ if (k.startsWith('data-')) this.dataset[k.slice(5)] = String(v); }},
  removeAttribute(k) {{ if (k.startsWith('data-')) delete this.dataset[k.slice(5)]; }},
  addEventListener() {{}},
  contains() {{ return false; }},
  closest(sel) {{
    if (sel.includes('data-peek-leaf') && this.dataset['peek-leaf'] === 'true') return this;
    if (sel.includes('data-peek') && this.dataset.peek) return this;
    return null;
  }},
}});
const root = makeEl('div');
const pop = makeEl('div');
pop.hidden = true;
const leaf = makeEl('span');
leaf.dataset.peek = JSON.stringify({{ title: 'Item 1', rows: [['K', 'V']] }});
leaf.dataset['peek-leaf'] = 'true';
const docEl = {{ dataset: {{}}, style: {{ colorScheme: '', setProperty() {{}} }}, clientWidth: 800, clientHeight: 600 }};
const parentWin = {{ postMessage() {{}} }};
const sandbox = {{
  window: null,
  document: {{
    documentElement: docEl,
    readyState: 'complete',
    body: root,
    getElementById(id) {{ return id === 'view-root' ? root : id === 'view-popover' ? pop : null; }},
    querySelectorAll() {{ return []; }},
    createElement: makeEl,
    addEventListener(type, fn) {{ (docListeners[type] = docListeners[type] || []).push(fn); }},
  }},
  MutationObserver: class {{ observe() {{}} takeRecords() {{ return []; }} }},
  ResizeObserver: class {{ observe() {{}} }},
  setTimeout() {{ return 1; }},
  clearTimeout() {{}},
  Promise, Map, Set, Array, Object, JSON, Error, Math, String, Boolean,
}};
sandbox.window = {{
  parent: parentWin,
  innerWidth: 800,
  innerHeight: 600,
  addEventListener() {{}},
}};
vm.runInNewContext({js_literal}, sandbox);
const fireKey = (key, target) => {{
  let prevented = false;
  for (const fn of (docListeners.keydown || [])) {{
    fn({{ key, target, preventDefault() {{ prevented = true; }} }});
  }}
  return prevented;
}};
const enterPrevented = fireKey('Enter', leaf);
const afterEnter = {{ hidden: pop.hidden, pinned: pop.dataset.pinned || null, leafPinned: leaf.dataset['peek-pinned'] || null, prevented: enterPrevented }};
const spaceTogglePrevented = fireKey(' ', leaf);
const afterSpaceToggle = {{ hidden: pop.hidden, pinned: pop.dataset.pinned || null, prevented: spaceTogglePrevented }};
fireKey(' ', leaf);
const afterSpaceOpen = {{ hidden: pop.hidden, pinned: pop.dataset.pinned || null }};
fireKey('Escape', leaf);
const afterEscape = {{ hidden: pop.hidden, pinned: pop.dataset.pinned || null }};
process.stdout.write(JSON.stringify({{ afterEnter, afterSpaceToggle, afterSpaceOpen, afterEscape }}));
"#,
            js_literal = serde_json::to_string(js_body).unwrap_or_else(|_| "\"\"".to_owned()),
        );
        let Ok(output) = std::process::Command::new("node")
            .arg("-e")
            .arg(&harness)
            .output()
        else {
            panic!("node must be available");
        };
        assert!(
            output.status.success(),
            "node harness failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
            panic!("invalid JSON: {}", String::from_utf8_lossy(&output.stdout));
        };
        assert_eq!(parsed["afterEnter"]["hidden"], false);
        assert_eq!(parsed["afterEnter"]["pinned"], "true");
        assert_eq!(parsed["afterEnter"]["leafPinned"], "true");
        assert_eq!(parsed["afterEnter"]["prevented"], true);
        assert_eq!(parsed["afterSpaceToggle"]["hidden"], true);
        assert_eq!(parsed["afterSpaceToggle"]["prevented"], true);
        assert_eq!(parsed["afterSpaceOpen"]["hidden"], false);
        assert_eq!(parsed["afterEscape"]["hidden"], true);
    }

    #[test]
    fn composable_bridge_supports_custom_hooks_teardown_ping_and_capability_gating() {
        let combined = format!(
            "{POPOVER_JS}\n{MCP_BRIDGE_JS}\n{}",
            r#"
const root = document.getElementById('custom-root');
const pop = document.getElementById('custom-pop');
const popover = window.__quadratMcpPopover.attach(root, pop);
let tornDown = false;
const bridge = window.__quadratMcpBridge.create({
  root,
  appName: 'custom-host',
  appVersion: '1.0.0',
  measureHeight: () => 250,
  onBeforeFallback: () => popover.close(),
  onTeardown: () => { tornDown = true; },
  onReady: () => {
    bridge.openLink('https://example.com/blocked');
    bridge.report('context update');
  },
});
bridge.initialize();
window.__testState = () => ({ tornDown, ready: bridge.isReady() });
"#
        );
        let harness = format!(
            r#"
const vm = require('node:vm');
const posted = [];
const listeners = {{}};
const makeEl = () => ({{
  hidden: false,
  dataset: {{}},
  style: {{ setProperty() {{}} }},
  children: [],
  appendChild(c) {{ this.children.push(c); return c; }},
  replaceChildren(...items) {{ this.children = items; }},
  getBoundingClientRect() {{ return {{ height: 100, width: 300, top: 0, left: 0, bottom: 100, right: 300 }}; }},
  setAttribute() {{}},
  removeAttribute() {{}},
  addEventListener() {{}},
  contains() {{ return false; }},
}});
const root = makeEl();
const pop = makeEl();
pop.hidden = true;
const parentWin = {{
  postMessage(msg) {{
    posted.push(msg);
    if (msg.method === 'ui/initialize' && msg.id !== undefined) {{
      Promise.resolve().then(() => {{
        for (const fn of (listeners.message || [])) {{
          fn({{
            source: parentWin,
            data: {{
              jsonrpc: '2.0',
              id: msg.id,
              result: {{
                protocolVersion: '2026-01-26',
                hostCapabilities: {{ serverTools: {{}}, updateModelContext: {{ text: {{}} }} }},
              }},
            }},
          }});
          fn({{ source: parentWin, data: {{ jsonrpc: '2.0', id: 90, method: 'ping' }} }});
          fn({{ source: parentWin, data: {{ jsonrpc: '2.0', id: 91, method: 'ui/resource-teardown' }} }});
          fn({{ source: parentWin, data: {{ jsonrpc: '2.0', id: 92, method: 'unknown/method' }} }});
        }}
      }});
    }}
  }},
}};
const sandbox = {{
  window: null,
  document: {{
    documentElement: {{ dataset: {{}}, style: {{ colorScheme: '', setProperty() {{}} }}, clientWidth: 800, clientHeight: 600 }},
    getElementById(id) {{ return id === 'custom-root' ? root : id === 'custom-pop' ? pop : null; }},
    createElement: makeEl,
    addEventListener() {{}},
  }},
  setTimeout() {{ return 1; }},
  clearTimeout() {{}},
  Promise, Map, Set, Array, Object, JSON, Error, Math, String, Boolean,
}};
sandbox.window = {{
  parent: parentWin,
  innerWidth: 800,
  innerHeight: 600,
  addEventListener(type, fn) {{ (listeners[type] = listeners[type] || []).push(fn); }},
}};
vm.runInNewContext({js_literal}, sandbox);
Promise.resolve()
  .then(() => Promise.resolve())
  .then(() => Promise.resolve())
  .then(() => {{
    process.stdout.write(JSON.stringify({{ posted, state: sandbox.window.__testState() }}));
  }});
"#,
            js_literal = serde_json::to_string(&combined).unwrap_or_else(|_| "\"\"".to_owned()),
        );
        let Ok(output) = std::process::Command::new("node")
            .arg("-e")
            .arg(&harness)
            .output()
        else {
            panic!("node must be available");
        };
        assert!(
            output.status.success(),
            "node harness failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
            panic!("invalid JSON: {}", String::from_utf8_lossy(&output.stdout));
        };
        assert_eq!(parsed["state"]["ready"], true);
        assert_eq!(parsed["state"]["tornDown"], true);
        let posted = parsed["posted"].as_array().cloned().unwrap_or_default();
        // Custom measureHeight() = 250 reported in size-changed
        assert!(posted.iter().any(|m| {
            m["method"] == "ui/notifications/size-changed" && m["params"]["height"] == 250
        }));
        // updateModelContext allowed (capability present); openLinks blocked (capability absent)
        assert!(
            posted
                .iter()
                .any(|m| m["method"] == "ui/update-model-context")
        );
        assert!(!posted.iter().any(|m| m["method"] == "ui/open-link"));
        // ping (90), teardown (91), unknown method (-32601 on 92)
        assert!(
            posted
                .iter()
                .any(|m| m["id"] == 90 && m["result"].is_object())
        );
        assert!(
            posted
                .iter()
                .any(|m| m["id"] == 91 && m["result"].is_object())
        );
        assert!(
            posted
                .iter()
                .any(|m| m["id"] == 92 && m["error"]["code"] == -32601)
        );
    }
}
