//! Gradual plan core: weekly ramp capped at +10%, milestones every 4 weeks.
#[derive(Debug, Clone)]
pub struct Input { pub age: f64, pub weeks: f64, pub start_minutes: f64, pub target_minutes: f64, pub sessions_per_week: f64 }
#[derive(Debug, Clone)]
pub struct Week { pub week: u32, pub minutes: f64, pub milestone: bool }
#[derive(Debug, Clone)]
pub struct Plan { pub weeks: Vec<Week>, pub final_minutes: f64, pub total_minutes: f64,
    pub total_sessions: u32, pub milestones: u32, pub rest_days_per_week: u32, pub age_band: String }

pub fn demo_input() -> Input { Input { age: 8.0, weeks: 8.0, start_minutes: 15.0, target_minutes: 25.0, sessions_per_week: 3.0 } }

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn build(input: &Input) -> Result<Plan, String> {
    if !(3.0..=17.0).contains(&input.age) { return Err("age must be 3-17".into()); }
    if !(2.0..=24.0).contains(&input.weeks) || input.weeks.fract() != 0.0 { return Err("weeks must be an integer 2-24".into()); }
    if !(1.0..=120.0).contains(&input.start_minutes) { return Err("start_minutes must be 1-120".into()); }
    if !(1.0..=180.0).contains(&input.target_minutes) || input.target_minutes < input.start_minutes {
        return Err("target_minutes must be >= start_minutes and <= 180".into()); }
    if !(1.0..=6.0).contains(&input.sessions_per_week) || input.sessions_per_week.fract() != 0.0 {
        return Err("sessions_per_week must be an integer 1-6".into()); }
    let n = input.weeks as u32; let sessions = input.sessions_per_week as u32;
    let mut weeks = Vec::new(); let mut cur = input.start_minutes; let mut total = 0.0;
    for w in 1..=n {
        if w > 1 { cur = (cur * 1.10).min(input.target_minutes); }
        let minutes = round1(cur);
        total += minutes * sessions as f64;
        weeks.push(Week { week: w, minutes, milestone: w % 4 == 0 || w == n });
    }
    let milestones = weeks.iter().filter(|w| w.milestone).count() as u32;
    let final_minutes = weeks.last().map(|w| w.minutes).unwrap_or(0.0);
    let age_band = if input.age <= 6.0 { "3-6" } else if input.age <= 11.0 { "7-11" } else { "12-17" }.to_string();
    Ok(Plan { weeks, final_minutes, total_minutes: round1(total), total_sessions: n * sessions,
        milestones, rest_days_per_week: 7 - sessions, age_band })
}

pub fn parse_input(body: &str) -> Result<Input, String> {
    let g = |k: &str| crate::json::num(body, k).ok_or_else(|| format!("missing {}", k));
    Ok(Input { age: g("age")?, weeks: g("weeks")?, start_minutes: g("start_minutes")?,
        target_minutes: g("target_minutes")?, sessions_per_week: g("sessions_per_week")? })
}

pub fn to_json(p: &Plan) -> String {
    let weeks: Vec<String> = p.weeks.iter().map(|w| format!(
        "{{\"week\":{},\"minutes\":{},\"milestone\":{}}}", w.week, fmt(w.minutes), w.milestone)).collect();
    format!("{{\"weeks\":[{}],\"final_minutes\":{},\"total_minutes\":{},\"total_sessions\":{},\"milestones\":{},\"rest_days_per_week\":{},\"age_band\":\"{}\"}}",
        weeks.join(","), fmt(p.final_minutes), fmt(p.total_minutes), p.total_sessions, p.milestones, p.rest_days_per_week, p.age_band)
}
pub fn fmt(v: f64) -> String { if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{:.1}", v) } }

pub fn demo_text(lang: &str) -> String {
    let p = build(&demo_input()).unwrap();
    let (title, fin, tot, mile) = match lang {
        "pt" => ("Plano de Crianças", "sessão final", "prática total", "conquistas"),
        "es" => ("Plan Gradual para Niños", "sesión final", "práctica total", "hitos"),
        _ => ("Kids Gradual Plans", "final session", "total practice", "milestones"),
    };
    let mut s = format!("ARA 1159 — {} (demo, 2026-12-17)\n", title);
    for w in &p.weeks {
        s += &format!("- week {:>2}  {:>5} min{}\n", w.week, fmt(w.minutes), if w.milestone { "  * milestone" } else { "" });
    }
    s += &format!("{} {} min · {} {} min · {} sessions · {} {}\n",
        fin, fmt(p.final_minutes), tot, fmt(p.total_minutes), p.total_sessions, p.milestones, mile);
    s
}
