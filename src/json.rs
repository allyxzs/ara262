
// Parser JSON mínimo (só std): objetos, listas, textos, números, bool, null.
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Nulo, Bool(bool), Num(f64), Txt(String), Lista(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn get(&self, k: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.iter().find(|(c, _)| c == k).map(|(_, v)| v) } else { None }
    }
    pub fn txt(&self, k: &str) -> String {
        match self.get(k) { Some(Json::Txt(s)) => s.clone(), _ => String::new() }
    }
    pub fn num(&self, k: &str) -> i64 {
        match self.get(k) { Some(Json::Num(v)) => *v as i64, _ => 0 }
    }
    pub fn sim(&self, k: &str) -> bool { matches!(self.get(k), Some(Json::Bool(true))) }
    pub fn lista(&self, k: &str) -> Vec<Json> {
        match self.get(k) { Some(Json::Lista(l)) => l.clone(), _ => Vec::new() }
    }
}
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
pub fn parse(s: &str) -> Result<Json, String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    let v = valor(&b, &mut i)?;
    Ok(v)
}
fn pula(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn valor(b: &[char], i: &mut usize) -> Result<Json, String> {
    pula(b, i);
    if *i >= b.len() { return Err("fim inesperado".into()); }
    match b[*i] {
        '{' => { *i += 1; let mut m = Vec::new(); pula(b, i);
            if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
            loop { let k = match valor(b, i)? { Json::Txt(t) => t, _ => return Err("chave".into()) };
                pula(b, i); if *i >= b.len() || b[*i] != ':' { return Err("esperava :".into()); } *i += 1;
                let v = valor(b, i)?; m.push((k, v)); pula(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == '}' { *i += 1; break; }
                return Err("esperava , ou }".into()); }
            Ok(Json::Obj(m)) }
        '[' => { *i += 1; let mut l = Vec::new(); pula(b, i);
            if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Lista(l)); }
            loop { l.push(valor(b, i)?); pula(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == ']' { *i += 1; break; }
                return Err("esperava , ou ]".into()); }
            Ok(Json::Lista(l)) }
        '"' => { *i += 1; let mut t = String::new();
            while *i < b.len() && b[*i] != '"' {
                if b[*i] == '\\' { *i += 1; if *i >= b.len() { break; }
                    match b[*i] { 'n' => t.push('\n'), 't' => t.push('\t'), 'r' => t.push('\r'),
                        'u' => { let hex: String = b.iter().skip(*i + 1).take(4).collect();
                            if let Ok(c) = u32::from_str_radix(&hex, 16) { if let Some(ch) = char::from_u32(c) { t.push(ch); } }
                            *i += 4; }
                        c => t.push(c) } }
                else { t.push(b[*i]); }
                *i += 1; }
            *i += 1; Ok(Json::Txt(t)) }
        't' => { *i += 4; Ok(Json::Bool(true)) }
        'f' => { *i += 5; Ok(Json::Bool(false)) }
        'n' => { *i += 4; Ok(Json::Nulo) }
        _ => { let ini = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
            let t: String = b[ini..*i].iter().collect();
            t.parse::<f64>().map(Json::Num).map_err(|_| "número inválido".to_string()) }
    }
}
