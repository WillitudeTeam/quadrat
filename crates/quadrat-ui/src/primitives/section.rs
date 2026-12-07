//! Stateless primitive: the shell every section shares.

pub const SECTION_CSS: &str = r#"
.w-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px 14px;
  min-width: 0;
  border-radius: var(--w-r-none);
  background: var(--w-hud-reticle-bg);
  background-origin: border-box;
  border: 1px solid var(--w-border);
  font-variant-numeric: tabular-nums;
}

.w-section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--w-border-subtle);
}

.w-section-title-group {
  display: inline-flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 2px 14px;
  flex: 1;
  min-width: 0;
}

.w-section-title {
  font-family: var(--w-font-display);
  font-size: 12.5px;
  font-weight: 400;
  color: var(--w-text-strong);
  white-space: nowrap;
}
"#;
