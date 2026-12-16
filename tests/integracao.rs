use ara771::json::{analisar, Valor};
use ara771::nucleo::{detectar, relatorio_demo, DEMO_JSON};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_acha_desvios_com_severidade_e_causa() {
    let r = relatorio_demo();
    assert_eq!(r.recursos, 5);
    assert_eq!(r.criticos, 1, "bucket público é crítico");
    assert!(r.altos >= 3);
    assert!(r.desvio_graus > 90, "agulha bem desviada: {}", r.desvio_graus);
    let bucket = r.desvios.iter().find(|d| d.campo == "publico").unwrap();
    assert_eq!(bucket.severidade, "critico");
    assert!(bucket.causa.contains("manual"));
    let imagem = r.desvios.iter().find(|d| d.campo == "imagem").unwrap();
    assert!(imagem.causa.contains("latest"));
    let replicas = r.desvios.iter().find(|d| d.campo == "replicas").unwrap();
    assert!(replicas.causa.contains("autoscaler"));
}

#[test]
fn sem_drift_agulha_no_norte() {
    let entrada = analisar(
        r#"{"declarado":[{"tipo":"servico","nome":"api","campos":{"replicas":3}}],
            "observado":[{"tipo":"servico","nome":"api","campos":{"replicas":3}}]}"#,
    ).unwrap();
    let r = detectar(&entrada);
    assert!(r.desvios.is_empty());
    assert_eq!(r.desvio_graus, 0);
    assert!(r.rumo.contains("norte exato"));
}

#[test]
fn recurso_extra_e_ausente_viram_desvio() {
    let entrada = analisar(
        r#"{"declarado":[{"tipo":"fila","nome":"jobs","campos":{}}],
            "observado":[{"tipo":"servidor","nome":"temp","campos":{}}]}"#,
    ).unwrap();
    let r = detectar(&entrada);
    assert_eq!(r.desvios.len(), 2);
    assert!(r.desvios.iter().any(|d| d.causa.contains("shadow")));
    assert!(r.desvios.iter().any(|d| d.causa.contains("apagado")));
}

#[test]
fn rotulo_e_desvio_baixo() {
    let entrada = analisar(
        r#"{"declarado":[{"tipo":"bucket","nome":"b","campos":{"rotulo":"prod"}}],
            "observado":[{"tipo":"bucket","nome":"b","campos":{"rotulo":"dev"}}]}"#,
    ).unwrap();
    let r = detectar(&entrada);
    assert_eq!(r.baixos, 1);
    assert_eq!(r.desvio_graus, 4);
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(relatorio_demo(), relatorio_demo());
    assert_eq!(ara771::grafico::grafico_svg(), ara771::grafico::grafico_svg());
    assert!(analisar(DEMO_JSON).is_ok());
    assert!(matches!(analisar("{quebrado"), Err(_)));
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara771::atender(listener));

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara771\""));
    assert!(health.contains("\"porta\":7710"));

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    let corpo = demo.split("\r\n\r\n").nth(1).unwrap();
    let valor = analisar(corpo).unwrap();
    assert!(matches!(valor.get("desvio_graus"), Some(Valor::Numero(n)) if *n > 90.0));

    let entrada = r#"{"declarado":[],"observado":[]}"#;
    let post = requisitar(porta, &format!(
        "POST /api/detectar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{entrada}",
        entrada.len()));
    assert!(post.contains("\"desvio_graus\":0"));

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("bússola desmagnetizada"));
    assert!(pagina.contains("agulha"));
}
