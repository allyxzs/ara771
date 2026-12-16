// UI-objeto: bússola desmagnetizada — rosa dos ventos de latão, agulha
// desviando do norte conforme os desvios; tabela de causas ao lado.
use crate::nucleo::DEMO_JSON;

pub fn pagina_html() -> String {
    format!(r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 771 — Drift Detector</title>
<style>
 body{{margin:0;background:#0d141c;color:#e6ddc4;font-family:Georgia,serif}}
 header{{padding:20px 30px 4px}} h1{{margin:0;font-size:28px}}
 .sub{{color:#9db2c0;font-style:italic}}
 .mesa{{display:flex;gap:28px;margin:18px 30px;flex-wrap:wrap}}
 .bussola{{background:radial-gradient(circle at 50% 42%,#1d2c3a,#101820 72%);
   border:4px solid #c9a44a;border-radius:50%;width:380px;height:380px;position:relative;
   box-shadow:0 14px 44px #000,inset 0 0 50px #000}}
 .cardeal{{position:absolute;font-size:26px;font-weight:bold;transform:translate(-50%,-50%)}}
 .norte{{left:50%;top:8%;color:#ff6b5e}} .leste{{left:92%;top:50%}}
 .sul{{left:50%;top:92%}} .oeste{{left:8%;top:50%}}
 .agulha{{position:absolute;left:50%;top:50%;width:0;height:0;transition:transform 1.4s cubic-bezier(.2,1.6,.4,1)}}
 .agulha .ponta{{position:absolute;left:-13px;bottom:0;border-left:13px solid transparent;
   border-right:13px solid transparent;border-bottom:148px solid #d43a2e}}
 .agulha .cauda{{position:absolute;left:-10px;top:0;border-left:10px solid transparent;
   border-right:10px solid transparent;border-top:106px solid #e6ddc4}}
 .pino{{position:absolute;left:50%;top:50%;width:24px;height:24px;border-radius:50%;
   background:#c9a44a;transform:translate(-50%,-50%);border:3px solid #7a5c1e}}
 .leitura{{text-align:center;margin-top:12px;font-family:monospace;font-size:16px}}
 .painel{{flex:1;min-width:340px;background:#131e29;border:1px solid #3d5568;border-radius:10px;padding:18px}}
 table{{width:100%;border-collapse:collapse;font-size:14px}}
 td,th{{border-bottom:1px solid #2c4256;padding:7px 8px;text-align:left;vertical-align:top}}
 .critico{{color:#ff8787;font-weight:bold}} .alto{{color:#ffa94d}}
 .medio{{color:#ffd43b}} .baixo{{color:#9db2c0}}
 button{{background:#7a5c1e;color:#fff;border:2px solid #c9a44a;border-radius:8px;
   padding:12px 24px;font-size:17px;cursor:pointer;font-family:inherit;margin-top:14px}}
 button:hover{{background:#97731f}}
 #rumo{{font-style:italic;color:#9db2c0;margin-top:10px}}
</style></head><body>
<header><h1>ARA 771 · Drift Detector</h1>
<div class="sub">bússola desmagnetizada — a infra real divergindo do código · 127.0.0.1:7710</div></header>
<div class="mesa">
 <div><div class="bussola">
   <span class="cardeal norte">N</span><span class="cardeal leste">L</span>
   <span class="cardeal sul">S</span><span class="cardeal oeste">O</span>
   <div class="agulha" id="agulha"><div class="ponta"></div><div class="cauda"></div></div>
   <div class="pino"></div></div>
   <div class="leitura" id="leitura">agulha em repouso…</div></div>
 <div class="painel"><h2 style="margin-top:0">Desvios detectados</h2>
   <table id="tabela"><tr><th>severidade</th><th>recurso/campo</th><th>declarado × observado</th><th>causa provável</th></tr></table>
   <div id="rumo"></div>
   <button id="btnMedir">🧭 Medir o desvio</button></div>
</div>
<script>
const entrada = {DEMO_JSON};
document.getElementById("btnMedir").onclick = async () => {{
  const r = await fetch("/api/detectar",{{method:"POST",headers:{{"Content-Type":"application/json"}},
    body:JSON.stringify(entrada)}});
  const rel = await r.json();
  document.getElementById("agulha").style.transform = "rotate(" + rel.desvio_graus + "deg)";
  document.getElementById("leitura").textContent =
    "agulha a " + rel.desvio_graus + "° do norte · " + rel.desvios.length + " desvio(s) em " + rel.recursos + " recursos";
  document.getElementById("rumo").textContent = rel.rumo;
  document.getElementById("tabela").innerHTML =
    "<tr><th>severidade</th><th>recurso/campo</th><th>declarado × observado</th><th>causa provável</th></tr>" +
    rel.desvios.map(d=>"<tr><td class='"+d.severidade+"'>"+d.severidade+"</td><td>"+d.recurso+"/"+d.campo+
      "</td><td>"+d.declarado+" × "+d.observado+"</td><td>"+d.causa+"</td></tr>").join("");
}};
</script></body></html>"#)
}
