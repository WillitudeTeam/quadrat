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
/// expanded chart window(s) opened beneath it.
pub const ZOOM_LINES_CSS: &str = r#"
.w-space {
  position: relative;
}

.w-zoom-overlay {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  z-index: 4;
  overflow: visible;
}

.w-zoom-beam {
  fill: var(--w-accent-border);
  fill-opacity: 0.065;
  stroke: none;
}

.w-zoom-ray {
  stroke: var(--w-accent-border);
  stroke-width: 1;
  stroke-opacity: 0.85;
  stroke-linecap: round;
  fill: none;
  vector-effect: non-scaling-stroke;
}

.w-zoom-ray-soft {
  stroke: var(--w-accent-border);
  stroke-width: 1;
  stroke-opacity: 0.55;
  stroke-dasharray: 3 2;
  stroke-linejoin: miter;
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
"#;

/// Client script that draws the optical zoom-projection connectors between each unfolded
/// parent mark and its child chart box(es) inside every `.w-space`. Safe to include in `<head>`.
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
    const escAttr = (val) => val.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
    const fmt = (n) => n.toFixed(2);
    const spaces = document.querySelectorAll('.w-space');
    for (const space of spaces) {
      let overlay = space.querySelector(':scope > svg.w-zoom-overlay');
      const rows = Array.from(space.querySelectorAll(':scope > .w-zoom-row[data-parent-mark]'));
      if (!rows.length) {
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
      const w = Math.max(space.scrollWidth, space.clientWidth);
      const h = Math.max(space.scrollHeight, space.clientHeight);
      overlay.setAttribute('width', String(w));
      overlay.setAttribute('height', String(h));
      overlay.setAttribute('viewBox', `0 0 ${w} ${h}`);
      overlay.textContent = '';

      // `position: absolute; top: 0; left: 0` originates at `.w-space`'s padding box,
      // inside its border (`clientLeft`, `clientTop`).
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

      const addEl = (tag, attrs) => {
        const node = document.createElementNS(svgNs, tag);
        for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
        overlay.appendChild(node);
      };

      let drewAny = false;
      for (const row of rows) {
        const pid = row.getAttribute('data-parent-mark');
        if (!pid) continue;
        const safePid = escAttr(pid);
        const holder = space.querySelector(`[data-press="${safePid}"], [data-opens="${safePid}"]`);
        if (!holder) continue;
        const atWrap = holder.closest('.w-chart-at');
        const srcEl = (atWrap && atWrap.querySelector('.w-chart-mark'))
          || holder.querySelector('.w-chart-mark')
          || holder;
        const src = boxOf(srcEl);
        if (src.w <= 0 || src.h <= 0) continue;

        const children = Array.from(
          row.querySelectorAll(':scope > .w-chart[data-unfolded-child="true"]')
        );
        if (!children.length) continue;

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

        drewAny = true;
        const isFramedChart = Boolean(srcEl.dataset && srcEl.dataset.shape === 'chart');
        const isAmountBar = Boolean(atWrap && atWrap.dataset && atWrap.dataset.on === 'amount');
        let srcL;
        let srcR;
        let srcT;
        let srcB;
        if (isFramedChart) {
          srcL = src.l + 0.5;
          srcR = src.r - 0.5;
          srcT = src.t + 0.5;
          srcB = src.b - 0.5;
        } else {
          const pad = isAmountBar ? 0 : 2;
          srcL = src.l - pad - 0.5;
          srcR = src.r + pad + 0.5;
          srcT = src.t - pad - 0.5;
          srcB = src.b + pad + 0.5;
          addEl('rect', {
            x: fmt(srcL),
            y: fmt(srcT),
            width: fmt(srcR - srcL),
            height: fmt(srcB - srcT),
            class: 'w-zoom-src',
          });
        }

        const firstRow = visualRows[0];
        const count = firstRow.length;
        const spanW = srcR - srcL;
        const sy = srcB;
        for (let i = 0; i < count; i++) {
          const dst = firstRow[i];
          const dstL = dst.l + 0.5;
          const dstR = dst.r - 0.5;
          const dstT = dst.t + 0.5;
          const ax1 = srcL + (spanW * i) / count;
          const ax2 = srcL + (spanW * (i + 1)) / count;
          const pts = `${fmt(ax1)},${fmt(sy)} ${fmt(ax2)},${fmt(sy)} ${fmt(dstR)},${fmt(dstT)} ${fmt(dstL)},${fmt(dstT)}`;
          addEl('polygon', { points: pts, class: 'w-zoom-beam' });
          addEl('line', {
            x1: fmt(ax1),
            y1: fmt(sy),
            x2: fmt(dstL),
            y2: fmt(dstT),
            class: 'w-zoom-ray',
          });
          addEl('line', {
            x1: fmt(ax2),
            y1: fmt(sy),
            x2: fmt(dstR),
            y2: fmt(dstT),
            class: 'w-zoom-ray',
          });
        }

        for (let rIdx = 1; rIdx < visualRows.length; rIdx++) {
          const gutterX = Math.max(4, firstRow[0].l - 6) + 0.5;
          for (const dst of visualRows[rIdx]) {
            const dstL = dst.l + 0.5;
            const dstMidY = dst.t + 6.5;
            const pathD = `M ${fmt(srcL)} ${fmt(sy)} L ${fmt(gutterX)} ${fmt(sy)} L ${fmt(gutterX)} ${fmt(dstMidY)} L ${fmt(dstL)} ${fmt(dstMidY)}`;
            addEl('path', { d: pathD, class: 'w-zoom-ray-soft' });
          }
        }
      }

      if (drewAny) {
        space.setAttribute('data-zoom-active', 'true');
      } else {
        overlay.remove();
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
      attributeFilter: ['data-open', 'data-unfolded', 'data-parent-mark', 'class', 'hidden'],
    });
    if (typeof ResizeObserver === 'function') {
      new ResizeObserver(scheduleZoomLines).observe(document.body);
    }
    window.addEventListener('resize', scheduleZoomLines);
    document.addEventListener('scroll', scheduleZoomLines, true);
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
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("Column", "c1")]),
            y: Axis::Bands(vec![named("Row", "r1")]),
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
            said: Vec::new(),
            of_whole: Vec::new(),
            x: Axis::Bands(vec![named("Column", "c1")]),
            y: Axis::Bands(vec![named("Row", "r1")]),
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

