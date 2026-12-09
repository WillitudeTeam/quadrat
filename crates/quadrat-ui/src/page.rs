//! Standalone HTML page rendering for a single chart and optical zoom-projection connectors.

#[cfg(feature = "ssr")]
use dioxus::prelude::*;
#[cfg(feature = "ssr")]
use quadrat_core::{ChartModel, SpaceModel};

#[cfg(feature = "ssr")]
use crate::chart::Spaces;
#[cfg(feature = "ssr")]
use crate::theme::ThemePreference;

/// Outer page container styles for standalone static chart pages rendered by [`chart_page`].
pub const PAGE_CSS: &str = r#"
.w-page {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px 12px 12px;
  min-width: 0;
  font-family: var(--w-font-sans);
  color: var(--w-text-primary);
  font-variant-numeric: tabular-nums;
}
"#;

/// Styles for the SVG optical zoom-projection rays that link an unfolded small mark to the
/// floating frosted-glass chart/block popover(s) opened near it.
pub const ZOOM_LINES_CSS: &str = r#"
.w-space {
  position: relative;
}

.w-space[data-zoom-active="true"] {
  z-index: 20;
}

.w-zoom-overlay {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  z-index: 25;
  overflow: visible;
}

.w-zoom-beam {
  fill: var(--w-accent-border);
  fill-opacity: 0.08;
  stroke: none;
}

.w-zoom-ray {
  stroke: var(--w-accent-border);
  stroke-width: 1;
  stroke-linecap: round;
  stroke-opacity: 0.85;
  fill: none;
  vector-effect: non-scaling-stroke;
}

.w-zoom-ray-soft {
  stroke: var(--w-accent-border);
  stroke-width: 1;
  stroke-opacity: 0.55;
  stroke-dasharray: 3 2;
  fill: none;
  vector-effect: non-scaling-stroke;
}

.w-zoom-src {
  fill: none;
  stroke: var(--w-accent-border);
  stroke-width: 1;
  stroke-opacity: 1;
  vector-effect: non-scaling-stroke;
}

@media print {
  .w-zoom-overlay {
    display: none;
  }
}
"#;

