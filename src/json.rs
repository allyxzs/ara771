// JSON mínimo (só std): parser + serialização para o Drift Detector.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self { Valor::Objeto(m) => m.get(chave), _ => None }
    }
    pub fn texto(&self) -> Option<&str> {
        match self { Valor::Texto(s) => Some(s), _ => None }
    }
    pub fn lista(&self) -> &[Valor] {
        match self { Valor::Lista(l) => l, _ => &[] }
    }
    pub fn objeto(&self) -> Option<&BTreeMap<String, Valor>> {
        match self { Valor::Objeto(m) => Some(m), _ => None }
    }
    pub fn mostrar(&self) -> String {
        match self {
            Valor::Nulo => "null".into(),
            Valor::Bool(b) => b.to_string(),
            Valor::Numero(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") }
            }
            Valor::Texto(s) => s.clone(),
            outro => outro.serializar(),
        }
    }
    pub fn serializar(&self) -> String {
        match self {
            Valor::Nulo => "null".into(),
            Valor::Bool(b) => b.to_string(),
            Valor::Numero(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") }
            }
            Valor::Texto(s) => format!("\"{}\"", escapar(s)),
            Valor::Lista(l) => format!("[{}]", l.iter().map(|v| v.serializar()).collect::<Vec<_>>().join(",")),
            Valor::Objeto(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("\"{}\":{}", escapar(k), v.serializar()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> { bytes: &'a [u8], pos: usize }
impl<'a> Parser<'a> {
    fn espaco(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() { self.pos += 1; }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espaco();
        match self.bytes.get(self.pos) {
            Some(b'{') => self.objeto(),
            Some(b'[') => self.lista(),
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Valor::Bool(true)),
            Some(b'f') => self.literal("false", Valor::Bool(false)),
            Some(b'n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("fim inesperado do JSON".into()),
        }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(v)
        } else { Err(format!("literal inválido na posição {}", self.pos)) }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let ini = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
            self.pos += 1;
        }
        std::str::from_utf8(&self.bytes[ini..self.pos]).unwrap_or("")
            .parse::<f64>().map(Valor::Numero)
            .map_err(|_| format!("número inválido na posição {ini}"))
    }
    fn texto(&mut self) -> Result<String, String> {
        self.pos += 1; // aspas iniciais
        let mut out = String::new();
        loop {
            match self.bytes.get(self.pos) {
                None => return Err("string não terminada".into()),
                Some(b'"') => { self.pos += 1; return Ok(out); }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.bytes.get(self.pos) {
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(b'u') => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos + 1..self.pos + 5).unwrap_or(&[]))
                                .unwrap_or("0");
                            let codigo = u32::from_str_radix(hex, 16).unwrap_or(0xfffd);
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                            self.pos += 4;
                        }
                        Some(&c) => out.push(c as char),
                        None => return Err("escape incompleto".into()),
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    let resto = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "UTF-8 inválido".to_string())?;
                    let c = resto.chars().next().unwrap();
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }
    fn objeto(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut mapa = BTreeMap::new();
        self.espaco();
        if self.bytes.get(self.pos) == Some(&b'}') { self.pos += 1; return Ok(Valor::Objeto(mapa)); }
        loop {
            self.espaco();
            let chave = self.texto()?;
            self.espaco();
            if self.bytes.get(self.pos) != Some(&b':') { return Err("esperado ':' em objeto".into()); }
            self.pos += 1;
            let v = self.valor()?;
            mapa.insert(chave, v);
            self.espaco();
            match self.bytes.get(self.pos) {
                Some(b',') => { self.pos += 1; }
                Some(b'}') => { self.pos += 1; return Ok(Valor::Objeto(mapa)); }
                _ => return Err("esperado ',' ou '}' em objeto".into()),
            }
        }
    }
    fn lista(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut itens = Vec::new();
        self.espaco();
        if self.bytes.get(self.pos) == Some(&b']') { self.pos += 1; return Ok(Valor::Lista(itens)); }
        loop {
            itens.push(self.valor()?);
            self.espaco();
            match self.bytes.get(self.pos) {
                Some(b',') => { self.pos += 1; }
                Some(b']') => { self.pos += 1; return Ok(Valor::Lista(itens)); }
                _ => return Err("esperado ',' ou ']' em lista".into()),
            }
        }
    }
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espaco();
    if p.pos != texto.len() { return Err("conteúdo extra após o JSON".into()); }
    Ok(v)
}
