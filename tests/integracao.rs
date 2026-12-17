use ara1159::nucleo::{build, demo_input, Input};
use ara1159::web::{handle, pagina};
fn keys(segment: &str) -> Vec<String> {
    let mut out = Vec::new(); let b: Vec<char> = segment.chars().collect(); let mut i = 0;
    while i < b.len() {
        let prev = (0..i).rev().find(|&k| b[k] != ' ').map(|k| b[k]);
        if b[i] == '"' && (i == 0 || prev == Some('{') || prev == Some(',')) {
            let mut j = i + 1; let mut k = String::new();
            while j < b.len() && b[j] != '"' { k.push(b[j]); j += 1; }
            if j + 1 < b.len() && b[j+1] == ':' { out.push(k); }
            i = j;
        }
        i += 1;
    }
    out
}
#[test] fn ramp_is_capped_and_reaches_target() {
    let p = build(&demo_input()).unwrap();
    assert_eq!(p.final_minutes, 25.0); assert_eq!(p.weeks.len(), 8);
    for w in p.weeks.windows(2) { assert!(w[1].minutes <= w[0].minutes * 1.10 + 0.11); }
    assert_eq!(p.milestones, 2); assert_eq!(p.rest_days_per_week, 4);
}
#[test] fn validation_rejects_bad_input() {
    let mut i = demo_input(); i.age = 2.0; assert!(build(&i).is_err());
    let mut i = demo_input(); i.target_minutes = 5.0; assert!(build(&i).is_err());
    let i = Input { age: 8.0, weeks: 1.0, start_minutes: 10.0, target_minutes: 20.0, sessions_per_week: 3.0 };
    assert!(build(&i).is_err());
}
#[test] fn health_and_demo_api() {
    let (s, _, b) = handle("GET", "/api/health", "");
    assert_eq!(s, 200); assert!(b.contains("\"agente\":\"ara1159\"")); assert!(b.contains("11590"));
    let (s, _, b) = handle("POST", "/api/plan", "{\"age\":8,\"weeks\":8,\"start_minutes\":15,\"target_minutes\":25,\"sessions_per_week\":3}");
    assert_eq!(s, 200); assert!(b.contains("\"final_minutes\":25"));
    let (s, _, _) = handle("POST", "/api/plan", "{}"); assert_eq!(s, 400);
}
#[test] fn trilingual_page_and_readmes() {
    let page = pagina();
    assert!(page.contains("localStorage")); assert!(page.contains("ara1159-lang"));
    let en = page.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = page.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = page.split("\"es\": {").nth(1).unwrap().split("}};").next().unwrap();
    assert_eq!(keys(en), keys(pt)); assert_eq!(keys(en), keys(es));
    assert!(keys(en).len() >= 20);
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
    }
}
#[test] fn chart_is_deterministic() { assert_eq!(ara1159::grafico::svg(), ara1159::grafico::svg()); }
