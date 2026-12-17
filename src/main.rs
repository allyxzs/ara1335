use ara1335::grafico::chart_svg;
use ara1335::json::parse_input;
use ara1335::nucleo::{curate, demo_pool, demo_target, Anthology};
use ara1335::web::handle;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(a: &Anthology, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1335 — Curador de Poesia (demo, 2026-12-17)",
        "es" => "ARA 1335 — Curador de Poesía (demo, 2026-12-17)",
        _ => "ARA 1335 — Poetry Curator (demo, 2026-12-17)",
    };
    println!("{}", title);
    for (i, s) in a.selection.iter().enumerate() {
        println!(
            "{}. \"{}\" — {} ({}) [{}] {} lines · score {:.2} · {}",
            i + 1,
            s.poem.title,
            s.poem.author,
            s.poem.year,
            s.poem.themes.join(", "),
            s.poem.lines,
            s.score,
            s.note
        );
    }
    println!(
        "{} of {} poems · themes {}/{} ({:.1}%) · eras {}/{} · {} authors · {} lines (avg {:.1}) · short {} medium {} long {}",
        a.target, a.pool, a.themes_covered, a.themes_total, a.theme_coverage,
        a.eras_covered, a.eras_total, a.authors, a.total_lines, a.avg_lines,
        a.short, a.medium, a.long
    );
    if a.missing_themes.is_empty() && a.missing_eras.is_empty() {
        println!("gaps: none");
    } else {
        println!(
            "gaps: themes [{}] eras [{}]",
            a.missing_themes.join(", "),
            a.missing_eras.join(", ")
        );
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13350").expect("bind 127.0.0.1:13350");
    println!("ARA 1335 Poetry Curator at http://127.0.0.1:13350");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let (code, ctype, body) = handle(&req);
        respond(&mut stream, &code, &ctype, &body);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1335 1.0.0"),
        "demo" => show(&curate(&demo_pool(), demo_target()).unwrap(), lang),
        "curate" | "curadoria" => {
            let path = args.get(1).expect("usage: ara1335 curate exemplo/acervo.json");
            let raw = std::fs::read_to_string(path).expect("read collection");
            let (poems, target) = parse_input(&raw).expect("parse collection");
            show(&curate(&poems, target).expect("curate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!(
                "commands: demo | curate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"
            );
            std::process::exit(2);
        }
    }
}
