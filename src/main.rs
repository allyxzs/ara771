use ara771::nucleo::{detectar, relatorio_demo, relatorio_json, resumo_texto};
use std::process::exit;

const USO: &str = "ARA 771 — Drift Detector (bússola desmagnetizada)
Infra real divergindo do código, medida em graus. Nada sai da máquina.

Uso:
  ara771 demo                        detecção determinística do exemplo
  ara771 detectar <arquivo.json>     declarado × observado (exit 2 se houver drift)
  ara771 detectar --json <arquivo>   relatório em JSON
  ara771 grafico [arquivo]           SVG da rosa dos ventos (ou stdout)
  ara771 serve                       interface web em http://127.0.0.1:7710
  ara771 --version | --help
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") => print!("{USO}"),
        Some("--version") | Some("-v") => println!("ara771 1.0.0"),
        Some("demo") => print!("{}", resumo_texto(&relatorio_demo())),
        Some("grafico") => {
            let svg = ara771::grafico::grafico_svg();
            match args.get(1) {
                Some(arquivo) => std::fs::write(arquivo, svg).expect("escrever gráfico"),
                None => print!("{svg}"),
            }
        }
        Some("serve") => ara771::servir(),
        Some("detectar") => {
            let json_out = args.iter().any(|a| a == "--json");
            let arquivo = args.iter().skip(1).find(|a| !a.starts_with("--"));
            let Some(arquivo) = arquivo else {
                eprintln!("informe o arquivo JSON declarado/observado");
                exit(1);
            };
            let texto = std::fs::read_to_string(arquivo).expect("ler arquivo de entrada");
            let entrada = ara771::json::analisar(&texto).unwrap_or_else(|e| {
                eprintln!("JSON inválido: {e}");
                exit(1);
            });
            let rel = detectar(&entrada);
            if json_out {
                println!("{}", relatorio_json(&rel).serializar());
            } else {
                print!("{}", resumo_texto(&rel));
            }
            if !rel.desvios.is_empty() {
                exit(2);
            }
        }
        Some(outro) => {
            eprintln!("comando desconhecido: {outro}");
            print!("{USO}");
            exit(1);
        }
    }
}