#[cfg(test)]
mod zoom_tests {
    use super::*;

    #[test]
    fn zoom_lines_css_unifies_single_pixel_stroke_weights() {
        assert!(
            ZOOM_LINES_CSS
                .contains(".w-zoom-ray {\n  stroke: var(--w-accent-border);\n  stroke-width: 1;")
        );
        assert!(ZOOM_LINES_CSS.contains("stroke-linecap: round;"));
        assert!(ZOOM_LINES_CSS.contains(
            ".w-zoom-src {\n  fill: none;\n  stroke: var(--w-accent-border);\n  stroke-width: 1;"
        ));
        assert!(!ZOOM_LINES_CSS.contains("stroke-width: 1.5"));
        assert!(!ZOOM_LINES_CSS.contains("stroke-width: 1.25"));
    }

    #[test]
    fn zoom_lines_js_aligns_to_padding_box_and_avoids_duplicate_chart_mark_rect() {
        let harness = format!(
            r#"
const vm = require('node:vm');

function makeNode(tag, opts = {{}}) {{
  const node = {{
    nodeType: 1,
    tagName: tag.toUpperCase(),
    attrs: {{ ...(opts.attrs || {{}}) }},
    dataset: {{ ...(opts.dataset || {{}}) }},
    children: opts.children || [],
    rect: opts.rect || {{ left: 0, right: 0, top: 0, bottom: 0, width: 0, height: 0 }},
    clientLeft: opts.clientLeft || 0,
    clientTop: opts.clientTop || 0,
    scrollLeft: opts.scrollLeft || 0,
    scrollTop: opts.scrollTop || 0,
    clientWidth: opts.clientWidth || 0,
    clientHeight: opts.clientHeight || 0,
    scrollWidth: opts.scrollWidth || 0,
    scrollHeight: opts.scrollHeight || 0,
    classList: {{
      contains: (c) => (node.attrs.class || '').split(/\s+/).includes(c),
    }},
    getAttribute(k) {{ return Object.prototype.hasOwnProperty.call(this.attrs, k) ? this.attrs[k] : null; }},
    setAttribute(k, v) {{ this.attrs[k] = String(v); }},
    removeAttribute(k) {{ delete this.attrs[k]; }},
    appendChild(c) {{ this.children.push(c); return c; }},
    remove() {{ this._removed = true; }},
    set textContent(v) {{ if (v === '') this.children = []; }},
    getBoundingClientRect() {{ return this.rect; }},
    closest(sel) {{ return opts.closest ? opts.closest(sel) : null; }},
    querySelector(sel) {{ return opts.querySelector ? opts.querySelector(sel) : null; }},
    querySelectorAll(sel) {{ return opts.querySelectorAll ? opts.querySelectorAll(sel) : []; }},
  }};
  return node;
}}

function runCase(shape, onKind) {{
  const overlayHolder = {{ node: null }};
  const srcMark = makeNode('span', {{
    dataset: {{ shape }},
    rect: {{ left: 111, right: 120, top: 61, bottom: 73, width: 9, height: 12 }},
  }});
  const atWrap = makeNode('span', {{
    dataset: {{ on: onKind }},
    querySelector: (sel) => (sel === '.w-chart-mark' ? srcMark : null),
  }});
  const holder = makeNode('button', {{
    closest: (sel) => (sel === '.w-chart-at' ? atWrap : null),
    querySelector: (sel) => (sel === '.w-chart-mark' ? srcMark : null),
  }});
  const child = makeNode('section', {{
    rect: {{ left: 25, right: 325, top: 111, bottom: 211, width: 300, height: 100 }},
  }});
  const row = makeNode('div', {{
    attrs: {{ 'data-parent-mark': 'm1' }},
    querySelectorAll: (sel) => (sel.includes('data-unfolded-child') ? [child] : []),
  }});
  // Space sits at border-box (10, 10) with a 1px border (clientLeft=1, clientTop=1),
  // so its padding-box origin is (11, 11).
  const space = makeNode('div', {{
    rect: {{ left: 10, right: 412, top: 10, bottom: 262, width: 402, height: 252 }},
    clientLeft: 1,
    clientTop: 1,
    clientWidth: 400,
    clientHeight: 250,
    scrollWidth: 400,
    scrollHeight: 250,
    querySelector: (sel) => {{
      if (sel === ':scope > svg.w-zoom-overlay') return overlayHolder.node;
      if (sel.includes('m1')) return holder;
      return null;
    }},
    querySelectorAll: (sel) => (sel.includes('.w-zoom-row') ? [row] : []),
  }});
  space.appendChild = (node) => {{
    overlayHolder.node = node;
    return node;
  }};

  const sandbox = {{
    window: null,
    document: {{
      readyState: 'complete',
      body: space,
      querySelectorAll: (sel) => (sel === '.w-space' ? [space] : []),
      createElementNS: (_ns, tag) => makeNode(tag),
      addEventListener() {{}},
    }},
    MutationObserver: class {{ observe() {{}} takeRecords() {{ return []; }} }},
    ResizeObserver: class {{ observe() {{}} }},
    setTimeout() {{ return 0; }},
    clearTimeout() {{}},
    requestAnimationFrame: null,
    cancelAnimationFrame() {{}},
    Array,
    Object,
    Math,
    String,
    Boolean,
  }};
  sandbox.window = {{ addEventListener() {{}} }};
  vm.runInNewContext({ZOOM_LINES_JS:?}, sandbox);
  const shapes = overlayHolder.node.children.map((c) => ({{ tag: c.tagName, attrs: c.attrs }}));
  return {{ zoomActive: space.getAttribute('data-zoom-active'), shapes }};
}}

const chartCase = runCase('chart', 'band');
const filledCase = runCase('filled', 'band');
process.stdout.write(JSON.stringify({{ chartCase, filledCase }}));
"#
        );
        let Ok(output) = std::process::Command::new("node")
            .arg("-e")
            .arg(&harness)
            .output()
        else {
            panic!("node must be available to verify ZOOM_LINES_JS geometry");
        };
        assert!(
            output.status.success(),
            "node zoom geometry harness failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        // Padding-box origin is (11, 11):
        // - srcMark (111..120, 61..73) -> local (100..109, 50..62), 1px border centerlines:
        //   srcL = 100.50, srcR = 108.50, srcB = 61.50
        // - child (25..325, 111..211) -> local (14..314, 100..200), 1px border centerlines:
        //   dstL = 14.50, dstR = 313.50, dstT = 100.50
        assert!(
            stdout.contains(r#""zoomActive":"true""#),
            "expected data-zoom-active on space: {stdout}"
        );
        // Chart-shaped mark must NOT emit a duplicate SVG rect.w-zoom-src around its 1px CSS border.
        let Some((chart_part, filled_part)) = stdout.split_once(r#","filledCase":"#) else {
            panic!("unexpected harness output: {stdout}");
        };
        assert!(
            !chart_part.contains("w-zoom-src"),
            "chart-shaped mark must not draw a duplicate SVG source rect: {chart_part}"
        );
        assert!(
            chart_part.contains(
                r#"{"tag":"LINE","attrs":{"x1":"100.50","y1":"61.50","x2":"14.50","y2":"100.50","class":"w-zoom-ray"}}"#
            ),
            "left ray must depart from exact bottom-left border centerline: {chart_part}"
        );
        assert!(
            chart_part.contains(
                r#"{"tag":"LINE","attrs":{"x1":"108.50","y1":"61.50","x2":"313.50","y2":"100.50","class":"w-zoom-ray"}}"#
            ),
            "right ray must depart from exact bottom-right border centerline: {chart_part}"
        );
        // Non-chart mark emits a single 1px SVG aperture rect whose bottom corners match its rays.
        // pad=2 -> x=97.50, y=47.50, w=14.00 (right=111.50), h=17.00 (bottom=64.50).
        assert!(
            filled_part.contains(
                r#"{"tag":"RECT","attrs":{"x":"97.50","y":"47.50","width":"14.00","height":"17.00","class":"w-zoom-src"}}"#
            ),
            "non-chart mark must emit exact 1px SVG source rect: {filled_part}"
        );
        assert!(
            filled_part.contains(
                r#"{"tag":"LINE","attrs":{"x1":"97.50","y1":"64.50","x2":"14.50","y2":"100.50","class":"w-zoom-ray"}}"#
            ),
            "non-chart left ray must share exact rect corner: {filled_part}"
        );
        assert!(
            filled_part.contains(
                r#"{"tag":"LINE","attrs":{"x1":"111.50","y1":"64.50","x2":"313.50","y2":"100.50","class":"w-zoom-ray"}}"#
            ),
            "non-chart right ray must share exact rect corner: {filled_part}"
        );
    }
}
