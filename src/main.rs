
use ara262::grafico::grafico_svg;
use ara262::json::parse;
use ara262::nucleo::{analisar, demo, imprimir};
use ara262::web::serve;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        None | Some("-h") | Some("--help") => println!("Uso: ara262 demo | programar <arquivo.json> | grafico [saida.svg] | serve | --version"),
        Some("--version") => println!("ara262 1.0.0"),
        Some("demo") => imprimir(&demo()),
        Some("programar") => {
            let arq = a.get(1).expect("informe o arquivo JSON");
            let txt = std::fs::read_to_string(arq).expect("não li o arquivo");
            imprimir(&analisar(&parse(&txt).expect("JSON inválido")));
        }
        Some("grafico") => {
            let svg = grafico_svg();
            if let Some(saida) = a.get(1) { std::fs::write(saida, svg).unwrap(); println!("{}", saida); }
            else { print!("{}", svg); }
        }
        Some("serve") => serve(a.get(1).and_then(|p| p.parse().ok()).unwrap_or(2620)),
        Some(outro) => { eprintln!("comando desconhecido: {}", outro); std::process::exit(2); }
    }
}
