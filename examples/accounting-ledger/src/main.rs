//! Example Korean + English personal accounting ledger proving `quadrat` renders monochrome
//! print-ready hierarchical account balances, exact decimal quantities (`KRW`, `m²`), monthly
//! cashflow bars, unavailable-source notices, and MCP view shells with zero domain dependencies.

use dioxus::prelude::*;
use quadrat_core::{
    Axis, Band, BarScale, ChartModel, DataCompleteness, Line, Mark, NoticeModel, Place, Quantity,
    Shape, SignedDirection, SpaceModel, TimeSpec, Tone, VerdictTone, chart_text, figures, named,
    said,
};
use quadrat_mcp::{ViewShellConfig, render_view_page};
use quadrat_ui::{
    AppFrame, CompletenessBadge, CompletenessCallout, Field, Notice, PAGE_CSS, Spaces, ThemePreset,
    Verdict, ZOOM_LINES_CSS, quadrat_rules_css_for,
};

fn account_band(id: &str, group: &str, name: &str, amount: &Quantity) -> Band {
    Band {
        id: id.to_owned(),
        label: Some("계정".to_owned()),
        value: Some(name.to_owned()),
        under: vec![Band {
            id: format!("group:{group}"),
            label: Some("분류".to_owned()),
            value: Some(group.to_owned()),
            ..Band::default()
        }],
        figure: Some(amount.display_text()),
        ..Band::default()
    }
}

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
    let deposit_value = Quantity::new("\u{20a9}320,000,000")
        .with_unit("KRW")
        .with_direction(SignedDirection::Negative)
        .with_raw_decimal("-320000000");

    let period = TimeSpec::Date("2026-12-01".to_owned());
    let chart = ChartModel {
        id: "balance-sheet".to_owned(),
        title: "자산·부채 현황 \u{d7} 기준일".to_owned(),
        said: vec![said("기준일", period.display_text()), said("통화", "KRW")],
        of_whole: Vec::new(),
        x: Axis::Bands(vec![named("기준", "2026-12")]),
        y: Axis::Bands(vec![
            account_band(
                "Assets:RealEstate:Apt-101",
                "Assets:RealEstate",
                "강남 아파트 101호",
                &apt_value,
            ),
            account_band(
                "Assets:Cash:Checking",
                "Assets:Cash",
                "입출금 통장",
                &cash_value,
            ),
            account_band(
                "Liabilities:LeaseDeposit:Apt-101",
                "Liabilities:LeaseDeposit",
                "임대보증금 101호",
                &deposit_value,
            ),
        ]),
        marks: vec![
            Mark {
                id: "m-apt-101".to_owned(),
                x: Place::Band(0),
                y: Place::Band(0),
                shape: Shape::Value,
                tone: Tone::Plain,
                text: Some(apt_area.display_text()),
                amount: Some(apt_value.display_text()),
                needs_attention: false,
                index: Vec::new(),
                card: vec![
                    said("전용면적", apt_area.display_text()),
                    said("평가액", apt_value.display_text()),
                ],
                note: Vec::new(),
                fold: Vec::new(),
            },
            Mark {
                id: "m-cash".to_owned(),
                x: Place::Band(0),
                y: Place::Band(1),
                shape: Shape::Filled,
                tone: Tone::Plain,
                text: Some("정상".to_owned()),
                amount: Some(cash_value.display_text()),
                needs_attention: false,
                index: Vec::new(),
                card: vec![said("잔액", cash_value.display_text())],
                note: Vec::new(),
                fold: Vec::new(),
            },
            Mark {
                id: "m-deposit".to_owned(),
                x: Place::Band(0),
                y: Place::Band(2),
                shape: Shape::Hollow,
                tone: Tone::Warn,
                text: Some("만기 확인".to_owned()),
                amount: Some(deposit_value.display_text()),
                needs_attention: true,
                index: Vec::new(),
                card: vec![said("만기일", "2027-03-01")],
                note: vec![said("메모", "갱신 여부 통지 필요")],
                fold: Vec::new(),
            },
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
    let period = TimeSpec::Period {
        start: "2026-01".to_owned(),
        end: "2026-12".to_owned(),
    };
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
    let chart = figures(
        "monthly-cashflow",
        "월간 현금흐름 (Monthly Cashflow)",
        "KRW",
        vec![said("기간", period.display_text())],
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

    SpaceModel {
        id: "cashflow".to_owned(),
        of: Vec::new(),
        is_kept_whole: false,
        charts: vec![chart],
    }
}

/// Renders the monochrome print-ready HTML page, MCP view shell HTML, and text outline.
#[must_use]
pub fn render_ledger() -> (String, String, String) {
    let spaces = vec![balance_sheet_space(), cashflow_space()];
    let completeness = DataCompleteness::Unavailable {
        reason: "은행 거래내역 CSV(bank-2026-12.csv)를 찾지 못했습니다.".to_owned(),
    };
    let bank_notice = NoticeModel {
        headline: "은행 자동 수집 데이터를 불러올 수 없습니다.".to_owned(),
        reason: Some("open failed: bank-2026-12.csv not found".to_owned()),
        severity: VerdictTone::Warn,
        explanation: Some("내보낸 CSV 파일을 지정된 경로에 두고 다시 실행하세요.".to_owned()),
        details: vec![said("경로", "~/ledger/imports/bank-2026-12.csv")],
        code_block: Some("import_dir = \"~/ledger/imports\"".to_owned()),
    };
    let outline = spaces
        .iter()
        .flat_map(|s| &s.charts)
        .map(chart_text)
        .collect::<Vec<_>>()
        .join("\n");

    let body = dioxus_ssr::render_element(rsx! {
        div { class: "w-page",
            AppFrame {
                brand: "accounting-ledger".to_owned(),
                fields: rsx! {
                    Field { label: "원장", value: "personal-2026.beancount".to_owned() }
                    Field { label: "기준 통화", value: "KRW".to_owned() }
                },
                CompletenessCallout { completeness: completeness.clone() }
                Spaces {
                    spaces,
                    lead: rsx! {
                        Verdict {
                            word: "미대사".to_owned(),
                            tone: VerdictTone::Warn,
                        }
                        CompletenessBadge { completeness }
                    },
                }
                Notice { model: bank_notice }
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
        "<!doctype html>\n<html lang=\"ko\" data-theme=\"light\">\n<head>\n<meta charset=\"utf-8\">\n<title>개인 회계 원장 예시</title>\n<style>{css}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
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
    fn accounting_ledger_renders_korean_monochrome_print_and_unavailable_notice() {
        let (page_html, mcp_html, outline) = render_ledger();
        assert!(page_html.starts_with("<!doctype html>\n<html lang=\"ko\" data-theme=\"light\">"));
        assert!(page_html.contains("word-break: keep-all;"));
        assert!(page_html.contains("@media print"));
        assert!(page_html.contains("data-completeness=\"unavailable\""));
        assert!(page_html.contains("class=\"w-notice\""));
        assert!(page_html.contains("강남 아파트 101호"));
        assert!(page_html.contains("84.95 m\u{b2}"));
        assert!(page_html.contains("\u{20a9}680,000,000 KRW"));
        assert!(!page_html.contains("text-transform"));

        assert!(mcp_html.contains("validateHostHandshake"));
        assert!(mcp_html.contains("accounting_ledger_page"));

        assert!(outline.contains("자산·부채 현황 \u{d7} 기준일 [balance-sheet]"));
        assert!(outline.contains("Assets:RealEstate"));
        assert!(outline.contains("월간 현금흐름 (Monthly Cashflow) [monthly-cashflow]"));
    }
}
