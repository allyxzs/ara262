
use crate::nucleo::demo;
pub fn grafico_svg() -> String {
    let r = demo();
    let max = r.ranking.iter().map(|x| x.1).max().unwrap_or(1).max(1);
    let cores = ["#f59e0b", "#fbbf24", "#d97706", "#92400e"];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 380\">\n<rect width=\"720\" height=\"380\" fill=\"#141210\"/>\n<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#fff\">Cinema em Grupo — votação do cineclube</text>\n");
    for (i, (t, v)) in r.ranking.iter().enumerate() {
        let y = 92 + i * 68; let larg = 400 * v / max;
        s += &format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" fill=\"#fde68a\">{}</text>\n", y + 24, t);
        s += &format!("<rect x=\"230\" y=\"{}\" width=\"400\" height=\"32\" rx=\"16\" fill=\"#292524\"/>\n", y);
        s += &format!("<rect x=\"230\" y=\"{}\" width=\"{}\" height=\"32\" rx=\"16\" fill=\"{}\"/>\n", y, larg, cores[i % 4]);
        s += &format!("<text x=\"644\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" fill=\"#fff\">{}</text>\n", y + 24, v);
    }
    s += "</svg>\n"; s
}
