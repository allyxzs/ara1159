//! Local HTTP routing (pure handler, testable without sockets).
use crate::nucleo::{build, demo_input, parse_input, to_json};
pub const PORT: u16 = 11590;
pub fn pagina() -> &'static str { PAGE }
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    let route = path.split('?').next().unwrap_or(path);
    match (method, route) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1159\",\"porta\":{}}}", PORT)),
        ("GET", "/api/demo") => (200, "application/json", to_json(&build(&demo_input()).unwrap())),
        ("POST", "/api/plan") => match parse_input(body).and_then(|i| build(&i)) {
            Ok(p) => (200, "application/json", to_json(&p)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", crate::json::esc(&e))),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}
const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1159</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#fb923c55,transparent),radial-gradient(820px 520px at 112% 112%,#facc1544,transparent),#170f08;color:#f4f7fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e6edf5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#fb923c,#facc15);color:#10131c}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}.sub{color:#c3cede;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(290px,430px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.big{font-size:clamp(48px,8vw,76px);font-weight:850;line-height:1;color:#fb923c}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px;margin-top:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;overflow-wrap:anywhere}
.kpi b{font-size:clamp(22px,3vw,32px);display:block}.kpi span{color:#b9c7d8;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
label{display:block;margin:12px 0;color:#c3cede;font-size:14px}
input,textarea{width:100%;margin-top:6px;border-radius:14px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#fff;padding:12px;font-size:16px}
textarea{min-height:150px;font-family:monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:13px 24px;font-weight:850;background:linear-gradient(90deg,#fb923c,#facc15);color:#10131c;cursor:pointer;margin-top:10px}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:11px 15px;border-radius:15px;background:rgba(255,255,255,.06);margin-top:9px;border-left:6px solid #fb923c;overflow-wrap:anywhere}
.note{color:#aebdd0;font-size:14px;line-height:1.55;margin-top:18px}
.split{display:grid;grid-template-columns:1fr 1fr;gap:0;border-radius:20px;overflow:hidden;border:1px solid rgba(255,255,255,.16)}.split>div{padding:20px;min-height:230px}.split .l{background:linear-gradient(160deg,#fb923c33,transparent)}.split .r{background:linear-gradient(200deg,#facc1526,transparent);text-align:center}.stairs{display:flex;align-items:flex-end;gap:7px;height:170px}.stairs i{flex:1;border-radius:8px 8px 0 0;background:linear-gradient(180deg,#facc15,#fb923c);display:block;transition:height .5s}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1159</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div class="split"><div class="l"><div class="stairs" id="stairs"></div></div><div class="r"><div class="big" id="big">–</div><p data-i18n="k_final"></p><p class="note" id="restline"></p></div></div><p class="note" data-i18n="heronote"></p></section>
<section class="card"><h2 data-i18n="results"></h2><div class="kpis" id="kpis"></div><div id="list"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="form"></h2><p class="note" data-i18n="formhint"></p>
<label><span data-i18n="f_age"></span><input id="f-age" type="number" value="8" min="3" max="17"></label>
<label><span data-i18n="f_weeks"></span><input id="f-weeks" type="number" value="8" min="2" max="24"></label>
<label><span data-i18n="f_start"></span><input id="f-start" type="number" value="15" min="1" max="120"></label>
<label><span data-i18n="f_target"></span><input id="f-target" type="number" value="25" min="1" max="180"></label>
<label><span data-i18n="f_sessions"></span><input id="f-sessions" type="number" value="3" min="1" max="6"></label>
<button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p><p class="note" data-i18n="privacy"></p>
</div>
<script>
const I18N={"en": {"title": "Kids Gradual Plans", "subtitle": "Small steps, week by week — a gentle ramp for kids' practice, on your machine only.", "ok": "Updated locally.", "err": "Check the values and try again.", "limits": "A planning organizer, not medical, psychological or pedagogical advice. It does not replace a pediatrician, teacher or any professional; respect the child's pace, sleep and play, and stop if there is pain or distress.", "privacy": "Local and private: 127.0.0.1 only, no account, no telemetry, nothing leaves this machine.", "hero": "The staircase", "heronote": "Left: session length climbing gently. Right: where the plan lands. Increases are capped at +10% per week.", "results": "Plan summary", "form": "Build a gradual plan", "formhint": "Age, weeks and session minutes. The ramp never jumps more than 10% in a week.", "run": "Build plan", "f_age": "Child age (years)", "f_weeks": "Weeks (2-24)", "f_start": "Start minutes per session", "f_target": "Target minutes per session", "f_sessions": "Sessions per week (1-6)", "k_final": "Final session min", "k_total": "Total practice min", "k_sessions": "Total sessions", "k_milestones": "Milestones", "week": "Week", "min": "min", "milestone": "milestone", "rest": "rest days/week"}, "pt": {"title": "Plano de Crianças", "subtitle": "Passinhos semana a semana — uma rampa gentil para a prática das crianças, só na sua máquina.", "ok": "Atualizado localmente.", "err": "Confira os valores e tente de novo.", "limits": "Um organizador de planejamento, não orientação médica, psicológica ou pedagógica. Não substitui pediatra, professor nem qualquer profissional; respeite o ritmo, o sono e a brincadeira da criança e pare se houver dor ou sofrimento.", "privacy": "Local e privado: só 127.0.0.1, sem conta, sem telemetria, nada sai desta máquina.", "hero": "A escadinha", "heronote": "Esquerda: o tempo da sessão subindo com gentileza. Direita: onde o plano chega. Os aumentos são limitados a +10% por semana.", "results": "Resumo do plano", "form": "Monte um plano gradual", "formhint": "Idade, semanas e minutos por sessão. A rampa nunca salta mais de 10% numa semana.", "run": "Montar plano", "f_age": "Idade da criança (anos)", "f_weeks": "Semanas (2-24)", "f_start": "Minutos iniciais por sessão", "f_target": "Minutos alvo por sessão", "f_sessions": "Sessões por semana (1-6)", "k_final": "Sessão final min", "k_total": "Prática total min", "k_sessions": "Sessões no total", "k_milestones": "Conquistas", "week": "Semana", "min": "min", "milestone": "conquista", "rest": "dias de descanso/semana"}, "es": {"title": "Plan Gradual para Niños", "subtitle": "Pasitos semana a semana — una rampa suave para la práctica infantil, solo en tu máquina.", "ok": "Actualizado localmente.", "err": "Revisa los valores e inténtalo de nuevo.", "limits": "Un organizador de planificación, no consejo médico, psicológico ni pedagógico. No sustituye a un pediatra, docente ni a ningún profesional; respeta el ritmo, el sueño y el juego del niño y detente si hay dolor o malestar.", "privacy": "Local y privado: solo 127.0.0.1, sin cuenta, sin telemetría, nada sale de esta máquina.", "hero": "La escalerilla", "heronote": "Izquierda: la duración de la sesión subiendo con suavidad. Derecha: adónde llega el plan. Los aumentos se limitan a +10% por semana.", "results": "Resumen del plan", "form": "Crea un plan gradual", "formhint": "Edad, semanas y minutos por sesión. La rampa nunca salta más del 10% en una semana.", "run": "Crear plan", "f_age": "Edad del niño (años)", "f_weeks": "Semanas (2-24)", "f_start": "Minutos iniciales por sesión", "f_target": "Minutos meta por sesión", "f_sessions": "Sesiones por semana (1-6)", "k_final": "Sesión final min", "k_total": "Práctica total min", "k_sessions": "Sesiones totales", "k_milestones": "Hitos", "week": "Semana", "min": "min", "milestone": "hito", "rest": "días de descanso/semana"}};
let lang=localStorage.getItem("ara1159-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,custom=false;
function el(id){return document.getElementById(id);}
function kpi(l,v){return '<div class="kpi"><span>'+l+'</span><b>'+v+'</b></div>';}
function row(a,b){return '<div class="row"><strong>'+a+'</strong><span>'+b+'</span></div>';}
function num(id){return parseFloat(el(id).value);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=I18N[lang][e.dataset.i18n];});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 if(data)render(); if(!custom)loadDemo();}
function loadDemo(){fetch("/api/demo?lang="+lang).then(function(r){return r.json();}).then(function(d){data=d;render();}).catch(function(){});}
function render(){var d=data,t=I18N[lang]; if(!d)return;
el("big").textContent=d.final_minutes;
 el("restline").textContent=d.rest_days_per_week+" "+t.rest;
 el("stairs").innerHTML=d.weeks.map(function(w){return '<i style="height:'+Math.max(12,w.minutes/d.final_minutes*100)+'%"></i>';}).join("");
 el("kpis").innerHTML=kpi(t.k_final,d.final_minutes)+kpi(t.k_total,d.total_minutes)+kpi(t.k_sessions,d.total_sessions)+kpi(t.k_milestones,d.milestones);
 el("list").innerHTML=d.weeks.map(function(w){return row(t.week+" "+w.week,w.minutes+" "+t.min+(w.milestone?" · ★ "+t.milestone:""));}).join("");
}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1159-lang",lang);apply();};});
el("run").onclick=function(){var body;
 try{body=payload();}catch(e){el("msg").textContent=I18N[lang].err;return;}
 fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)})
 .then(function(r){if(!r.ok)throw 0;return r.json();})
 .then(function(d){data=d;custom=true;render();el("msg").textContent=I18N[lang].ok;})
 .catch(function(){el("msg").textContent=I18N[lang].err;});};
function payload(){
return {age:num("f-age"),weeks:num("f-weeks"),start_minutes:num("f-start"),target_minutes:num("f-target"),sessions_per_week:num("f-sessions")};
}
apply();
</script></body></html>"#;
