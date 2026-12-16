
use crate::json::parse;
use crate::nucleo::{analisar, resumo_json, DEMO_JSON};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PAGINA: &str = r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 262 · Cinema em Grupo</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:#141210;color:#fef3c7}
main{max-width:1120px;margin:auto;padding:42px 28px}.pill{display:inline-block;padding:7px 14px;border:1px solid #f59e0b88;border-radius:99px;color:#fcd34d}
h1{font-size:54px;margin:14px 0 4px;color:#fff}.sub{color:#d6d3d1}
.cartazes{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin:28px 0}
.cartaz{aspect-ratio:2/3;border-radius:18px;padding:18px;display:flex;flex-direction:column;justify-content:flex-end;border:1px solid #ffffff2a}
.cartaz b{font-size:22px;color:#fff}.barra{height:10px;background:#0008;border-radius:99px;margin-top:10px}.barra i{display:block;height:100%;background:#f59e0b;border-radius:99px}
.card{background:#ffffff0d;border:1px solid #ffffff22;border-radius:24px;padding:22px;margin-top:16px}
.grande{font-size:64px;font-weight:800;color:#fbbf24}
@media(max-width:800px){.cartazes{grid-template-columns:repeat(2,1fr)}h1{font-size:38px}}
</style></head><body><main>
<span class="pill">ARA 262 · 127.0.0.1:2620 · local</span>
<h1>Cinema em Grupo</h1><p class="sub">Sessões comentadas e cineclubes — cartazes, votação e debate.</p>
<div class="cartazes" id="cartazes"></div>
<section class="card"><div class="grande" id="lotacao">—%</div><p>lotação das sessões · debates com quórum: <b id="quorum"></b></p><ul id="avisos"></ul></section>
</main><script>
const fundos=['linear-gradient(160deg,#78350f,#f59e0b)','linear-gradient(160deg,#164e63,#f59e0b)','linear-gradient(160deg,#4a044e,#d97706)','linear-gradient(160deg,#111827,#92400e)'];
fetch('/api/demo').then(r=>r.json()).then(d=>{
 const max=Math.max(...d.dados.filmes.map(f=>f.votos));
 cartazes.innerHTML=d.dados.filmes.map((f,i)=>'<article class="cartaz" style="background:'+fundos[i%4]+'"><small>'+f.genero+' · '+f.duracao_min+' min</small><b>'+f.titulo+'</b><div class="barra"><i style="width:'+(100*f.votos/max)+'%"></i></div><small>'+f.votos+' votos</small></article>').join('');
 lotacao.textContent=d.resultado.lotacao_pct+'%';
 quorum.textContent=d.resultado.debates_com_quorum+'/'+d.resultado.debates_total;
 avisos.innerHTML=d.resultado.avisos.map(a=>'<li>⚠ '+a+'</li>').join('');
});
</script></body></html>"#;
fn responder(s: &mut std::net::TcpStream, tipo: &str, corpo: &str) {
    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", tipo, corpo.len(), corpo);
}
pub fn serve(porta: u16) {
    let l = TcpListener::bind(("127.0.0.1", porta)).expect("porta ocupada");
    println!("ARA 262 Cinema em Grupo em http://127.0.0.1:{}", porta);
    for fluxo in l.incoming() {
        if let Ok(mut s) = fluxo {
            let mut buf = [0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let linha = req.lines().next().unwrap_or("").to_string();
            if linha.starts_with("GET /api/health") {
                responder(&mut s, "application/json", "{\"ok\":true,\"agente\":\"ara262\",\"porta\":2620}");
            } else if linha.starts_with("GET /api/demo") {
                let corpo = format!("{{\"dados\":{},\"resultado\":{}}}", DEMO_JSON, resumo_json(&analisar(&parse(DEMO_JSON).unwrap())));
                responder(&mut s, "application/json; charset=utf-8", &corpo);
            } else if linha.starts_with("POST /api/programar") {
                let corpo_req = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                match parse(corpo_req) {
                    Ok(d) => responder(&mut s, "application/json; charset=utf-8", &resumo_json(&analisar(&d))),
                    Err(_) => responder(&mut s, "application/json", "{\"erro\":\"JSON inválido\"}"),
                }
            } else if linha.starts_with("GET / ") || linha.starts_with("GET / HTTP") {
                responder(&mut s, "text/html; charset=utf-8", PAGINA);
            } else {
                responder(&mut s, "application/json", "{\"erro\":\"não encontrado\"}");
            }
        }
    }
}
