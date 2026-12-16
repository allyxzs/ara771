pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 7710;

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

/// Atende requisições no listener dado (testes usam porta efêmera).
pub fn atender(listener: TcpListener) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut partes = req.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let linha = cabecalho.lines().next().unwrap_or("");
        let mut it = linha.split_whitespace();
        let metodo = it.next().unwrap_or("");
        let caminho = it.next().unwrap_or("/");
        match (metodo, caminho) {
            ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", &web::pagina_html()),
            ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"agente\":\"ara771\",\"versao\":\"1.0.0\",\"porta\":{PORTA}}}")),
            ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                &nucleo::relatorio_json(&nucleo::relatorio_demo()).serializar()),
            ("POST", "/api/detectar") => match json::analisar(corpo) {
                Ok(entrada) => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                    &nucleo::relatorio_json(&nucleo::detectar(&entrada)).serializar()),
                Err(e) => responder(&mut stream, "400 Bad Request", "application/json; charset=utf-8",
                    &format!("{{\"erro\":\"JSON inválido: {}\"}}", json::escapar(&e))),
            },
            _ => responder(&mut stream, "404 Not Found", "application/json; charset=utf-8",
                "{\"erro\":\"não encontrado\"}"),
        }
    }
}

pub fn servir() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 7710 livre");
    println!("ARA 771 Drift Detector em http://127.0.0.1:{PORTA} (só localhost)");
    atender(listener);
}
