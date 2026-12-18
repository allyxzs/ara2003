use ara2003::grafico::chart_svg;
use ara2003::json::parse_input;
use ara2003::nucleo::{compute, demo_input, outcome_json, Outcome};
use ara2003::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(o: &Outcome) {
    println!("ARA 2003 — Delivery Drone Planner (demo, 2026-12-18)");
    println!("verdict: {}", o.verdict);
    for mt in &o.metrics {
        if mt.unit.is_empty() {
            println!("- {}: {:.2}", mt.key, mt.value);
        } else {
            println!("- {}: {:.2} {}", mt.key, mt.value, mt.unit);
        }
    }
    if o.warnings.is_empty() {
        println!("warnings: none");
    } else {
        println!("warnings: {}", o.warnings.join(", "));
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
    let listener = TcpListener::bind("127.0.0.1:20030").expect("bind 127.0.0.1:20030");
    println!("ARA 2003 Delivery Drone Planner at http://127.0.0.1:20030");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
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
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara2003\",\"porta\":20030}");
        } else if first.starts_with("GET /api/demo") {
            let o = compute(&demo_input()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &outcome_json(&o));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|i| compute(&i)) {
                Ok(o) => respond(&mut stream, "200 OK", "application/json", &outcome_json(&o)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara2003 1.0.0"),
        "demo" => show(&compute(&demo_input()).unwrap()),
        "plan" => {
            let path = args.get(1).expect("usage: ara2003 plan exemplo/entrada.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let input = parse_input(&raw).expect("parse input");
            show(&compute(&input).expect("compute"));
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version");
            std::process::exit(2);
        }
    }
}