/// Client script that positions floating frosted-glass unfold popovers and draws optical
/// zoom-projection connectors between each unfolded source mark and its floating card(s)
/// inside every `.w-space`. Safe to include in `<head>`.
pub const ZOOM_LINES_JS: &str = r#"
(() => {
  if (window.__quadratZoomLinesInstalled) return;
  window.__quadratZoomLinesInstalled = true;

  let zoomRaf = 0;
  let zoomTimer = 0;
  let mo = null;

  const isOverlayNode = (node) => {
    if (!node || node.nodeType !== 1) return false;
    if (node.classList && node.classList.contains('w-zoom-overlay')) return true;
    return Boolean(node.closest && node.closest('svg.w-zoom-overlay'));
  };

  const escAttr = (val) => val.replace(/\\/g, '\\\\').replace(/"/g, '\\"');

  const drawZoomLines = () => {
    if (zoomRaf) {
      cancelAnimationFrame(zoomRaf);
      zoomRaf = 0;
    }
    if (zoomTimer) {
      clearTimeout(zoomTimer);
      zoomTimer = 0;
    }
    const svgNs = 'http://www.w3.org/2000/svg';
    const spaces = document.querySelectorAll('.w-space');
    const vw = document.documentElement.clientWidth || window.innerWidth || 1280;
    const vh = document.documentElement.clientHeight || window.innerHeight || 800;

    for (const space of spaces) {
      let overlay = space.querySelector(':scope > svg.w-zoom-overlay');
      const popovers = Array.from(
        space.querySelectorAll(':scope > .w-zoom-popover[data-parent-mark]')
      ).filter((el) => !el.hidden);
      if (!popovers.length) {
        if (overlay) overlay.remove();
        space.removeAttribute('data-zoom-active');
        continue;
      }

      const sRect = space.getBoundingClientRect();
      const ox = sRect.left + (space.clientLeft || 0) - (space.scrollLeft || 0);
      const oy = sRect.top + (space.clientTop || 0) - (space.scrollTop || 0);
      const boxOf = (el) => {
        const r = el.getBoundingClientRect();
        return {
          l: r.left - ox,
          r: r.right - ox,
          t: r.top - oy,
          b: r.bottom - oy,
          w: r.width,
          h: r.height,
        };
      };

      const positioned = [];
      let maxRight = Math.max(space.scrollWidth, space.clientWidth);
      let maxBottom = Math.max(space.scrollHeight, space.clientHeight);

      for (const popover of popovers) {
        const pid = popover.getAttribute('data-parent-mark');
        if (!pid) continue;
        const safePid = escAttr(pid);
        const holder = space.querySelector(`[data-press="${safePid}"], [data-opens="${safePid}"]`);
        if (!holder) continue;
        const atWrap = holder.closest('.w-chart-at');
        const badgeEl = atWrap && atWrap.querySelector('.w-chart-badge');
        const markEl =
          (atWrap && atWrap.querySelector('.w-chart-mark')) ||
          holder.querySelector('.w-chart-mark');
        const textEl = atWrap && atWrap.querySelector('.w-chart-text');
        const srcEl = badgeEl || markEl || textEl || holder;
        const src = boxOf(srcEl);
        if (src.w <= 0 || src.h <= 0) continue;

        const cellEl = (holder.closest && holder.closest('.w-chart-cell')) || atWrap || holder;
        const cell = boxOf(cellEl);
        const popW = popover.offsetWidth || 320;
        const popH = popover.offsetHeight || 160;

        const belowTop = Math.round(Math.max(src.b + 20, cell.b + 16));
        const aboveTop = Math.round(Math.min(src.t - 20, cell.t - 16) - popH);
        const vpBelow = vh - (oy + belowTop + popH);
        const vpAbove = oy + aboveTop;
        const placement = vpBelow < 12 && vpAbove >= 12 ? 'above' : 'below';
        const popTop = placement === 'above' ? aboveTop : belowTop;

        const srcCx = src.l + src.w / 2;
        let popLeft = Math.round(srcCx - popW / 2);
        const padX = 12;
        const spaceW = space.clientWidth || sRect.width;
        if (popW <= spaceW - padX * 2) {
          popLeft = Math.max(padX, Math.min(popLeft, spaceW - popW - padX));
        } else {
          const minVpLeft = Math.round(padX - ox);
          const maxVpLeft = Math.round(vw - padX - popW - ox);
          if (maxVpLeft >= minVpLeft) {
            popLeft = Math.max(minVpLeft, Math.min(popLeft, maxVpLeft));
          } else {
            popLeft = minVpLeft;
          }
        }

        popover.setAttribute('data-placement', placement);
        popover.style.left = `${popLeft}px`;
        popover.style.top = `${popTop}px`;

        const pBox = boxOf(popover);
        if (pBox.r + 8 > maxRight) maxRight = Math.ceil(pBox.r + 8);
        if (pBox.b + 8 > maxBottom) maxBottom = Math.ceil(pBox.b + 8);

        const pad = badgeEl || (atWrap && atWrap.getAttribute('data-on') === 'amount') ? 0 : 2;
        positioned.push({ popover, src, pad, placement });
      }

      if (!positioned.length) {
        if (overlay) overlay.remove();
        space.removeAttribute('data-zoom-active');
        continue;
      }

      if (!overlay) {
        overlay = document.createElementNS(svgNs, 'svg');
        overlay.setAttribute('class', 'w-zoom-overlay');
        overlay.setAttribute('aria-hidden', 'true');
        space.appendChild(overlay);
      }
      overlay.setAttribute('width', String(maxRight));
      overlay.setAttribute('height', String(maxBottom));
      overlay.setAttribute('viewBox', `0 0 ${maxRight} ${maxBottom}`);
      overlay.textContent = '';

      const addEl = (tag, attrs) => {
        const node = document.createElementNS(svgNs, tag);
        for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
        overlay.appendChild(node);
      };

      let drewAny = false;
      for (const { popover, src, pad, placement } of positioned) {
        const children = Array.from(
          popover.querySelectorAll(':scope > .w-chart[data-unfolded-child="true"]')
        );
        if (!children.length) continue;

        const sx1 = Math.round(src.l - pad) + 0.5;
        const sy1 = Math.round(src.t - pad) + 0.5;
        const sx2 = Math.round(src.r + pad) - 0.5;
        const sy2 = Math.round(src.b + pad) - 0.5;
        const sw = Math.max(1, sx2 - sx1);
        const sh = Math.max(1, sy2 - sy1);

        addEl('rect', {
          x: sx1.toFixed(1),
          y: sy1.toFixed(1),
          width: sw.toFixed(1),
          height: sh.toFixed(1),
          class: 'w-zoom-src',
        });
        drewAny = true;

        const visualRows = [];
        for (const child of children) {
          const dst = boxOf(child);
          if (dst.w <= 0 || dst.h <= 0) continue;
          const lastRow = visualRows[visualRows.length - 1];
          if (lastRow && Math.abs(lastRow[0].t - dst.t) < 14) {
            lastRow.push(dst);
          } else {
            visualRows.push([dst]);
          }
        }
        if (!visualRows.length) continue;

        const anchorRow = placement === 'above' ? visualRows[visualRows.length - 1] : visualRows[0];
        const count = anchorRow.length;
        const sy = placement === 'above' ? sy1 : sy2;
        for (let i = 0; i < count; i++) {
          const dst = anchorRow[i];
          const ax1 = sx1 + (sw * i) / count;
          const ax2 = sx1 + (sw * (i + 1)) / count;
          const dx1 = Math.round(dst.l) + 0.5;
          const dx2 = Math.round(dst.r) - 0.5;
          const dy = placement === 'above' ? Math.round(dst.b) - 0.5 : Math.round(dst.t) + 0.5;
          const pts = `${ax1.toFixed(1)},${sy.toFixed(1)} ${ax2.toFixed(1)},${sy.toFixed(1)} ${dx2.toFixed(1)},${dy.toFixed(1)} ${dx1.toFixed(1)},${dy.toFixed(1)}`;
          addEl('polygon', { points: pts, class: 'w-zoom-beam' });
          addEl('line', {
            x1: ax1.toFixed(1),
            y1: sy.toFixed(1),
            x2: dx1.toFixed(1),
            y2: dy.toFixed(1),
            class: 'w-zoom-ray',
          });
          addEl('line', {
            x1: ax2.toFixed(1),
            y1: sy.toFixed(1),
            x2: dx2.toFixed(1),
            y2: dy.toFixed(1),
            class: 'w-zoom-ray',
          });
        }

        const extraRows = placement === 'above' ? visualRows.slice(0, -1) : visualRows.slice(1);
        for (const rowBoxes of extraRows) {
          const gutterX = Math.max(4, anchorRow[0].l - 6);
          for (const dst of rowBoxes) {
            const pathD = `M ${sx1.toFixed(1)} ${sy.toFixed(1)} L ${gutterX.toFixed(1)} ${sy.toFixed(1)} L ${gutterX.toFixed(1)} ${(dst.t + 6).toFixed(1)} L ${(Math.round(dst.l) + 0.5).toFixed(1)} ${(dst.t + 6).toFixed(1)}`;
            addEl('path', { d: pathD, class: 'w-zoom-ray-soft' });
          }
        }
      }

      if (drewAny) {
        space.setAttribute('data-zoom-active', 'true');
      } else {
        space.removeAttribute('data-zoom-active');
      }
    }
    if (mo) mo.takeRecords();
  };

  const scheduleZoomLines = () => {
    if (!zoomRaf && typeof requestAnimationFrame === 'function') {
      zoomRaf = requestAnimationFrame(drawZoomLines);
    }
    if (!zoomTimer) {
      zoomTimer = setTimeout(drawZoomLines, 16);
    }
  };

  const setStaticPopoverOpen = (space, pid, isOpen) => {
    const safePid = escAttr(pid);
    const popover = space.querySelector(`:scope > .w-zoom-popover[data-parent-mark="${safePid}"]`);
    if (!popover) return false;
    popover.hidden = !isOpen;
    const btn = space.querySelector(`[data-opens="${safePid}"]`);
    if (btn) {
      btn.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
      const atWrap = btn.closest('.w-chart-at');
      if (atWrap) {
        if (isOpen) atWrap.setAttribute('data-unfolded', 'true');
        else atWrap.removeAttribute('data-unfolded');
      }
    }
    return true;
  };

  const closeAllStaticPopovers = () => {
    const visible = document.querySelectorAll('.w-zoom-popover[data-parent-mark]:not([hidden])');
    if (!visible.length) return false;
    for (const pop of visible) {
      const space = pop.closest('.w-space');
      const pid = pop.getAttribute('data-parent-mark');
      if (space && pid) setStaticPopoverOpen(space, pid, false);
    }
    drawZoomLines();
    return true;
  };

  const isExternallyManaged = () =>
    Boolean(window.__quadratMcpBridge || document.querySelector('.w-spaces[data-live="true"]'));

  window.__quadratDrawZoomLines = drawZoomLines;
  window.__quadratScheduleZoomLines = scheduleZoomLines;

  const boot = () => {
    if (!document.body) return;
    mo = new MutationObserver((mutations) => {
      for (const m of mutations) {
        if (isOverlayNode(m.target)) continue;
        if (m.type === 'childList') {
          const allOverlay =
            Array.from(m.addedNodes).every(isOverlayNode) &&
            Array.from(m.removedNodes).every(isOverlayNode);
          if (allOverlay && (m.addedNodes.length > 0 || m.removedNodes.length > 0)) continue;
        }
        scheduleZoomLines();
        return;
      }
    });
    mo.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ['data-open', 'data-parent-mark', 'data-unfolded', 'class', 'hidden'],
    });
    if (typeof ResizeObserver === 'function') {
      new ResizeObserver(scheduleZoomLines).observe(document.body);
    }
    window.addEventListener('resize', scheduleZoomLines);
    document.addEventListener('scroll', scheduleZoomLines, true);

    document.addEventListener('click', (event) => {
      if (isExternallyManaged()) return;
      const target = event.target;
      if (!target || !target.closest) return;
      const opener = target.closest('[data-opens]');
      if (opener) {
        const space = opener.closest('.w-space');
        const pid = opener.getAttribute('data-opens');
        if (space && pid) {
          const safePid = escAttr(pid);
          const pop = space.querySelector(`:scope > .w-zoom-popover[data-parent-mark="${safePid}"]`);
          if (pop) {
            setStaticPopoverOpen(space, pid, pop.hidden);
            drawZoomLines();
          }
        }
        return;
      }
      if (!target.closest('.w-zoom-popover')) {
        closeAllStaticPopovers();
      }
    });

    document.addEventListener('keydown', (event) => {
      if (isExternallyManaged()) return;
      if (event.key === 'Escape') {
        closeAllStaticPopovers();
      }
    });

    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => {
        drawZoomLines();
        scheduleZoomLines();
      });
    }
    drawZoomLines();
    scheduleZoomLines();
  };

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot, { once: true });
  } else {
    boot();
  }
  window.addEventListener('load', () => {
    drawZoomLines();
    scheduleZoomLines();
  });
})();
"#;

