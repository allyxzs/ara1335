//! Core of ARA 1335 Poetry Curator: greedy anthology selection from poem
//! metadata (title, author, year, themes, line count). It maximises theme
//! coverage and era spread while balancing length; it never reads poem
//! texts and does not judge literary quality.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct Poem {
    pub title: String,
    pub author: String,
    pub year: i32,
    pub themes: Vec<String>,
    pub lines: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Selected {
    pub poem: Poem,
    pub pick: usize, // 1-based greedy pick order
    pub score: f64,
    pub new_themes: Vec<String>,
    pub new_era: bool,
    pub era: &'static str,
    pub bucket: &'static str, // short|medium|long
    pub note: String,         // English context note
}

#[derive(Debug, Clone, PartialEq)]
pub struct Anthology {
    pub target: usize,
    pub pool: usize,
    pub selection: Vec<Selected>, // chronological reading order
    pub themes_total: usize,
    pub themes_covered: usize,
    pub theme_coverage: f64, // percent, 0..100
    pub eras_total: usize,
    pub eras_covered: usize,
    pub authors: usize,
    pub total_lines: u32,
    pub avg_lines: f64,
    pub short: usize,
    pub medium: usize,
    pub long: usize,
    pub missing_themes: Vec<String>,
    pub missing_eras: Vec<&'static str>,
    pub theme_stats: Vec<(String, usize, usize)>, // theme, in pool, in selection
}

pub const ERAS: [&str; 7] = [
    "pre1500", "c1500", "c1700", "c1800", "early1900", "late1900", "c2000",
];

pub fn era(year: i32) -> &'static str {
    match year {
        y if y < 1500 => "pre1500",
        y if y < 1700 => "c1500",
        y if y < 1800 => "c1700",
        y if y < 1900 => "c1800",
        y if y < 1950 => "early1900",
        y if y < 2000 => "late1900",
        _ => "c2000",
    }
}

pub fn era_label_en(key: &str) -> &'static str {
    match key {
        "pre1500" => "before 1500",
        "c1500" => "1500s-1600s",
        "c1700" => "1700s",
        "c1800" => "1800s",
        "early1900" => "1900-1949",
        "late1900" => "1950-1999",
        _ => "2000s",
    }
}

