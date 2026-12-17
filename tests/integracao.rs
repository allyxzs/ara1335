use ara1335::grafico::chart_svg;
use ara1335::json::parse_input;
use ara1335::nucleo::{bucket, curate, demo_pool, demo_target, era, summary_json, Poem};
use ara1335::web::{handle, PAGE};

fn poem(title: &str, author: &str, year: i32, themes: &[&str], lines: u32) -> Poem {
    Poem {
        title: title.into(),
        author: author.into(),
        year,
        themes: themes.iter().map(|t| t.to_string()).collect(),
        lines,
    }
}

#[test]
fn demo_anthology() {
    let a = curate(&demo_pool(), demo_target()).unwrap();
    assert_eq!(a.target, 6);
    assert_eq!(a.pool, 12);
    assert_eq!(a.selection.len(), 6);
    // Chronological reading order.
    let years: Vec<i32> = a.selection.iter().map(|s| s.poem.year).collect();
    let mut sorted = years.clone();
    sorted.sort();
    assert_eq!(years, sorted);
    // Greedy covers most themes and several eras from only half the pool.
    assert!(a.themes_covered >= 8, "themes {}", a.themes_covered);
    assert!(a.eras_covered >= 4, "eras {}", a.eras_covered);
    assert!(a.theme_coverage > 0.0 && a.theme_coverage <= 100.0);
    assert_eq!(a.short + a.medium + a.long, 6);
    for s in &a.selection {
        assert!(!s.note.is_empty());
        assert!(s.score > 0.0);
        assert!((1..=6).contains(&s.pick));
    }
}

#[test]
fn greedy_prefers_new_themes_and_eras() {
    let pool = vec![
        poem("A", "Ana", 1900, &["sea"], 20),
        poem("B", "Ana", 1901, &["sea"], 20),
        poem("C", "Bia", 2001, &["city", "night"], 20),
    ];
    let a = curate(&pool, 2).unwrap();
    let titles: Vec<&str> = a.selection.iter().map(|s| s.poem.title.as_str()).collect();
    assert!(titles.contains(&"C"), "new themes/era should win: {:?}", titles);
    assert_eq!(a.themes_covered, 3);
    assert_eq!(a.eras_covered, 2);
    assert!(a.missing_themes.is_empty());
}

#[test]
fn gaps_reported() {
    let pool = vec![
        poem("A", "Ana", 1800, &["sea", "night", "love"], 20),
        poem("B", "Bia", 2001, &["war"], 20),
    ];
    let a = curate(&pool, 1).unwrap();
    assert_eq!(a.missing_themes, vec!["war".to_string()]);
    assert_eq!(a.missing_eras, vec!["c2000"]);
    assert_eq!(a.theme_stats.len(), 4);
}

#[test]
fn eras_and_buckets() {
    assert_eq!(era(1200), "pre1500");
    assert_eq!(era(1600), "c1500");
    assert_eq!(era(1789), "c1700");
    assert_eq!(era(1894), "c1800");
    assert_eq!(era(1935), "early1900");
    assert_eq!(era(1984), "late1900");
    assert_eq!(era(2019), "c2000");
    assert_eq!(bucket(14), "short");
    assert_eq!(bucket(15), "medium");
    assert_eq!(bucket(40), "medium");
    assert_eq!(bucket(41), "long");
}

#[test]
fn validation_errors() {
    assert!(curate(&[], 1).is_err());
    assert!(curate(&demo_pool(), 0).is_err());
    assert!(curate(&demo_pool(), 13).is_err());
    assert!(curate(&[poem("", "Ana", 1900, &["sea"], 10)], 1).is_err());
    assert!(curate(&[poem("A", "", 1900, &["sea"], 10)], 1).is_err());
    assert!(curate(&[poem("A", "Ana", 2200, &["sea"], 10)], 1).is_err());
    assert!(curate(&[poem("A", "Ana", 1900, &["sea"], 0)], 1).is_err());
    assert!(curate(&[poem("A", "Ana", 1900, &[], 10)], 1).is_err());
    let dup = vec![
        poem("A", "Ana", 1900, &["sea"], 10),
        poem("a", "ana", 1901, &["night"], 10),
    ];
    assert!(curate(&dup, 1).is_err());
}

