
use ara262::grafico::grafico_svg;
use ara262::json::parse;
use ara262::nucleo::{analisar, demo, mascarar, resumo_json, DEMO_JSON};
use ara262::web::PAGINA;
#[test] fn demo_vencedor_e_lotacao() {
    let r = demo();
    assert_eq!(r.vencedor, "Maré Baixa"); assert_eq!(r.votos, 84);
    assert_eq!(r.inscritos, 134); assert_eq!(r.capacidade, 160); assert_eq!(r.lotacao_pct, 83);
    assert_eq!(r.debates_quorum, 2);
}
#[test] fn avisos_superlotacao_e_quorum() {
    let r = demo();
    assert!(r.avisos.iter().any(|a| a.contains("superlotada")));
    assert!(r.avisos.iter().any(|a| a.contains("quórum")));
}
#[test] fn mascara_e_json() {
    assert!(!mascarar("segredo-ficticio-262").contains("segredo"));
    let j = resumo_json(&demo());
    assert!(!j.contains("segredo")); assert!(j.contains("\"agente\":\"ara262\""));
    assert!(parse(DEMO_JSON).is_ok()); assert!(parse("{quebrado").is_err());
}
#[test] fn grafico_deterministico() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("Maré Baixa")); }
#[test] fn pagina_tem_cartazes() { assert!(PAGINA.contains("cartazes")); assert!(PAGINA.contains("2620")); }
#[test] fn vazio_nao_quebra() { let r = analisar(&parse("{}").unwrap()); assert_eq!(r.lotacao_pct, 0); }

#[test] fn servidor_health_demo_post_pagina() {
    use std::io::{Read, Write};
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara262"))
        .args(["serve", "26299"]).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(400));
    let pedir = |req: &str| -> String {
        let mut c = std::net::TcpStream::connect("127.0.0.1:26299").unwrap();
        c.write_all(req.as_bytes()).unwrap();
        let mut r = String::new(); c.read_to_string(&mut r).unwrap(); r
    };
    assert!(pedir("GET /api/health HTTP/1.1\r\n\r\n").contains("\"porta\":2620"));
    assert!(pedir("GET /api/demo HTTP/1.1\r\n\r\n").contains("Maré Baixa"));
    let corpo = "{}";
    assert!(pedir(&format!("POST /api/programar HTTP/1.1\r\nContent-Length: {}\r\n\r\n{}", corpo.len(), corpo)).contains("ara262"));
    assert!(pedir("GET / HTTP/1.1\r\n\r\n").contains("Cinema em Grupo"));
    filho.kill().unwrap();
}