pub fn bucket(lines: u32) -> &'static str {
    if lines <= 14 {
        "short"
    } else if lines <= 40 {
        "medium"
    } else {
        "long"
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn normalize_themes(raw: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in raw {
        let t = t.trim().to_lowercase();
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

fn validate(pool: &[Poem], target: usize) -> Result<Vec<Poem>, String> {
    if pool.is_empty() {
        return Err("empty collection: no poems".into());
    }
    if target == 0 {
        return Err("target size must be at least 1".into());
    }
    if target > pool.len() {
        return Err(format!(
            "target size {} exceeds collection of {} poems",
            target,
            pool.len()
        ));
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for p in pool {
        let title = p.title.trim().to_string();
        let author = p.author.trim().to_string();
        if title.is_empty() {
            return Err("poem without title".into());
        }
        if author.is_empty() {
            return Err(format!("poem '{}' without author", title));
        }
        if !(-3000..=2100).contains(&p.year) {
            return Err(format!("year out of -3000..2100 in '{}'", title));
        }
        if p.lines == 0 || p.lines > 10_000 {
            return Err(format!("line count out of 1..10000 in '{}'", title));
        }
        let themes = normalize_themes(&p.themes);
        if themes.is_empty() {
            return Err(format!("poem '{}' without themes", title));
        }
        let key = format!("{}|{}", title.to_lowercase(), author.to_lowercase());
        if !seen.insert(key) {
            return Err(format!("duplicate poem '{}' by {}", title, author));
        }
        out.push(Poem { title, author, year: p.year, themes, lines: p.lines });
    }
    Ok(out)
}

/// Greedy selection: at each step pick the poem with the best marginal gain
/// (new themes weigh most, then a new era, a new author, length-bucket
/// balance and closeness to the pool's median length). Deterministic
/// tie-breaks: more themes, earlier year, title, author.
pub fn curate(pool: &[Poem], target: usize) -> Result<Anthology, String> {
    let pool = validate(pool, target)?;

    let mut sorted_lines: Vec<u32> = pool.iter().map(|p| p.lines).collect();
    sorted_lines.sort_unstable();
    let median = sorted_lines[sorted_lines.len() / 2] as f64;

    let mut chosen: Vec<usize> = Vec::new();
    let mut covered_themes: BTreeSet<String> = BTreeSet::new();
    let mut covered_eras: BTreeSet<&'static str> = BTreeSet::new();
    let mut covered_authors: BTreeSet<String> = BTreeSet::new();
    let mut bucket_counts = [0usize; 3]; // short, medium, long
    let mut picks: Vec<Selected> = Vec::new();

    let bucket_idx = |b: &str| match b {
        "short" => 0,
        "medium" => 1,
        _ => 2,
    };

    for pick in 1..=target {
        let mut best: Option<(usize, f64, Vec<String>, bool)> = None;
        for (i, p) in pool.iter().enumerate() {
            if chosen.contains(&i) {
                continue;
            }
            let new_themes: Vec<String> = p
                .themes
                .iter()
                .filter(|t| !covered_themes.contains(*t))
                .cloned()
                .collect();
            let new_era = !covered_eras.contains(era(p.year));
            let new_author = !covered_authors.contains(&p.author.to_lowercase());
            let bucket_bonus = 1.0 / (1.0 + bucket_counts[bucket_idx(bucket(p.lines))] as f64);
            let closeness = 1.0 / (1.0 + (p.lines as f64 - median).abs() / median.max(1.0));
            let score = round2(
                3.0 * new_themes.len() as f64
                    + if new_era { 2.0 } else { 0.0 }
                    + if new_author { 1.0 } else { 0.0 }
                    + bucket_bonus
                    + 0.5 * closeness,
            );
            let better = match &best {
                None => true,
                Some((bi, bs, _, _)) => {
                    let b = &pool[*bi];
                    score > *bs
                        || (score == *bs
                            && (p.themes.len() > b.themes.len()
                                || (p.themes.len() == b.themes.len()
                                    && (p.year < b.year
                                        || (p.year == b.year
                                            && (p.title < b.title
                                                || (p.title == b.title
                                                    && p.author < b.author)))))))
                }
            };
            if better {
                best = Some((i, score, new_themes, new_era));
            }
        }
        let (i, score, new_themes, new_era) = best.expect("target <= pool size");
        let p = pool[i].clone();
        for t in &p.themes {
            covered_themes.insert(t.clone());
        }
        covered_eras.insert(era(p.year));
        covered_authors.insert(p.author.to_lowercase());
        bucket_counts[bucket_idx(bucket(p.lines))] += 1;
        chosen.push(i);
        let note = format!(
            "{} · {} · {} lines ({}) · {}",
            p.year,
            era_label_en(era(p.year)),
            p.lines,
            bucket(p.lines),
            if new_themes.is_empty() {
                "deepens themes already present".to_string()
            } else {
                format!("introduces {}", new_themes.join(", "))
            }
        );
        picks.push(Selected {
            era: era(p.year),
            bucket: bucket(p.lines),
            poem: p,
            pick,
            score,
            new_themes,
            new_era,
            note,
        });
    }

    // Reading order: chronological.
    let mut selection = picks;
    selection.sort_by(|a, b| {
        a.poem
            .year
            .cmp(&b.poem.year)
            .then(a.poem.author.cmp(&b.poem.author))
            .then(a.poem.title.cmp(&b.poem.title))
    });

    let all_themes: BTreeSet<String> =
        pool.iter().flat_map(|p| p.themes.iter().cloned()).collect();
    let pool_eras: BTreeSet<&'static str> = pool.iter().map(|p| era(p.year)).collect();
    let theme_stats: Vec<(String, usize, usize)> = all_themes
        .iter()
        .map(|t| {
            (
                t.clone(),
                pool.iter().filter(|p| p.themes.contains(t)).count(),
                selection.iter().filter(|s| s.poem.themes.contains(t)).count(),
            )
        })
        .collect();
    let missing_themes: Vec<String> = all_themes
        .iter()
        .filter(|t| !covered_themes.contains(*t))
        .cloned()
        .collect();
    let missing_eras: Vec<&'static str> = ERAS
        .iter()
        .copied()
        .filter(|e| pool_eras.contains(e) && !covered_eras.contains(e))
        .collect();
    let total_lines: u32 = selection.iter().map(|s| s.poem.lines).sum();

    Ok(Anthology {
        target,
        pool: pool.len(),
        themes_total: all_themes.len(),
        themes_covered: covered_themes.len(),
        theme_coverage: round1(covered_themes.len() as f64 * 100.0 / all_themes.len() as f64),
        eras_total: pool_eras.len(),
        eras_covered: covered_eras.len(),
        authors: covered_authors.len(),
        total_lines,
        avg_lines: round1(total_lines as f64 / target as f64),
        short: bucket_counts[0],
        medium: bucket_counts[1],
        long: bucket_counts[2],
        missing_themes,
        missing_eras,
        theme_stats,
        selection,
    })
}

pub fn demo_target() -> usize {
    6
}

/// Fixed fictional collection (invented titles/authors), reference 2026-12-17.
pub fn demo_pool() -> Vec<Poem> {
    let p = |title: &str, author: &str, year: i32, themes: &[&str], lines: u32| Poem {
        title: title.into(),
        author: author.into(),
        year,
        themes: themes.iter().map(|t| t.to_string()).collect(),
        lines,
    };
    vec![
        p("Harbor at First Light", "Mara Vell", 1894, &["sea", "night", "memory"], 18),
        p("The Cartographer's Daughter", "Ines Prado", 1912, &["city", "memory", "exile"], 32),
        p("Winter Apiary", "Tomas Rey", 1968, &["nature", "childhood"], 14),
        p("Letters Never Sent", "Alba Norte", 1935, &["love", "war", "memory"], 24),
        p("Neon Psalm", "Rui Canto", 2008, &["city", "faith", "night"], 16),
        p("Salt and Cedar", "Lina Mar", 1789, &["sea", "nature"], 44),
        p("A Field of Bells", "Oren Vale", 1820, &["faith", "nature", "childhood"], 12),
        p("The Night Train North", "Vera Luz", 1957, &["exile", "night", "city"], 28),
        p("Mango Season", "Caio Serra", 1984, &["childhood", "nature", "love"], 20),
        p("Iron and Jasmine", "Sofia Brava", 1901, &["war", "city", "faith"], 36),
        p("What the River Keeps", "Ana Foz", 2019, &["sea", "memory", "nature"], 22),
        p("Small Hours", "Ines Prado", 1948, &["night", "love"], 10),
    ]
}

pub fn summary_json(a: &Anthology) -> String {
    let esc = crate::json::escape;
    let items: Vec<String> = a
        .selection
        .iter()
        .map(|s| {
            let themes: Vec<String> =
                s.poem.themes.iter().map(|t| format!("\"{}\"", esc(t))).collect();
            let newt: Vec<String> =
                s.new_themes.iter().map(|t| format!("\"{}\"", esc(t))).collect();
            format!(
                "{{\"title\":\"{}\",\"author\":\"{}\",\"year\":{},\"era\":\"{}\",\"themes\":[{}],\"lines\":{},\"bucket\":\"{}\",\"pick\":{},\"score\":{:.2},\"new_themes\":[{}],\"new_era\":{},\"note\":\"{}\"}}",
                esc(&s.poem.title), esc(&s.poem.author), s.poem.year, s.era,
                themes.join(","), s.poem.lines, s.bucket, s.pick, s.score,
                newt.join(","), s.new_era, esc(&s.note)
            )
        })
        .collect();
    let stats: Vec<String> = a
        .theme_stats
        .iter()
        .map(|(t, pool, sel)| {
            format!("{{\"theme\":\"{}\",\"pool\":{},\"selected\":{}}}", esc(t), pool, sel)
        })
        .collect();
    let missing_t: Vec<String> =
        a.missing_themes.iter().map(|t| format!("\"{}\"", esc(t))).collect();
    let missing_e: Vec<String> =
        a.missing_eras.iter().map(|e| format!("\"{}\"", e)).collect();
    format!(
        "{{\"agent\":\"ara1335\",\"date\":\"2026-12-17\",\"target\":{},\"pool\":{},\"themes_total\":{},\"themes_covered\":{},\"theme_coverage\":{:.1},\"eras_total\":{},\"eras_covered\":{},\"authors\":{},\"total_lines\":{},\"avg_lines\":{:.1},\"buckets\":{{\"short\":{},\"medium\":{},\"long\":{}}},\"missing_themes\":[{}],\"missing_eras\":[{}],\"theme_stats\":[{}],\"selection\":[{}]}}",
        a.target, a.pool, a.themes_total, a.themes_covered, a.theme_coverage,
        a.eras_total, a.eras_covered, a.authors, a.total_lines, a.avg_lines,
        a.short, a.medium, a.long,
        missing_t.join(","), missing_e.join(","), stats.join(","), items.join(",")
    )
}
