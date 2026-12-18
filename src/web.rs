//! Local HTTP server: 127.0.0.1 only, std only.
use crate::nucleo::{demo_input, parse_input, plan_fire, result_json_pretty};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19910;

pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Campfire Cooking Notebook · ara1991</title>
<style>
:root{--acc:#38bdf8;--bg:#0a0e16;--panel:rgba(24,33,50,.72);--line:#2b3a55;--txt:#eaf0fa;--mut:#9fb0c7}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(900px 500px at 85% -10%,#38bdf833,transparent),var(--bg);color:var(--txt);font-family:system-ui,Segoe UI,Roboto,sans-serif}
.wrap{max-width:1080px;margin:0 auto;padding:28px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{margin:4px 0;font-size:clamp(28px,4.5vw,44px);letter-spacing:-.02em}
.sub{color:var(--mut);max-width:620px;line-height:1.5}
.pill{display:inline-block;padding:4px 12px;border:1px solid var(--acc);color:var(--acc);border-radius:999px;font-weight:700;font-size:13px}
.langs{display:flex;gap:6px}.langs button{background:var(--panel);color:var(--mut);border:1px solid var(--line);border-radius:999px;padding:7px 14px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--acc);color:#0a0e16;border-color:var(--acc)}
.card{background:var(--panel);backdrop-filter:blur(10px);border:1px solid var(--line);border-radius:20px;padding:20px;box-shadow:0 18px 40px rgba(0,0,0,.35)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;margin-top:18px}
.field{display:flex;flex-direction:column;gap:7px;color:var(--mut);font-size:14px;font-weight:600}
.field input,.field select,.field textarea{background:#0d1422;color:var(--txt);border:1px solid var(--line);border-radius:12px;padding:11px 12px;font-size:16px;width:100%}
.field input[type=checkbox]{width:22px;height:22px;accent-color:var(--acc)}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:16px}
button.go{background:var(--acc);color:#0a0e16;border:0;border-radius:999px;padding:12px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:var(--acc);border:1px solid var(--acc);border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.row{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;padding:9px 2px;border-bottom:1px solid #22304a}
.row b{color:var(--acc);font-size:17px;text-align:right;overflow-wrap:anywhere}
.warn{background:#3a2410;border:1px solid #b45309;color:#fcd9a8;border-radius:14px;padding:12px 16px;margin-top:12px;line-height:1.55}
.big{font-size:clamp(34px,6vw,58px);font-weight:900;color:var(--acc);line-height:1}
footer{color:var(--mut);font-size:13px;margin-top:22px;line-height:1.6}
.hero{display:flex;align-items:center;justify-content:center;min-height:190px;position:relative;overflow:hidden}
.pan{width:230px;height:230px;border-radius:50%;background:radial-gradient(circle at 50% 42%,#1c2b42,#0b1220 68%);border:5px solid var(--acc);position:relative;box-shadow:0 0 60px #38bdf833,inset 0 0 0 14px #101a2a}
.flames{position:absolute;inset:0;display:flex;align-items:flex-end;justify-content:center;gap:12px;padding-bottom:52px}
.flames i{width:30px;height:78px;background:linear-gradient(180deg,#fde68a,#f97316 65%,#dc2626);clip-path:polygon(50% 0,88% 62%,72% 100%,28% 100%,12% 62%);animation:flick 1.1s ease-in-out infinite alternate}
.flames i:nth-child(2){height:104px;animation-delay:.25s}.flames i:nth-child(3){height:66px;animation-delay:.5s}.flames i:nth-child(4){height:90px;animation-delay:.15s}
@keyframes flick{from{transform:scaleY(.92) rotate(-2deg)}to{transform:scaleY(1.06) rotate(2deg)}}
.handlebar{width:150px;height:30px;border:4px solid var(--acc);border-left:0;border-radius:0 16px 16px 0;background:#101a2a;margin-left:-6px}
@media(max-width:560px){.handlebar{display:none}}
</style></head>
<body><div class="wrap">
<header><div><span class="pill">ara1991 · 19xx</span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<div class="langs"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<section class="card hero"><div class="pan"><div class="flames"><i></i><i></i><i></i><i></i></div></div><div class="handlebar"></div></section>
<div class="grid"><section class="card"><div class="grid" style="margin:0"><label class="field"><span data-i18n="f_dish">Dish</span><input type="text" id="f_dish" value="skillet potatoes and eggs"></label>
<label class="field"><span data-i18n="f_method">Method</span><select id="f_method"><option value="skillet" data-i18n="opt_skillet" selected>Cast-iron skillet</option><option value="dutch_oven" data-i18n="opt_dutch_oven">Dutch oven</option><option value="grill" data-i18n="opt_grill">Grill grate</option><option value="foil_packets" data-i18n="opt_foil_packets">Foil packets</option></select></label>
<label class="field"><span data-i18n="f_servings">Servings</span><input type="number" step="any" id="f_servings" value="4"></label>
<label class="field"><span data-i18n="f_wind_kmh">Wind (km/h)</span><input type="number" step="any" id="f_wind_kmh" value="8"></label>
<label class="field"><span data-i18n="f_coal_kg">Charcoal you have (kg)</span><input type="number" step="any" id="f_coal_kg" value="2.5"></label>
</div>
<div class="actions"><button class="go" id="calc" data-i18n="calculate"></button><button class="ghost" id="demoBtn" data-i18n="demo"></button></div></section>
<section class="card"><h2 data-i18n="result"></h2><div id="out"><p class="sub" data-i18n="empty"></p></div></section></div>
<section class="card" style="margin-top:16px"><h2 data-i18n="limits"></h2><p class="sub" style="max-width:none" data-i18n="limits_text"></p></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"calculate": "Calculate", "demo": "Load demo", "result": "Result", "warnings": "Warnings", "limits": "Honest limits", "footer": "Local-first · 127.0.0.1 only · zero dependencies · no telemetry", "error": "Error", "empty": "Fill the form and calculate — or load the deterministic demo.", "checklist": "Checklist", "title": "Campfire Cooking Notebook", "subtitle": "Campfire meals, coals and cast iron — a notebook that respects the fire.", "limits_text": "Fire is not a toy: local rules, permits and fire bans always win over this notebook — check them before lighting anything, and never light a fire where it is prohibited. Never leave a fire or hot coals unattended, keep water and a shovel at hand, mind wind and dry vegetation, and extinguish until cold to the touch. Times and coal amounts are estimates; food must reach safe internal temperatures (use a thermometer).", "f_dish": "Dish", "f_method": "Method", "opt_skillet": "Cast-iron skillet", "opt_dutch_oven": "Dutch oven", "opt_grill": "Grill grate", "opt_foil_packets": "Foil packets", "f_servings": "Servings", "f_wind_kmh": "Wind (km/h)", "f_coal_kg": "Charcoal you have (kg)"}, "pt": {"calculate": "Calcular", "demo": "Carregar demo", "result": "Resultado", "warnings": "Alertas", "limits": "Limites honestos", "footer": "Local e privado · só 127.0.0.1 · zero dependências · sem telemetria", "error": "Erro", "empty": "Preencha o formulário e calcule — ou carregue a demo determinística.", "checklist": "Lista de conferência", "title": "Campfire Cooking Notebook", "subtitle": "Refeições na fogueira, brasas e ferro fundido — um caderno que respeita o fogo.", "limits_text": "Fogo não é brinquedo: regras locais, licenças e proibições de queima sempre vencem este caderno — confira antes de acender qualquer coisa e nunca acenda fogo onde é proibido. Nunca deixe fogo ou brasas sem vigilância, tenha água e pá à mão, atenção ao vento e à vegetação seca, e apague até esfriar ao toque. Tempos e carvão são estimativas; o alimento deve atingir temperaturas internas seguras (use termômetro).", "f_dish": "Prato", "f_method": "Método", "opt_skillet": "Frigideira de ferro", "opt_dutch_oven": "Panela de ferro com tampa", "opt_grill": "Grelha", "opt_foil_packets": "Pacotes de alumínio", "f_servings": "Porções", "f_wind_kmh": "Vento (km/h)", "f_coal_kg": "Carvão que você tem (kg)"}, "es": {"calculate": "Calcular", "demo": "Cargar demo", "result": "Resultado", "warnings": "Avisos", "limits": "Límites honestos", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias · sin telemetría", "error": "Error", "empty": "Completa el formulario y calcula — o carga la demo determinista.", "checklist": "Lista de verificación", "title": "Campfire Cooking Notebook", "subtitle": "Comidas en la fogata, brasas y hierro fundido — un cuaderno que respeta el fuego.", "limits_text": "El fuego no es un juguete: las reglas locales, permisos y prohibiciones de quema siempre ganan a este cuaderno; revísalas antes de encender nada y nunca enciendas fuego donde está prohibido. Nunca dejes un fuego o brasas sin vigilancia, ten agua y pala a mano, cuidado con el viento y la vegetación seca, y apaga hasta que esté frío al tacto. Tiempos y carbón son estimaciones; la comida debe alcanzar temperaturas internas seguras (usa un termómetro).", "f_dish": "Plato", "f_method": "Método", "opt_skillet": "Sartén de hierro", "opt_dutch_oven": "Olla de hierro con tapa", "opt_grill": "Parrilla", "opt_foil_packets": "Paquetes de aluminio", "f_servings": "Porciones", "f_wind_kmh": "Viento (km/h)", "f_coal_kg": "Carbón que tienes (kg)"}};
let lang = localStorage.getItem("ara1991-lang") || "en";
if(!I18N[lang]) lang = "en";
function apply(l){ lang = l; localStorage.setItem("ara1991-lang", l); document.documentElement.lang = l === "pt" ? "pt-BR" : l;
  document.querySelectorAll("[data-i18n]").forEach(el => { const v = I18N[l][el.dataset.i18n]; if(v !== undefined) el.textContent = v; });
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === l)); }
document.querySelectorAll(".langs button").forEach(b => b.addEventListener("click", () => apply(b.dataset.lang)));
function render(data){
  const out = document.getElementById("out"); out.innerHTML = "";
  if(data.error){ out.innerHTML = '<div class="warn"></div>'; out.firstChild.textContent = I18N[lang].error + ": " + data.error; return; }
  const warns = data.warnings || [];
  Object.entries(data).forEach(([k,v]) => { if(k === "warnings") return;
    const r = document.createElement("div"); r.className = "row";
    const a = document.createElement("span"); a.textContent = k;
    const b = document.createElement("b"); b.textContent = Array.isArray(v) ? v.map(x => typeof x === "object" ? Object.values(x).join(" · ") : x).join(" | ") : String(v);
    r.append(a,b); out.appendChild(r); });
  if(warns.length){ const w = document.createElement("div"); w.className = "warn";
    w.textContent = I18N[lang].warnings + ": " + warns.join(" "); out.appendChild(w); } }
async function post(url, body){ const r = await fetch(url, {method:"POST", headers:{"Content-Type":"application/json"}, body: JSON.stringify(body)}); render(await r.json()); }
document.getElementById("calc").addEventListener("click", () => {
  try{ post("/api/fire", {dish:document.getElementById('f_dish').value,method:document.getElementById('f_method').value,servings:parseFloat(document.getElementById('f_servings').value),wind_kmh:parseFloat(document.getElementById('f_wind_kmh').value),coal_kg:parseFloat(document.getElementById('f_coal_kg').value)}); }catch(e){ render({error: String(e)}); } });
document.getElementById("demoBtn").addEventListener("click", async () => render(await (await fetch("/api/demo")).json()));
apply(lang);
</script></body></html>
"####;

pub fn handle(method: &str, path: &str, body: &str, port: u16) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"ara1991\",\"porta\":{port}}}"),
        ),
        ("GET", "/api/demo") => match plan_fire(&demo_input()) {
            Ok(p) => (200, "application/json; charset=utf-8", result_json_pretty(&p)),
            Err(e) => (500, "application/json; charset=utf-8", format!("{{\"error\":\"{e}\"}}")),
        },
        ("POST", "/api/fire") => match parse_input(body).and_then(|i| plan_fire(&i)) {
            Ok(p) => (200, "application/json; charset=utf-8", result_json_pretty(&p)),
            Err(e) => (
                400,
                "application/json; charset=utf-8",
                format!("{{\"error\":\"{}\"}}", crate::json::escape(&e)),
            ),
        },
        _ => (404, "application/json; charset=utf-8", "{\"error\":\"not found\"}".into()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ara1991 http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (code, ctype, payload) = handle(method, path, body, port);
        let resp = format!(
            "HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    }
    Ok(())
}
