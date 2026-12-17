use crate::nucleo::{curate, demo_pool, demo_target, Anthology};

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Theme coverage bars (selected vs collection) for an anthology,
/// deterministic byte-for-byte.
pub fn chart_svg_for(a: &Anthology) -> String {
    let rows = a.theme_stats.len();
    let height = 150 + rows * 46;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Theme coverage of the anthology\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#1b0f2e\"/><text x=\"40\" y=\"48\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f5f0ff\">ARA 1335 — Theme coverage (selected / in collection)</text>\n",
        height
    ));
    out.push_str(&format!(
        "<text x=\"40\" y=\"78\" font-family=\"monospace\" font-size=\"16\" fill=\"#c4b5fd\">{} of {} poems · {} of {} themes ({:.1}%) · {} of {} eras</text>\n",
        a.target, a.pool, a.themes_covered, a.themes_total, a.theme_coverage,
        a.eras_covered, a.eras_total
    ));
    let shades = ["#c4b5fd", "#a78bfa", "#8b5cf6", "#f0abfc", "#ddd6fe", "#7c3aed"];
    for (i, (theme, pool, selected)) in a.theme_stats.iter().enumerate() {
        let y = 104 + i * 46;
        let w_pool = *pool as f64 / a.pool.max(1) as f64 * 460.0;
        let w_sel = *selected as f64 / a.pool.max(1) as f64 * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ede9fe\">{}</text>",
            y + 22,
            xml_escape(theme)
        ));
        out.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"8\" fill=\"#3b2a5e\"/>",
            y, w_pool
        ));
        if *selected > 0 {
            out.push_str(&format!(
                "<rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"8\" fill=\"{}\"/>",
                y,
                w_sel,
                shades[i % shades.len()]
            ));
        }
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{} / {}</text>\n",
            232.0 + w_pool,
            y + 22,
            selected,
            pool
        ));
    }
    out.push_str("</svg>\n");
    out
}

pub fn chart_svg() -> String {
    let a = curate(&demo_pool(), demo_target()).expect("demo collection is valid");
    chart_svg_for(&a)
}
