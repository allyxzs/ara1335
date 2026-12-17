//! Trilingual page (EN default, PT, ES) and request handler for ARA 1335.
//! Lilac anthology: a shelf of book spines beside the open anthology pages.

use crate::json::parse_input;
use crate::nucleo::{curate, demo_pool, demo_target, summary_json};

/// Returns (status line, content type, body) for one HTTP request text.
pub fn handle(req: &str) -> (String, String, String) {
    let first = req.lines().next().unwrap_or("");
    if first.starts_with("GET /api/health") {
        (
            "200 OK".into(),
            "application/json".into(),
            "{\"ok\":true,\"agente\":\"ara1335\",\"porta\":13350}".into(),
        )
    } else if first.starts_with("GET /api/demo") {
        let a = curate(&demo_pool(), demo_target()).expect("demo is valid");
        ("200 OK".into(), "application/json".into(), summary_json(&a))
    } else if first.starts_with("POST /api/curate") {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match parse_input(body).and_then(|(poems, target)| curate(&poems, target)) {
            Ok(a) => ("200 OK".into(), "application/json".into(), summary_json(&a)),
            Err(e) => (
                "400 Bad Request".into(),
                "application/json".into(),
                format!("{{\"error\":\"{}\"}}", crate::json::escape(&e)),
            ),
        }
    } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
        ("200 OK".into(), "text/html; charset=utf-8".into(), PAGE.to_string())
    } else {
        (
            "404 Not Found".into(),
            "application/json".into(),
            "{\"error\":\"not found\"}".into(),
        )
    }
}

pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1335 — Poetry Curator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#4c1d95,transparent),radial-gradient(820px 520px at 112% 112%,#701a75,transparent),#150a24;color:#f5f0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(196,181,253,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ede9fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#c4b5fd,#f0abfc);color:#2e1065}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#d8ccf5;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(196,181,253,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;min-width:0}
.hero{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,7fr);gap:18px;align-items:stretch}
.hero .card{margin-top:18px}
.shelf{display:flex;flex-wrap:wrap;align-items:flex-end;gap:7px;min-height:300px;padding:18px 10px 0;border-bottom:14px solid #3b2a5e;border-radius:6px;background:linear-gradient(180deg,rgba(0,0,0,.25),transparent)}
.spine{border:1px solid rgba(255,255,255,.35);border-bottom:0;border-radius:7px 7px 0 0;width:52px;cursor:pointer;color:#2e1065;font-weight:800;display:flex;align-items:center;justify-content:center;padding:10px 2px;transition:transform .15s}
.spine span{writing-mode:vertical-rl;max-height:100%;overflow:hidden;white-space:nowrap;font-size:13px;letter-spacing:.04em}
.spine:hover{transform:translateY(-6px)}.spine.sel{outline:3px solid #f0abfc;transform:translateY(-10px)}
.book{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);border-radius:18px;overflow:hidden;box-shadow:0 24px 50px rgba(0,0,0,.45)}
.page{background:linear-gradient(160deg,#faf7ff,#e9e2fb);color:#2e1065;padding:24px;min-height:300px}
.page.right{background:linear-gradient(200deg,#f3edff,#ddd0fa);border-left:2px solid #c4b5fd}
.page .pickno{font-family:monospace;color:#7c3aed;font-weight:700}
.page h3{font-family:Georgia,serif;font-size:clamp(22px,3vw,32px);margin:10px 0 6px;line-height:1.15}
.page .author{font-style:italic;color:#5b21b6}
.tag{display:inline-block;background:#ede9fe;border:1px solid #c4b5fd;color:#4c1d95;border-radius:999px;padding:4px 12px;margin:4px 4px 0 0;font-size:13px;font-weight:700}
.page .note{font-family:Georgia,serif;line-height:1.65;font-size:17px}
.big{font-size:52px;font-weight:900;color:#6d28d9;line-height:1}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(196,181,253,.28);border-radius:22px;padding:18px}
.stat small{color:#c4b5fd;font-weight:800;text-transform:uppercase;letter-spacing:.06em}
.stat b{display:block;font-size:38px;margin-top:6px}
.tbar{display:grid;grid-template-columns:minmax(90px,160px) minmax(0,1fr) 64px;gap:12px;align-items:center;margin-top:10px}
.track{height:16px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden}
.track i{display:block;height:100%;background:linear-gradient(90deg,#8b5cf6,#f0abfc)}
.gap{display:inline-block;background:rgba(240,171,252,.14);border:1px dashed #f0abfc;color:#fae8ff;border-radius:999px;padding:5px 13px;margin:4px 4px 0 0;font-weight:700}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(196,181,253,.4);background:#1b0f2e;color:#f5f0ff;padding:14px;font-family:monospace}
input[type=number]{width:90px;border-radius:999px;border:1px solid rgba(196,181,253,.5);background:#1b0f2e;color:#f5f0ff;padding:10px 14px;font-weight:800}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#c4b5fd,#f0abfc);color:#2e1065;cursor:pointer}
.row{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin:12px 0}
.note2{color:#cbbcf2;font-size:14px;line-height:1.55;margin-top:14px}
@media(max-width:860px){.hero{grid-template-columns:minmax(0,1fr)}}
@media(max-width:560px){.book{grid-template-columns:minmax(0,1fr)}.page{min-height:0}.page.right{border-left:0;border-top:2px solid #c4b5fd}.spine{width:44px}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1335</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="hero">
<section class="card"><h2 data-i18n="shelf"></h2><p class="note2" data-i18n="shelfhint"></p><div class="shelf" id="shelf"></div></section>
<section class="card"><h2 data-i18n="anthology"></h2><div class="book">
<div class="page"><div class="pickno" id="pickno"></div><h3 id="ptitle"></h3><div class="author" id="pauthor"></div>
<p><strong data-i18n="year"></strong>: <span id="pyear"></span> · <span id="pera"></span></p>
<p><strong data-i18n="themes"></strong><br><span id="pthemes"></span></p></div>
<div class="page right"><div class="pickno" data-i18n="context"></div><p class="note" id="pnote"></p>
<div class="big" id="pscore"></div><p><strong data-i18n="score"></strong> · <span id="plines"></span></p></div>
</div></section></div>
<div class="stats">
<div class="stat"><small data-i18n="selectedof"></small><b id="st-sel">–</b></div>
<div class="stat"><small data-i18n="themescovered"></small><b id="st-themes">–</b></div>
<div class="stat"><small data-i18n="erascovered"></small><b id="st-eras">–</b></div>
<div class="stat"><small data-i18n="authors"></small><b id="st-authors">–</b></div>
<div class="stat"><small data-i18n="avg"></small><b id="st-avg">–</b></div>
<div class="stat"><small data-i18n="totallines"></small><b id="st-lines">–</b></div></div>
<section class="card"><h2 data-i18n="coverage"></h2><div id="tbars"></div>
<p class="note2"><strong data-i18n="buckets"></strong>: <span id="buckets"></span></p>
<h3 data-i18n="gaps"></h3><div id="gaps"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note2" data-i18n="tryhint"></p>
<div class="row"><label><strong data-i18n="target"></strong> <input type="number" id="target" min="1" value="6"></label>
<button class="btn" id="run" data-i18n="curate"></button></div>
<textarea id="input"></textarea><p id="msg" class="note2"></p></section>
<p class="note2" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Poetry Curator",subtitle:"An anthology shelf for your poetry collection: greedy selection that maximises theme coverage and era spread while balancing length — private and offline, from metadata you provide.",shelf:"The shelf",shelfhint:"Book spines of the selected anthology, in reading order. Click a spine to open its page.",anthology:"Open anthology",by:"by",year:"Year",era:"Era",linesword:"lines",themes:"Themes",score:"curation score",pick:"Pick",context:"Context note",coverage:"Theme coverage",themescovered:"Themes covered",erascovered:"Eras covered",authors:"Authors",totallines:"Total lines",avg:"Average lines",selectedof:"Selected of collection",gaps:"Gaps in the collection",nogaps:"No gaps: every theme and era in the collection is represented.",missingthemes:"Themes left out",missingeras:"Eras left out",try:"Curate your collection",tryhint:"Paste JSON like the example (target plus poems with title, author, year, themes and lines) and curate locally.",target:"Anthology size",curate:"Curate anthology",ok:"Anthology updated.",err:"Invalid JSON or collection. Check titles, authors, years, themes, lines and target size.",limits:"Honest limits: rule-based curation over metadata you supply. It does not read the poems, judge literary quality, or clear publication rights — the final editorial choice is yours.",short:"short",medium:"medium",long:"long",pre1500:"before 1500",c1500:"1500s-1600s",c1700:"1700s",c1800:"1800s",early1900:"1900-1949",late1900:"1950-1999",c2000:"2000s",notenew:"Introduces the theme(s) {themes} to the anthology.",notedeep:"Deepens themes already present, balancing the selection.",noteera:"It also opens a new era on the shelf.",buckets:"Length balance",themebars:"selected / in collection"},
pt:{title:"Curador de Poesia",subtitle:"Uma prateleira de antologia para o seu acervo de poesia: seleção greedy que maximiza a cobertura de temas e a dispersão de épocas equilibrando a extensão — privado e offline, a partir dos metadados que você fornece.",shelf:"A prateleira",shelfhint:"Lombadas dos livros da antologia selecionada, em ordem de leitura. Clique numa lombada para abrir a página dela.",anthology:"Antologia aberta",by:"de",year:"Ano",era:"Época",linesword:"versos",themes:"Temas",score:"nota de curadoria",pick:"Escolha",context:"Nota de contexto",coverage:"Cobertura de temas",themescovered:"Temas cobertos",erascovered:"Épocas cobertas",authors:"Autores",totallines:"Total de versos",avg:"Média de versos",selectedof:"Selecionados do acervo",gaps:"Lacunas do acervo",nogaps:"Sem lacunas: todos os temas e épocas do acervo estão representados.",missingthemes:"Temas de fora",missingeras:"Épocas de fora",try:"Faça a curadoria do seu acervo",tryhint:"Cole JSON como o exemplo (alvo e poemas com título, autor, ano, temas e versos) e faça a curadoria localmente.",target:"Tamanho da antologia",curate:"Montar antologia",ok:"Antologia atualizada.",err:"JSON ou acervo inválido. Confira títulos, autores, anos, temas, versos e tamanho alvo.",limits:"Limites honestos: curadoria por regras sobre metadados que você fornece. Não lê os poemas, não avalia qualidade literária nem libera direitos de publicação — a escolha editorial final é sua.",short:"curto",medium:"médio",long:"longo",pre1500:"antes de 1500",c1500:"séc. XVI-XVII",c1700:"séc. XVIII",c1800:"séc. XIX",early1900:"1900-1949",late1900:"1950-1999",c2000:"anos 2000+",notenew:"Introduz o(s) tema(s) {themes} na antologia.",notedeep:"Aprofunda temas já presentes, equilibrando a seleção.",noteera:"Também abre uma época nova na prateleira.",buckets:"Equilíbrio de extensão",themebars:"selecionados / no acervo"},
es:{title:"Curador de Poesía",subtitle:"Un estante de antología para tu colección de poesía: selección greedy que maximiza la cobertura de temas y la dispersión de épocas equilibrando la extensión — privado y sin conexión, desde los metadatos que aportas.",shelf:"El estante",shelfhint:"Lomos de los libros de la antología seleccionada, en orden de lectura. Haz clic en un lomo para abrir su página.",anthology:"Antología abierta",by:"de",year:"Año",era:"Época",linesword:"versos",themes:"Temas",score:"nota de curaduría",pick:"Elección",context:"Nota de contexto",coverage:"Cobertura de temas",themescovered:"Temas cubiertos",erascovered:"Épocas cubiertas",authors:"Autores",totallines:"Total de versos",avg:"Promedio de versos",selectedof:"Seleccionados de la colección",gaps:"Vacíos de la colección",nogaps:"Sin vacíos: todos los temas y épocas de la colección están representados.",missingthemes:"Temas fuera",missingeras:"Épocas fuera",try:"Haz la curaduría de tu colección",tryhint:"Pega JSON como el ejemplo (objetivo y poemas con título, autor, año, temas y versos) y haz la curaduría localmente.",target:"Tamaño de la antología",curate:"Armar antología",ok:"Antología actualizada.",err:"JSON o colección no válidos. Revisa títulos, autores, años, temas, versos y tamaño objetivo.",limits:"Límites honestos: curaduría por reglas sobre metadatos que aportas. No lee los poemas, no evalúa la calidad literaria ni libera derechos de publicación — la elección editorial final es tuya.",short:"corto",medium:"medio",long:"largo",pre1500:"antes de 1500",c1500:"s. XVI-XVII",c1700:"s. XVIII",c1800:"s. XIX",early1900:"1900-1949",late1900:"1950-1999",c2000:"años 2000+",notenew:"Introduce el/los tema(s) {themes} en la antología.",notedeep:"Profundiza temas ya presentes, equilibrando la selección.",noteera:"También abre una época nueva en el estante.",buckets:"Equilibrio de extensión",themebars:"seleccionados / en la colección"}};
let lang=localStorage.getItem("ara1335-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const SHADES=["#c4b5fd","#a78bfa","#f0abfc","#ddd6fe","#8b5cf6","#e9d5ff"];
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.title="ARA 1335 — "+I18N[lang].title;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang]; if(sel>=data.selection.length)sel=0;
 const s=data.selection[sel];
 document.getElementById("shelf").innerHTML=data.selection.map((p,i)=>
  '<button class="spine'+(i===sel?" sel":"")+'" data-i="'+i+'" style="height:'+Math.min(290,150+p.lines*4)+'px;background:linear-gradient(180deg,'+SHADES[i%SHADES.length]+',#7c3aed)"><span>'+esc(p.title)+" · "+p.year+"</span></button>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("pickno").textContent=t.pick+" "+s.pick+" · "+(sel+1)+"/"+data.selection.length;
 document.getElementById("ptitle").textContent=s.title;
 document.getElementById("pauthor").textContent=t.by+" "+s.author;
 document.getElementById("pyear").textContent=s.year;
 document.getElementById("pera").textContent=t.era+": "+t[s.era];
 document.getElementById("pthemes").innerHTML=s.themes.map(x=>'<span class="tag">'+esc(x)+"</span>").join("");
 let note=s.new_themes.length?t.notenew.replace("{themes}",s.new_themes.join(", ")):t.notedeep;
 if(s.new_era)note+=" "+t.noteera;
 document.getElementById("pnote").textContent=s.year+" · "+t[s.era]+" · "+s.lines+" "+t.linesword+" ("+t[s.bucket]+"). "+note;
 document.getElementById("pscore").textContent=s.score.toFixed(2);
 document.getElementById("plines").textContent=s.lines+" "+t.linesword+" · "+t[s.bucket];
 document.getElementById("st-sel").textContent=data.target+" / "+data.pool;
 document.getElementById("st-themes").textContent=data.themes_covered+" / "+data.themes_total;
 document.getElementById("st-eras").textContent=data.eras_covered+" / "+data.eras_total;
 document.getElementById("st-authors").textContent=data.authors;
 document.getElementById("st-avg").textContent=data.avg_lines.toFixed(1);
 document.getElementById("st-lines").textContent=data.total_lines;
 document.getElementById("tbars").innerHTML=data.theme_stats.map(x=>
  '<div class="tbar"><strong>'+esc(x.theme)+'</strong><div class="track"><i style="width:'+(x.pool?x.selected/x.pool*100:0)+'%"></i></div><span>'+x.selected+" / "+x.pool+"</span></div>").join("");
 document.getElementById("buckets").textContent=t.short+" "+data.buckets.short+" · "+t.medium+" "+data.buckets.medium+" · "+t.long+" "+data.buckets.long;
 let gaps="";
 if(data.missing_themes.length)gaps+="<p><strong>"+t.missingthemes+"</strong><br>"+data.missing_themes.map(x=>'<span class="gap">'+esc(x)+"</span>").join("")+"</p>";
 if(data.missing_eras.length)gaps+="<p><strong>"+t.missingeras+"</strong><br>"+data.missing_eras.map(x=>'<span class="gap">'+t[x]+"</span>").join("")+"</p>";
 document.getElementById("gaps").innerHTML=gaps||("<p>"+t.nogaps+"</p>");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1335-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const obj=JSON.parse(document.getElementById("input").value);
 const tv=+document.getElementById("target").value; if(tv>=1)obj.target=tv;
 const r=await fetch("/api/curate",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(obj)});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify(JSON.parse('{"target":5,"poems":[{"title":"Harbor at First Light","author":"Mara Vell","year":1894,"themes":["sea","night","memory"],"lines":18},{"title":"Winter Apiary","author":"Tomas Rey","year":1968,"themes":["nature","childhood"],"lines":14},{"title":"Neon Psalm","author":"Rui Canto","year":2008,"themes":["city","faith","night"],"lines":16},{"title":"Salt and Cedar","author":"Lina Mar","year":1789,"themes":["sea","nature"],"lines":44},{"title":"Letters Never Sent","author":"Alba Norte","year":1935,"themes":["love","war","memory"],"lines":24},{"title":"Mango Season","author":"Caio Serra","year":1984,"themes":["childhood","nature","love"],"lines":20}]}'),null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;document.getElementById("target").value=d.target;apply();});
apply();
</script></body></html>
"##;