/// Renders a single [`ChartModel`] as a self-contained static HTML document with caller-supplied
/// page metadata and stylesheets.
#[cfg(feature = "ssr")]
#[must_use]
pub fn chart_page_with_css(
    chart: &ChartModel,
    title: &str,
    lang: &str,
    css: &str,
    theme: ThemePreference,
    open: &[String],
) -> String {
    let spaces = vec![SpaceModel {
        id: "chart".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart.clone()],
    }];
    let open = open.to_vec();
    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces { spaces, open }
        }
    });
    let theme_attr = match theme {
        ThemePreference::System => String::new(),
        named => format!(" data-theme=\"{}\"", named.as_slug()),
    };
    let escaped_lang = escape_html(lang);
    let escaped_title = escape_html(title);
    let safe_css = escape_style_content(css);
    format!(
        "<!doctype html>\n<html lang=\"{escaped_lang}\"{theme_attr}>\n<head>\n<meta charset=\"utf-8\">\n<title>{escaped_title}</title>\n<style>{safe_css}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
}

#[cfg(feature = "ssr")]
fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Prevents a closing `</style` sequence (in any ASCII casing) inside caller CSS from breaking
/// out of an HTML `<style>` raw-text element.
#[cfg(feature = "ssr")]
fn escape_style_content(css: &str) -> String {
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

/// Renders a single [`ChartModel`] as a self-contained static HTML document using
/// [`crate::quadrat_rules_css`], [`PAGE_CSS`], and [`ZOOM_LINES_CSS`].
#[cfg(feature = "ssr")]
#[must_use]
pub fn chart_page(chart: &ChartModel, theme: ThemePreference, open: &[String]) -> String {
    let css = [
        crate::quadrat_rules_css().as_str(),
        PAGE_CSS,
        ZOOM_LINES_CSS,
    ]
    .join("\n");
    chart_page_with_css(chart, &chart.title, "en", &css, theme, open)
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use quadrat_core::{Axis, named};

    use super::*;

    #[test]
    fn chart_page_renders_self_contained_html_without_scripts() {
        let model = ChartModel {
            id: "sample".to_owned(),
            title: "Rows \u{d7} Columns".to_owned(),
            x: Axis::concept(vec![named("Column", "c1")]),
            y: Axis::concept(vec![named("Row", "r1")]),
            marks: Vec::new(),
        };
        let dark = chart_page(&model, ThemePreference::Dark, &[]);
        assert!(dark.starts_with("<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">"));
        assert!(dark.contains("--w-bg:"));
        assert!(dark.contains(".w-chart-plot"));
        assert!(dark.contains(".w-zoom-overlay"));
        assert!(!dark.contains("<script") && !dark.contains("<link"));

        let system = chart_page(&model, ThemePreference::System, &[]);
        assert!(system.starts_with("<!doctype html>\n<html lang=\"en\">"));
    }

    #[test]
    fn chart_page_with_css_escapes_title_lang_and_closing_style_tag() {
        let model = ChartModel {
            id: "xss".to_owned(),
            title: "P&L < 0 </title><script>alert(1)</script>".to_owned(),
            x: Axis::concept(vec![named("Column", "c1")]),
            y: Axis::concept(vec![named("Row", "r1")]),
            marks: Vec::new(),
        };
        let html = chart_page_with_css(
            &model,
            &model.title,
            "en\" onload=\"alert(1)",
            "body {}</StYlE><script>alert(1)</script>",
            ThemePreference::Light,
            &[],
        );
        assert!(
            html.contains("<html lang=\"en&quot; onload=&quot;alert(1)\" data-theme=\"light\">"),
            "{html}"
        );
        assert!(
            html.contains(
                "<title>P&amp;L &lt; 0 &lt;/title&gt;&lt;script&gt;alert(1)&lt;/script&gt;</title>"
            ),
            "{html}"
        );
        assert_eq!(
            html.to_ascii_lowercase().matches("</style").count(),
            1,
            "caller CSS must not close the <style> block prematurely: {html}"
        );
        assert!(
            !html.contains("</StYlE>"),
            "closing style sequence must be escaped: {html}"
        );
    }
}
