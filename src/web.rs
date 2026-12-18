//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_ferment, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19710;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Fermented Drinks Lab · ara1971</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 50% -12%,#38bdf833,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#38bdf8}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#38bdf8;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#38bdf8;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#38bdf8;border:1.5px solid #38bdf8;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#38bdf814;border:1px solid #38bdf855;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:26px;color:#38bdf8;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}.hero{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:18px}.form{grid-template-columns:repeat(auto-fit,minmax(180px,1fr))!important}.stat{border-radius:999px 18px 18px 18px}
@media(max-width:760px){.wrap{grid-template-columns:1fr!important}.form{grid-template-columns:1fr}}
</style></head><body>
<header><div><h1><span class="num">ara1971</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="320" height="200" role="img" aria-label="fizz bottle bubbles"><rect x="132" y="14" width="56" height="24" rx="7" fill="#38bdf8"/><path d="M136 38 h48 l22 42 v96 a12 12 0 0 1 -12 12 h-68 a12 12 0 0 1 -12 -12 v-96 z" fill="#16202f" stroke="#3a4a63" stroke-width="3"/><path d="M114 108 h92 v68 a12 12 0 0 1 -12 12 h-68 a12 12 0 0 1 -12 -12 z" fill="#0e2a40"/><g fill="none" stroke="#38bdf8" stroke-width="3"><circle cx="140" cy="160" r="7"/><circle cx="168" cy="146" r="10"/><circle cx="188" cy="166" r="6"/><circle cx="152" cy="126" r="5"/><circle cx="182" cy="120" r="8"/><circle cx="136" cy="138" r="4"/></g><g fill="#38bdf8" opacity="0.7"><circle cx="96" cy="70" r="5"/><circle cx="228" cy="58" r="7"/><circle cx="244" cy="96" r="4"/><circle cx="78" cy="110" r="4"/></g></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Fermented Drinks Lab", "subtitle": "Kombucha, kefir and tepache fermentation laboratory", "hero": "A fizzing bottle, bubbles on the rise", "run": "Check the ferment", "demo": "Load demo", "result": "Ferment plan", "note": "May contain residual alcohol — never serve as alcohol-free.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_drink": "Drink", "f_volume_l": "Volume (L)", "f_sugar_g_per_l": "Sugar (g/L)", "f_temp_c": "Temp (°C)", "f_days": "Days fermenting", "opt_kombucha": "Kombucha", "opt_water_kefir": "Water kefir", "opt_milk_kefir": "Milk kefir", "opt_tepache": "Tepache", "r_drink": "Drink", "r_volume_l": "Volume (L)", "r_sugar_total_g": "Sugar total (g)", "r_starter_ml": "Starter (ml)", "r_ready_min_days": "Ready from (days)", "r_ready_max_days": "Ready until (days)", "r_progress_pct": "Progress (%)", "r_target_ph": "Target pH", "r_status": "Status", "r_warnings": "Warnings", "w_residual_alcohol": "May contain residual alcohol; not alcohol-free.", "w_discard_mold": "Discard moldy, putrid or slimy batches without tasting.", "w_pressure_bottle": "Sealed bottles build pressure: use rated bottles, refrigerate when ready.", "w_milk_allergen": "Milk kefir contains milk (allergen) and lactose traces.", "w_temp_low": "Cold room: fermentation will crawl.", "w_temp_high": "Warm room: watch daily, flavors turn fast.", "w_sugar_low": "Low sugar for this drink: weak ferment likely.", "w_sugar_high": "High sugar: sweeter result and more pressure."}, "pt": {"title": "Fermented Drinks Lab", "subtitle": "Laboratório de fermentação de kombucha, kefir e tepache", "hero": "Uma garrafa borbulhando, bolhas subindo", "run": "Conferir a fermentação", "demo": "Carregar demo", "result": "Plano de fermentação", "note": "Pode conter álcool residual — nunca sirva como sem álcool.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_drink": "Bebida", "f_volume_l": "Volume (L)", "f_sugar_g_per_l": "Açúcar (g/L)", "f_temp_c": "Temperatura (°C)", "f_days": "Dias fermentando", "opt_kombucha": "Kombucha", "opt_water_kefir": "Kefir de água", "opt_milk_kefir": "Kefir de leite", "opt_tepache": "Tepache", "r_drink": "Bebida", "r_volume_l": "Volume (L)", "r_sugar_total_g": "Açúcar total (g)", "r_starter_ml": "Fermento inicial (ml)", "r_ready_min_days": "Pronto a partir de (dias)", "r_ready_max_days": "Pronto até (dias)", "r_progress_pct": "Progresso (%)", "r_target_ph": "pH-alvo", "r_status": "Estado", "r_warnings": "Alertas", "w_residual_alcohol": "Pode conter álcool residual; não é sem álcool.", "w_discard_mold": "Descarte lotes com mofo, cheiro podre ou viscosidade, sem provar.", "w_pressure_bottle": "Garrafas fechadas acumulam pressão: use garrafas próprias e refrigere quando pronto.", "w_milk_allergen": "Kefir de leite contém leite (alérgeno) e traços de lactose.", "w_temp_low": "Ambiente frio: a fermentação vai arrastar.", "w_temp_high": "Ambiente quente: confira todo dia, o sabor vira rápido.", "w_sugar_low": "Pouco açúcar para esta bebida: fermentação fraca provável.", "w_sugar_high": "Muito açúcar: resultado mais doce e mais pressão."}, "es": {"title": "Fermented Drinks Lab", "subtitle": "Laboratorio de fermentación de kombucha, kéfir y tepache", "hero": "Una botella burbujeante, burbujas subiendo", "run": "Revisar la fermentación", "demo": "Cargar demo", "result": "Plan de fermentación", "note": "Puede contener alcohol residual: nunca sirvas como sin alcohol.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_drink": "Bebida", "f_volume_l": "Volumen (L)", "f_sugar_g_per_l": "Azúcar (g/L)", "f_temp_c": "Temperatura (°C)", "f_days": "Días fermentando", "opt_kombucha": "Kombucha", "opt_water_kefir": "Kéfir de agua", "opt_milk_kefir": "Kéfir de leche", "opt_tepache": "Tepache", "r_drink": "Bebida", "r_volume_l": "Volumen (L)", "r_sugar_total_g": "Azúcar total (g)", "r_starter_ml": "Cultivo inicial (ml)", "r_ready_min_days": "Listo desde (días)", "r_ready_max_days": "Listo hasta (días)", "r_progress_pct": "Progreso (%)", "r_target_ph": "pH objetivo", "r_status": "Estado", "r_warnings": "Avisos", "w_residual_alcohol": "Puede contener alcohol residual; no es sin alcohol.", "w_discard_mold": "Descarta lotes con moho, olor pútrido o viscosidad, sin probar.", "w_pressure_bottle": "Las botellas cerradas acumulan presión: usa botellas aptas y refrigera cuando esté listo.", "w_milk_allergen": "El kéfir de leche contiene leche (alérgeno) y trazas de lactosa.", "w_temp_low": "Ambiente frío: la fermentación irá muy lenta.", "w_temp_high": "Ambiente cálido: revisa a diario, el sabor cambia rápido.", "w_sugar_low": "Poco azúcar para esta bebida: fermentación débil probable.", "w_sugar_high": "Mucho azúcar: resultado más dulce y más presión."}};
var FIELDS=[{"id": "drink", "type": "select", "options": ["kombucha", "water_kefir", "milk_kefir", "tepache"], "default": "kombucha"}, {"id": "volume_l", "type": "number", "options": null, "default": 2}, {"id": "sugar_g_per_l", "type": "number", "options": null, "default": 70}, {"id": "temp_c", "type": "number", "options": null, "default": 24}, {"id": "days", "type": "number", "options": null, "default": 6}];

var lang=localStorage.getItem("ara1971-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/ferment",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1971-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1971\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan_ferment(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/ferment") => match parse_input(body).and_then(|i| plan_ferment(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1971 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
