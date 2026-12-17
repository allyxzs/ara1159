use ara1159::nucleo::{build, demo_text, parse_input, to_json};
use std::io::{Read, Write};
use std::net::TcpListener;
fn lang_of(args: &[String]) -> String {
    args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].clone()).unwrap_or_else(|| "en".into())
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1159 1.0.0"),
        "demo" => print!("{}", demo_text(&lang_of(&args))),
        "plan" => {
            let path = args.get(1).expect("usage: ara1159 plan exemplo/plano.json");
            let body = std::fs::read_to_string(path).expect("read example");
            match parse_input(&body).and_then(|i| build(&i)) {
                Ok(p) => println!("{}", to_json(&p)),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        "grafico" => {
            let svg = ara1159::grafico::svg();
            match args.get(1) { Some(p) => std::fs::write(p, svg).expect("write chart"), None => print!("{}", svg) }
        }
        "serve" => serve(),
        _ => { eprintln!("usage: ara1159 [demo|plan <file>|grafico [path]|serve|--version] [--lang en|pt|es]"); std::process::exit(2); }
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", ara1159::web::PORT)).expect("bind 127.0.0.1");
    println!("ARA 1159 at http://127.0.0.1:{}", ara1159::web::PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
            let mut it = head.split_whitespace();
            let method = it.next().unwrap_or("GET"); let path = it.next().unwrap_or("/");
            let (status, ctype, out) = ara1159::web::handle(method, path, body);
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status, ctype, out.len(), out);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
