//! Example Korean + English monochrome print-ready accounting ledger proving `quadrat` expresses
//! spatial building hierarchies, calendar time folding, conceptual account taxonomies,
//! parameterized primitive outputs (`State`, `Scalar`, `Meter`, `Badge`, `Temporal`), and MCP
//! view shells through one pure 2-axis low-entropy algebra with zero domain dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, AxisKind, Band, BarScale, ChartModel, Line, Mark, Output, Place, Quantity, Shape,
    SignedDirection, SpaceModel, TextBlock, TimeSpec, Tone, chart_text, figures_with_kinds, named,
    said,
};
use quadrat_mcp::{ViewShellConfig, render_view_page};
use quadrat_ui::{
    PAGE_CSS, Spaces, ThemePreset, ZOOM_LINES_CSS, ZOOM_LINES_JS, quadrat_rules_css_for,
};

fn balance_sheet_space() -> SpaceModel {
    let apt_value = Quantity::new("\u{20a9}680,000,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("680000000");
    let apt_area = Quantity::new("84.95")
        .with_unit("m\u{b2}")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("84.95");
    let cash_value = Quantity::new("\u{20a9}24,500,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("24500000");
    let cma_value = Quantity::new("\u{20a9}12,000,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("12000000");
    let liquid_sum = Quantity::new("\u{20a9}36,500,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("36500000");
    let deposit_value = Quantity::new("\u{20a9}320,000,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Negative)
        .with_raw_decimal("-320000000");

    // Calendar Time axis folding: 2026 -> { 상반기 (folded), 하반기 (open: 11월, 12월) }
    let y2026 = Band::branch("2026", "연도", "2026");
    let h1 = Band::branch("2026/H1", "반기", "상반기");
    let h2 = Band::branch("2026/H2", "반기", "하반기");

    // Building/Space + Account taxonomy folding on Y:
    // 부동산 (open) -> 본관 (open) -> 강남 아파트 101호, 임대보증금 101호
    // 유동자산 (folded, summary figure ₩36,500,000 KRW) -> 입출금 통장, CMA
    let prop = Band::branch("prop", "분류", "부동산");
    let main_bldg = Band::branch("prop/main", "건물", "본관");
    let liquid = Band::branch("liquid", "분류", "유동자산").with_figure(liquid_sum.display_text());

    let chart = ChartModel {
        id: "balance-sheet".to_owned(),
        title: String::new(),
        x: Axis::time(vec![
            named("월", "6월")
                .with_id("2026-06")
                .with_under(vec![y2026.clone(), h1]),
            named("월", "11월")
                .with_id("2026-11")
                .with_under(vec![y2026.clone(), h2.clone()]),
            named("월", "12월")
                .with_id("2026-12")
                .with_current(true)
                .with_under(vec![y2026, h2]),
        ])
        .with_name("기간"),
        y: Axis::space(vec![
            named("호실", "강남 아파트 101호")
                .with_id("Assets:RealEstate:Apt-101")
                .with_under(vec![prop.clone(), main_bldg.clone()])
                .with_figure(apt_value.display_text()),
            named("호실", "임대보증금 101호")
                .with_id("Liabilities:LeaseDeposit:Apt-101")
                .with_under(vec![prop, main_bldg])
                .with_tone(Tone::Warn)
                .with_figure(deposit_value.display_text()),
            named("계좌", "입출금 통장")
                .with_id("Assets:Cash:Checking")
                .with_under(vec![liquid.clone()])
                .with_figure(cash_value.display_text()),
            named("계좌", "CMA")
                .with_id("Assets:Cash:CMA")
                .with_under(vec![liquid])
                .with_figure(cma_value.display_text()),
        ])
        .with_name("공간·계정"),
        marks: vec![
            Mark::at("m-apt-h1", Place::Band(0), Place::Band(0))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("보유"),
            Mark::at("m-apt-nov", Place::Band(1), Place::Band(0))
                .with_quantity(&apt_area)
                .with_card(vec![said("전용면적", apt_area.display_text())]),
            Mark::at("m-apt-dec", Place::Band(2), Place::Band(0))
                .with_quantity(&apt_area)
                .with_card(vec![
                    said("전용면적", apt_area.display_text()),
                    said("평가액", apt_value.display_text()),
                ]),
            Mark::at("m-dep-dec", Place::Band(2), Place::Band(1))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("만기 확인")
                .with_amount(deposit_value.display_text())
                .with_attention(true)
                .with_card(vec![said("만기일", "2027-03-01")])
                .with_note(vec![said("메모", "갱신 여부 통지 필요")])
                .with_blocks(vec![
                    TextBlock::prose(
                        "blk-dep-memo",
                        "갱신 검토 메모",
                        "계약 만기 3개월 전까지 임차인에게 갱신 조건 변경 여부를 서면으로 통지해야 합니다.\n\n보증금 변동이 없을 경우 기존 확정일자 효력이 유지되며, 추가 증액분만 별도 등기 확인이 필요합니다.",
                    ),
                    TextBlock::code(
                        "blk-dep-entry",
                        "Beancount 분개",
                        "2026-12-01 * \"강남 아파트 101호\" \"임대보증금 잔액 확인\"\n  Liabilities:LeaseDeposit:Apt-101  -320,000,000 KRW\n  Assets:RealEstate:Apt-101          680,000,000 KRW",
                    )
                    .with_format("beancount"),
                ]),
            Mark::at("m-cash-nov", Place::Band(1), Place::Band(2))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("보유")
                .with_amount(cash_value.display_text()),
            Mark::at("m-cma-dec", Place::Band(2), Place::Band(3))
                .with_output(Output::State)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Pass)
                .with_text("정상")
                .with_amount(cma_value.display_text()),
        ],
    };

    SpaceModel {
        id: "balance-sheet".to_owned(),
        of: vec![said("원장", "personal-2026")],
        is_kept_whole: true,
        charts: vec![chart],
    }
}

fn cashflow_space() -> SpaceModel {
    let income = Quantity::new("+\u{20a9}8,400,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("8400000");
    let expense = Quantity::new("-\u{20a9}4,950,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Negative)
        .with_raw_decimal("-4950000");
    let net = Quantity::new("+\u{20a9}3,450,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Positive)
        .with_raw_decimal("3450000");

    let scale = BarScale::spanning([8_400_000.0, -4_950_000.0, 3_450_000.0]);
    let mut chart = figures_with_kinds(
        "monthly-cashflow",
        "월간 현금흐름 (Monthly Cashflow)",
        AxisKind::Concept,
        AxisKind::Concept,
        "KRW",
        vec![
            Line::new("수입 (Income)", income.display_text()).bar(
                scale.map(|s| s.bar(0.0, 8_400_000.0)),
                Shape::Filled,
                "income",
            ),
            Line::new("지출 (Expense)", expense.display_text()).bar(
                scale.map(|s| s.bar(-4_950_000.0, 0.0)),
                Shape::Hollow,
                "expense",
            ),
            Line::new("순현금흐름 (Net)", net.display_text()).bar(
                scale.map(|s| s.bar(0.0, 3_450_000.0)),
                Shape::Filled,
                "net",
            ),
        ],
    );
    chart.y = chart.y.with_name("항목");
    if let (Axis::Real(real), Some(scale)) = (&mut chart.x, scale) {
        real.is_signed = scale.is_signed();
        real.ticks = scale.ticks("-\u{20a9}4,950,000", "+\u{20a9}8,400,000");
    }

    SpaceModel {
        id: "cashflow".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart],
    }
}

fn source_diagnostics_space() -> SpaceModel {
    let period = TimeSpec::Period {
        start: "2026-01".to_owned(),
        end: "2026-12".to_owned(),
    };

    let chart = ChartModel {
        id: "source-diagnostics".to_owned(),
        title: String::new(),
        x: Axis::concept(vec![named("상태", "판정")]).with_name("상태"),
        y: Axis::concept(vec![
            named("항목", "대사")
                .with_id("src:reconcile")
                .with_tone(Tone::Warn)
                .with_figure("personal-2026.beancount"),
            named("항목", "기준 기간")
                .with_id("src:period")
                .with_figure("KRW"),
            named("항목", "완전성")
                .with_id("src:completeness")
                .with_tone(Tone::Fail)
                .with_figure("은행 거래내역 CSV를 찾지 못했습니다."),
            named("항목", "원인")
                .with_id("src:reason")
                .with_tone(Tone::Warn)
                .with_figure("open failed: bank-2026-12.csv not found"),
            named("항목", "경로")
                .with_id("src:path")
                .with_figure("~/ledger/imports/bank-2026-12.csv"),
        ])
        .with_name("수집 원천"),
        marks: vec![
            Mark::at("m-src-reconcile", Place::Band(0), Place::Band(0))
                .with_output(Output::Badge)
                .with_shape(Shape::Hollow)
                .with_tone(Tone::Warn)
                .with_text("미대사"),
            Mark::at("m-src-period", Place::Band(0), Place::Band(1)).with_time(&period),
            Mark::at("m-src-completeness", Place::Band(0), Place::Band(2))
                .with_output(Output::Badge)
                .with_shape(Shape::Filled)
                .with_tone(Tone::Fail)
                .with_text("미수집")
                .with_attention(true)
                .with_card(vec![said("완전성", "Unavailable")])
                .with_note(vec![said(
                    "요약",
                    "은행 자동 수집 데이터를 불러올 수 없습니다.",
                )]),
            Mark::at("m-src-reason", Place::Band(0), Place::Band(3))
                .with_output(Output::Scalar)
                .with_tone(Tone::Warn)
                .with_text("ENOENT"),
            Mark::at("m-src-path", Place::Band(0), Place::Band(4))
                .with_output(Output::Scalar)
                .with_tone(Tone::Dim)
                .with_text("CSV"),
        ],
    };

    SpaceModel {
        id: "source-diagnostics".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart],
    }
}

/// Renders the monochrome print-ready HTML page, MCP view shell HTML, and text outline.
#[must_use]
pub fn render_ledger() -> (String, String, String) {
    let spaces = vec![
        balance_sheet_space(),
        cashflow_space(),
        source_diagnostics_space(),
    ];
    let outline = spaces
        .iter()
        .flat_map(|s| &s.charts)
        .map(chart_text)
        .collect::<Vec<_>>()
        .join("\n");

    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            Spaces {
                title: Some("accounting-ledger".to_owned()),
                spaces,
                open: vec![
                    "+2026".to_owned(),
                    "+2026/H2".to_owned(),
                    "+prop".to_owned(),
                    "+prop/main".to_owned(),
                    "+m-dep-dec".to_owned(),
                ],
            }
        }
    });

    let css = [
        quadrat_rules_css_for(ThemePreset::Monochrome, true).as_str(),
        PAGE_CSS,
        ZOOM_LINES_CSS,
    ]
    .join("\n");
    let page_html = format!(
        "<!doctype html>\n<html lang=\"ko\" data-theme=\"light\">\n<head>\n<meta charset=\"utf-8\">\n<title>개인 회계 원장 예시</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n<script>{ZOOM_LINES_JS}</script>\n</body>\n</html>\n"
    );
    let mcp_html = render_view_page(&ViewShellConfig {
        title: "개인 회계 원장 MCP 뷰",
        lang: "ko",
        app_name: "accounting-ledger-example",
        app_version: "0.1.0",
        page_tool: "accounting_ledger_page",
        css: &css,
        waiting_text: "원장을 불러오는 중\u{2026}",
    });

    (page_html, mcp_html, outline)
}

fn main() {
    let (page_html, mcp_html, outline) = render_ledger();
    println!(
        "accounting-ledger ok: page_html={}B mcp_html={}B outline={}B",
        page_html.len(),
        mcp_html.len(),
        outline.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounting_ledger_renders_korean_monochrome_print_and_triadic_folding() {
        let (page_html, mcp_html, outline) = render_ledger();
        assert!(page_html.starts_with("<!doctype html>\n<html lang=\"ko\" data-theme=\"light\">"));
        assert!(page_html.contains("<h1 class=\"w-universe-title\">accounting-ledger</h1>"));
        assert!(page_html.contains("word-break: keep-all;"));
        assert!(page_html.contains("@media print"));
        assert!(page_html.contains("data-axis-kind=\"time\""));
        assert!(page_html.contains("data-axis-kind=\"space\""));
        assert!(page_html.contains("data-axis-kind=\"concept\""));
        assert!(page_html.contains("data-opens=\"2026/H1\""));
        assert!(page_html.contains("data-opens=\"liquid\""));
        assert!(page_html.contains("class=\"w-chart-x-spine\""));
        assert!(page_html.contains("class=\"w-chart-y-spine\""));
        assert!(page_html.contains("data-vertical=\"upright\""));
        assert!(page_html.contains(
            "<div class=\"w-chart-caption\" title=\"월간 현금흐름 (Monthly Cashflow)\">월간 현금흐름 (Monthly Cashflow)</div>"
        ));
        assert!(page_html.contains(">KRW<"));
        assert!(!page_html.contains("월간 현금흐름 (Monthly Cashflow) \u{b7} KRW"));
        assert!(!page_html.contains("w-chart-codomain"));
        assert!(page_html.contains("class=\"w-chart-zero-line\""));
        assert!(page_html.contains("data-zero=\"true\""));
        assert!(page_html.contains("__quadratDrawZoomLines"));
        assert!(page_html.contains("강남 아파트 101호"));
        assert!(page_html.contains("84.95 m\u{b2}"));
        assert!(page_html.contains("\u{20a9}680,000,000 KRW"));
        assert!(page_html.contains("open failed: bank-2026-12.csv not found"));
        assert!(page_html.contains("class=\"w-chart w-text-block\""));
        assert!(page_html.contains("갱신 검토 메모"));
        assert!(page_html.contains("Beancount 분개"));
        assert!(!page_html.contains("text-transform"));

        assert!(mcp_html.contains("validateHostHandshake"));
        assert!(mcp_html.contains("accounting_ledger_page"));

        assert!(outline.contains("공간·계정 \u{d7} 기간 [balance-sheet]"));
        assert!(outline.contains("across (time, 기간):"));
        assert!(outline.contains("down (space, 공간·계정):"));
        assert!(outline.contains("월간 현금흐름 (Monthly Cashflow) [monthly-cashflow]"));
        assert!(outline.contains("수집 원천 \u{d7} 상태 [source-diagnostics]"));
    }
}