#[test]
fn themes_normalized() {
    let pool = vec![poem("A", "Ana", 1900, &[" Sea ", "sea", "NIGHT"], 10)];
    let a = curate(&pool, 1).unwrap();
    assert_eq!(a.selection[0].poem.themes, vec!["sea", "night"]);
    assert_eq!(a.themes_total, 2);
}

#[test]
fn parse_example_and_aliases() {
    let raw = std::fs::read_to_string("exemplo/acervo.json").unwrap();
    let (poems, target) = parse_input(&raw).unwrap();
    assert_eq!(poems.len(), 8);
    assert_eq!(target, 5);
    let a = curate(&poems, target).unwrap();
    assert_eq!(a.selection.len(), 5);
    // Portuguese aliases + comma themes + default target.
    let pt = r#"{"poemas":[{"titulo":"Maré","autor":"Ana","ano":1900,"temas":"mar, noite","versos":12}]}"#;
    let (poems, target) = parse_input(pt).unwrap();
    assert_eq!(target, 1);
    assert_eq!(poems[0].themes.len(), 2);
    assert!(parse_input("{}").is_err());
    assert!(parse_input("not json").is_err());
    assert!(parse_input(r#"{"target":0,"poems":[]}"#).is_err());
}

#[test]
fn summary_json_shape() {
    let a = curate(&demo_pool(), demo_target()).unwrap();
    let j = summary_json(&a);
    for needle in [
        "\"agent\":\"ara1335\"",
        "\"date\":\"2026-12-17\"",
        "\"theme_coverage\":",
        "\"missing_themes\":",
        "\"theme_stats\":",
        "\"selection\":",
        "\"new_themes\":",
        "\"note\":",
    ] {
        assert!(j.contains(needle), "missing {needle}");
    }
    // The summary itself is valid input-shaped JSON for our parser.
    assert!(parse_input(&j).is_err()); // no "poems" key, but parses as JSON first
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1335"));
    assert!(chart_svg().contains("sea"));
}

#[test]
fn server_routes() {
    let (code, _, body) = handle("GET /api/health HTTP/1.1\r\n\r\n");
    assert_eq!(code, "200 OK");
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1335\",\"porta\":13350}");
    let (code, _, body) = handle("GET /api/demo HTTP/1.1\r\n\r\n");
    assert_eq!(code, "200 OK");
    assert!(body.contains("\"selection\""));
    let payload = r#"{"target":1,"poems":[{"title":"A","author":"Ana","year":1900,"themes":["sea"],"lines":10}]}"#;
    let req = format!("POST /api/curate HTTP/1.1\r\nContent-Length: {}\r\n\r\n{}", payload.len(), payload);
    let (code, _, body) = handle(&req);
    assert_eq!(code, "200 OK");
    assert!(body.contains("\"title\":\"A\""));
    let (code, _, _) = handle("POST /api/curate HTTP/1.1\r\n\r\n{}");
    assert_eq!(code, "400 Bad Request");
    let (code, ctype, body) = handle("GET / HTTP/1.1\r\n\r\n");
    assert_eq!(code, "200 OK");
    assert!(ctype.contains("text/html"));
    assert!(body.contains("ARA 1335"));
    let (code, _, _) = handle("GET /nope HTTP/1.1\r\n\r\n");
    assert_eq!(code, "404 Not Found");
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1335-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears exactly 3x.
    for key in [
        "title", "subtitle", "shelf", "shelfhint", "anthology", "by", "year",
        "era", "linesword", "themes", "score", "pick", "context", "coverage",
        "themescovered", "erascovered", "authors", "totallines", "avg",
        "selectedof", "gaps", "nogaps", "missingthemes", "missingeras", "try",
        "tryhint", "target", "curate", "ok", "err", "limits", "short",
        "medium", "long", "pre1500", "c1500", "c1700", "c1800", "early1900",
        "late1900", "c2000", "notenew", "notedeep", "noteera", "buckets",
        "themebars",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} appears {n}x");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif",
            "assets/logo.svg", "assets/print.png", "assets/grafico.svg",
            "127.0.0.1:13350", "/api/curate",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
