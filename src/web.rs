pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2003 — Delivery Drone Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#f472b633,transparent),radial-gradient(820px 520px at 112% 112%,#e879f92e,transparent),#070b14;color:#eef4ff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#e879f9);color:#0a0f1c}
h1{font-size:clamp(28px,5vw,50px);margin:20px 0 4px;line-height:1.08}.sub{color:#a9bcd4;max-width:760px;line-height:1.55}
.grid{display:grid;gap:18px;margin-top:22px;.grid{grid-template-columns:minmax(320px,480px) 1fr} .card{border-radius:14px}}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.heroCard svg{width:100%;height:auto;display:block}
.dash{animation:dashmove 1.6s linear infinite}@keyframes dashmove{to{stroke-dashoffset:-36}}
.fld{display:block;margin:14px 0}.fld>span:first-child{display:block;color:#c3d4e8;font-size:14px;margin-bottom:6px}
.row{display:flex;gap:10px;align-items:center}.row input[type=range]{flex:1;accent-color:#f472b6;min-width:0}
.row input[type=number]{width:92px;border-radius:12px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#fff;padding:9px}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#f472b6,#e879f9);color:#0a0f1c;cursor:pointer;margin:10px 8px 0 0}
.btn.ghost{background:rgba(255,255,255,.1);color:#eef4ff;border:1px solid rgba(255,255,255,.25)}
.verdict{font-size:clamp(26px,4vw,42px);font-weight:850;color:#f472b6;line-height:1.1}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:16px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bcd4;font-size:12px;text-transform:uppercase;letter-spacing:.07em}
.warn{padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #f472b6;line-height:1.5}
.note{color:#8fa6bf;font-size:14px;line-height:1.55;margin-top:18px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 2003</strong><span style="padding:8px 6px;color:#a9bcd4" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card inputsCard"><h2 data-i18n="inputs"></h2>
<label class="fld"><span data-i18n="field_distance_km"></span><span class="row"><input type="range" id="r_distance_km" min="0.5" max="60" step="0.5" value="6"><input type="number" id="n_distance_km" min="0.5" max="60" step="0.5" value="6"></span></label>
<label class="fld"><span data-i18n="field_payload_kg"></span><span class="row"><input type="range" id="r_payload_kg" min="0" max="15" step="0.5" value="2"><input type="number" id="n_payload_kg" min="0" max="15" step="0.5" value="2"></span></label>
<label class="fld"><span data-i18n="field_wind_kmh"></span><span class="row"><input type="range" id="r_wind_kmh" min="0" max="80" step="1" value="18"><input type="number" id="n_wind_kmh" min="0" max="80" step="1" value="18"></span></label>
<label class="fld"><span data-i18n="field_battery_wh"></span><span class="row"><input type="range" id="r_battery_wh" min="50" max="3000" step="10" value="500"><input type="number" id="n_battery_wh" min="50" max="3000" step="10" value="500"></span></label>
<label class="fld"><span data-i18n="field_cruise_kmh"></span><span class="row"><input type="range" id="r_cruise_kmh" min="10" max="120" step="1" value="45"><input type="number" id="n_cruise_kmh" min="10" max="120" step="1" value="45"></span></label>
<label class="fld"><span data-i18n="field_drops"></span><span class="row"><input type="range" id="r_drops" min="1" max="12" step="1" value="3"><input type="number" id="n_drops" min="1" max="12" step="1" value="3"></span></label>

<button class="btn" id="runBtn" data-i18n="run"></button><button class="btn ghost" id="demoBtn" data-i18n="demoBtn"></button>
<p class="note" data-i18n="note"></p></section>
<div>
<section class="card heroCard"><h2 data-i18n="heroTitle"></h2><svg viewBox="0 0 640 360" role="img" aria-label="rooftop corridors"><g fill="rgba(255,255,255,.06)" stroke="rgba(255,255,255,.28)"><rect x="40" y="220" width="110" height="110"/><rect x="190" y="180" width="90" height="150"/><rect x="330" y="240" width="120" height="90"/><rect x="490" y="200" width="110" height="130"/></g><path d="M95 220 C200 90 330 80 390 240" fill="none" stroke="#f472b6" stroke-width="4" stroke-dasharray="10 8" class="dash"/><path d="M390 240 C460 120 520 130 545 200" fill="none" stroke="#e879f9" stroke-width="4" stroke-dasharray="10 8" class="dash"/><g stroke="#f472b6" stroke-width="4"><circle cx="235" cy="105" r="10" fill="none"/><path d="M205 85l60 40M265 85l-60 40"/></g><circle cx="390" cy="232" r="12" fill="none" stroke="#fff" stroke-width="3"/><circle cx="545" cy="192" r="12" fill="none" stroke="#fff" stroke-width="3"/><g id="heroMark"><circle cx="95" cy="212" r="14" fill="#f472b6"/><circle cx="95" cy="212" r="5" fill="#1d0714"/></g><text x="48" y="352" fill="#fbcfe8" font-size="14">HUB</text><text x="360" y="352" fill="#fbcfe8" font-size="14">DROP A</text><text x="505" y="352" fill="#fbcfe8" font-size="14">DROP B</text></svg></section>
<section class="card" style="margin-top:18px"><h2 data-i18n="results"></h2>
<div class="verdict" id="verdict"></div><div class="kpis" id="kpis"></div>
<h3 data-i18n="warnings"></h3><div id="warns"></div></section>
</div></div></div>
<script>
const I18N = {"en": {"inputs": "Inputs", "run": "Run analysis", "demoBtn": "Load demo", "results": "Results", "verdict": "Verdict", "warnings": "Warnings & limits", "noWarnings": "No warnings for this scenario.", "note": "Local-first: this page talks only to 127.0.0.1 on your machine. No cloud, no telemetry.", "heroTitle": "Rooftop drop corridors", "local": "LOCAL · 127.0.0.1", "title": "ARA 2003 — Delivery Drone Planner", "subtitle": "Last-mile drone routes with payload, wind and weather limits — go / caution / no-go, honestly.", "field_distance_km": "Round-trip distance (km)", "field_payload_kg": "Payload (kg)", "field_wind_kmh": "Wind (km/h)", "field_battery_wh": "Battery (Wh)", "field_cruise_kmh": "Cruise speed (km/h)", "field_drops": "Drops per sortie", "metric_flight_min": "Flight time", "metric_energy_wh": "Energy used", "metric_reserve_pct": "Battery reserve", "metric_range_margin_km": "Range margin", "metric_deliveries_hour": "Deliveries / hour", "metric_wind_penalty_pct": "Wind penalty", "warn_wind": "Strong wind: energy and stability margins shrink fast.", "warn_payload": "Heavy payload for this battery: shorten the route.", "warn_reserve_low": "Reserve below the prudent 25% floor.", "verdict_go": "Go", "verdict_caution": "Caution", "verdict_no_go": "No-go"}, "pt": {"inputs": "Entradas", "run": "Executar análise", "demoBtn": "Carregar demo", "results": "Resultados", "verdict": "Veredito", "warnings": "Avisos e limites", "noWarnings": "Sem avisos para este cenário.", "note": "Local primeiro: esta página fala só com 127.0.0.1 na sua máquina. Sem nuvem, sem telemetria.", "heroTitle": "Corredores de entrega em telhados", "local": "LOCAL · 127.0.0.1", "title": "ARA 2003 — Planejador de Drone de Entrega", "subtitle": "Rotas de drone de última milha com carga, vento e limites de clima — vai / cautela / não vai, com honestidade.", "field_distance_km": "Distância ida e volta (km)", "field_payload_kg": "Carga (kg)", "field_wind_kmh": "Vento (km/h)", "field_battery_wh": "Bateria (Wh)", "field_cruise_kmh": "Velocidade de cruzeiro (km/h)", "field_drops": "Entregas por voo", "metric_flight_min": "Tempo de voo", "metric_energy_wh": "Energia usada", "metric_reserve_pct": "Reserva de bateria", "metric_range_margin_km": "Margem de alcance", "metric_deliveries_hour": "Entregas / hora", "metric_wind_penalty_pct": "Penalidade do vento", "warn_wind": "Vento forte: margens de energia e estabilidade encolhem rápido.", "warn_payload": "Carga pesada para esta bateria: encurte a rota.", "warn_reserve_low": "Reserva abaixo do piso prudente de 25%.", "verdict_go": "Vai", "verdict_caution": "Cautela", "verdict_no_go": "Não vai"}, "es": {"inputs": "Entradas", "run": "Ejecutar análisis", "demoBtn": "Cargar demo", "results": "Resultados", "verdict": "Veredicto", "warnings": "Avisos y límites", "noWarnings": "Sin avisos para este escenario.", "note": "Local primero: esta página habla solo con 127.0.0.1 en tu máquina. Sin nube, sin telemetría.", "heroTitle": "Corredores de entrega en azoteas", "local": "LOCAL · 127.0.0.1", "title": "ARA 2003 — Planificador de Dron de Entrega", "subtitle": "Rutas de dron de última milla con carga, viento y límites de clima: va / cautela / no va, con honestidad.", "field_distance_km": "Distancia ida y vuelta (km)", "field_payload_kg": "Carga (kg)", "field_wind_kmh": "Viento (km/h)", "field_battery_wh": "Batería (Wh)", "field_cruise_kmh": "Velocidad de crucero (km/h)", "field_drops": "Entregas por vuelo", "metric_flight_min": "Tiempo de vuelo", "metric_energy_wh": "Energía usada", "metric_reserve_pct": "Reserva de batería", "metric_range_margin_km": "Margen de alcance", "metric_deliveries_hour": "Entregas / hora", "metric_wind_penalty_pct": "Penalización del viento", "warn_wind": "Viento fuerte: los márgenes de energía y estabilidad se reducen rápido.", "warn_payload": "Carga pesada para esta batería: acorta la ruta.", "warn_reserve_low": "Reserva por debajo del piso prudente del 25%.", "verdict_go": "Va", "verdict_caution": "Cautela", "verdict_no_go": "No va"}};
const FIELDS = ["distance_km", "payload_kg", "wind_kmh", "battery_wh", "cruise_kmh", "drops"];
const DEMO = {"distance_km": 6, "payload_kg": 2, "wind_kmh": 18, "battery_wh": 500, "cruise_kmh": 45, "drops": 3};
let lang = localStorage.getItem("ara2003-lang") || "en";
if (!I18N[lang]) lang = "en";
let last = null;
function t(k){ return I18N[lang][k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll("[data-lang]").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  localStorage.setItem("ara2003-lang", lang);
  if (last) render(last);
}
function readInputs(){ const o = {}; FIELDS.forEach(k => o[k] = parseFloat(document.getElementById("n_"+k).value) || 0); return o; }
function render(r){
  last = r;
  document.getElementById("verdict").textContent = t("verdict_"+r.verdict);
  document.getElementById("kpis").innerHTML = r.metrics.map(m =>
    '<div class="kpi"><span>'+t("metric_"+m.key)+'</span><b>'+m.value.toFixed(2)+(m.unit?' <small>'+m.unit+'</small>':'')+'</b></div>').join("");
  document.getElementById("warns").innerHTML = r.warnings.length
    ? r.warnings.map(w => '<div class="warn">'+t("warn_"+w)+'</div>').join("")
    : '<div class="warn">'+t("noWarnings")+'</div>';
  const mark = document.getElementById("heroMark");
  if (mark && r.metrics.length){ const p = Math.max(0, Math.min(100, r.metrics[0].value)); mark.setAttribute("transform","translate("+(p-50)*1.6+",0)"); }
}
async function run(body){
  const res = await fetch(body ? "/api/plan" : "/api/demo", body ? {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)} : {});
  render(await res.json());
}
FIELDS.forEach(k => {
  const r = document.getElementById("r_"+k), num = document.getElementById("n_"+k);
  r.addEventListener("input", () => num.value = r.value);
  num.addEventListener("input", () => r.value = num.value);
});
document.querySelectorAll("[data-lang]").forEach(b => b.addEventListener("click", () => { lang = b.dataset.lang; applyLang(); }));
document.getElementById("runBtn").addEventListener("click", () => run(readInputs()));
document.getElementById("demoBtn").addEventListener("click", () => {
  FIELDS.forEach(k => { document.getElementById("n_"+k).value = DEMO[k]; document.getElementById("r_"+k).value = DEMO[k]; });
  run(null);
});
applyLang(); run(null);
</script></body></html>
"##;
