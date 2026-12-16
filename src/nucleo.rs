
use crate::json::{esc, parse, Json};
pub const DEMO_JSON: &str = r#"{"cineclube":"Cineclube da Praça","referencia":"2026-12-16",
"filmes":[
 {"titulo":"O Trem das Seis","genero":"drama","duracao_min":98,"votos":24},
 {"titulo":"Maré Baixa","genero":"documentário","duracao_min":74,"votos":31},
 {"titulo":"A Oficina","genero":"comédia","duracao_min":87,"votos":17},
 {"titulo":"Noite Sem Lua","genero":"suspense","duracao_min":112,"votos":12}],
"sessoes":[
 {"filme":"Maré Baixa","data":"2026-12-18","capacidade":60,"inscritos":52,"comentada":true},
 {"filme":"O Trem das Seis","data":"2026-12-19","capacidade":60,"inscritos":38,"comentada":true},
 {"filme":"A Oficina","data":"2026-12-20","capacidade":40,"inscritos":44,"comentada":false}],
"debates":[
 {"tema":"O mar como personagem","interessados":18},
 {"tema":"Trabalho e humor","interessados":6},
 {"tema":"Trilhas sonoras locais","interessados":11}],
"contato_token":"segredo-ficticio-262"}"#;
pub fn mascarar(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() > 4 { format!("{}{}***{}", c[0], c[1], c[c.len() - 1]) }
    else if c.is_empty() { String::new() } else { "***".into() }
}
pub struct Resumo {
    pub clube: String, pub filmes: usize, pub votos: i64, pub vencedor: String,
    pub sessoes: usize, pub comentadas: usize, pub inscritos: i64, pub capacidade: i64,
    pub lotacao_pct: i64, pub debates_quorum: usize, pub debates: usize,
    pub avisos: Vec<String>, pub ranking: Vec<(String, i64)>, pub token: String,
}
pub fn analisar(d: &Json) -> Resumo {
    let filmes = d.lista("filmes"); let sessoes = d.lista("sessoes"); let debates = d.lista("debates");
    let mut ranking: Vec<(String, i64)> = filmes.iter().map(|f| (f.txt("titulo"), f.num("votos"))).collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let votos: i64 = ranking.iter().map(|r| r.1).sum();
    let inscritos: i64 = sessoes.iter().map(|s| s.num("inscritos")).sum();
    let capacidade: i64 = sessoes.iter().map(|s| s.num("capacidade")).sum();
    let mut avisos = Vec::new();
    for s in &sessoes {
        if s.num("inscritos") > s.num("capacidade") {
            avisos.push(format!("sessão de {} superlotada: {}/{}", s.txt("filme"), s.num("inscritos"), s.num("capacidade")));
        }
        if !s.sim("comentada") { avisos.push(format!("sessão de {} ainda sem comentário/debate marcado", s.txt("filme"))); }
    }
    for db in &debates {
        if db.num("interessados") < 8 { avisos.push(format!("debate '{}' sem quórum ({} interessados, mínimo 8)", db.txt("tema"), db.num("interessados"))); }
    }
    Resumo { clube: d.txt("cineclube"), filmes: filmes.len(), votos,
        vencedor: ranking.first().map(|r| r.0.clone()).unwrap_or_default(),
        sessoes: sessoes.len(), comentadas: sessoes.iter().filter(|s| s.sim("comentada")).count(),
        inscritos, capacidade,
        lotacao_pct: if capacidade > 0 { inscritos * 100 / capacidade } else { 0 },
        debates_quorum: debates.iter().filter(|x| x.num("interessados") >= 8).count(),
        debates: debates.len(), avisos, ranking, token: mascarar(&d.txt("contato_token")) }
}
pub fn resumo_json(r: &Resumo) -> String {
    let ranking: Vec<String> = r.ranking.iter().map(|(t, v)| format!("{{\"titulo\":\"{}\",\"votos\":{}}}", esc(t), v)).collect();
    let avisos: Vec<String> = r.avisos.iter().map(|a| format!("\"{}\"", esc(a))).collect();
    format!("{{\"agente\":\"ara262\",\"cineclube\":\"{}\",\"filmes\":{},\"votos_total\":{},\"vencedor\":\"{}\",\"sessoes\":{},\"sessoes_comentadas\":{},\"inscritos\":{},\"capacidade\":{},\"lotacao_pct\":{},\"debates_com_quorum\":{},\"debates_total\":{},\"ranking\":[{}],\"contato_token_mascarado\":\"{}\",\"avisos\":[{}]}}",
        esc(&r.clube), r.filmes, r.votos, esc(&r.vencedor), r.sessoes, r.comentadas, r.inscritos,
        r.capacidade, r.lotacao_pct, r.debates_quorum, r.debates, ranking.join(","), esc(&r.token), avisos.join(","))
}
pub fn demo() -> Resumo { analisar(&parse(DEMO_JSON).unwrap()) }
pub fn imprimir(r: &Resumo) {
    println!("🎬 {} — votação e sessões comentadas", r.clube);
    println!("Filmes na votação: {} · votos: {} · vencedor: {}", r.filmes, r.votos, r.vencedor);
    for (i, (t, v)) in r.ranking.iter().enumerate() { println!("  {}. {} — {} votos", i + 1, t, v); }
    println!("Sessões: {} ({} comentadas) · inscritos {}/{} ({}% de lotação)", r.sessoes, r.comentadas, r.inscritos, r.capacidade, r.lotacao_pct);
    println!("Debates com quórum: {}/{}", r.debates_quorum, r.debates);
    for a in &r.avisos { println!("  ⚠ {}", a); }
    if !r.token.is_empty() { println!("  token de contato (mascarado): {}", r.token); }
}
