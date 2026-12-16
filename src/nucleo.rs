// Núcleo do Drift Detector: declarado (código) × observado (infra real),
// severidade por campo, causa provável e desvio da agulha em graus.
use crate::json::Valor;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Desvio {
    pub recurso: String,
    pub campo: String,
    pub declarado: String,
    pub observado: String,
    pub severidade: &'static str,
    pub causa: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub recursos: usize,
    pub desvios: Vec<Desvio>,
    pub criticos: usize,
    pub altos: usize,
    pub medios: usize,
    pub baixos: usize,
    pub desvio_graus: i64,
    pub rumo: &'static str,
}

fn severidade(campo: &str) -> &'static str {
    let c = campo.to_lowercase();
    if ["publico", "public", "criptografia", "encryption", "senha", "password",
        "acesso", "firewall", "aberto"].iter().any(|k| c.contains(k)) {
        "critico"
    } else if ["imagem", "image", "versao", "version", "replicas", "instancias",
               "tamanho", "size", "memoria", "cpu"].iter().any(|k| c.contains(k)) {
        "alto"
    } else if ["rotulo", "label", "tag", "descricao", "nome"].iter().any(|k| c.contains(k)) {
        "baixo"
    } else {
        "medio"
    }
}

fn causa(campo: &str, declarado: &str, observado: &str) -> &'static str {
    let c = campo.to_lowercase();
    if c.contains("replicas") || c.contains("instancias") {
        "autoscaler ou escala manual fora do código"
    } else if (c.contains("imagem") || c.contains("image") || c.contains("versao"))
        && (observado.ends_with(":latest") || observado == "latest") {
        "tag mutável (latest) puxou versão nova sem passar pelo código"
    } else if c.contains("publico") || c.contains("public") || c.contains("firewall") {
        "abertura manual emergencial não revertida"
    } else if declarado == "—" {
        "recurso criado à mão, fora do código (shadow infra)"
    } else if observado == "—" {
        "recurso apagado à mão ou nunca aplicado"
    } else {
        "alteração manual no console/CLI sem atualizar o código"
    }
}

fn mapa_recursos(entrada: &Valor, chave: &str) -> BTreeMap<String, BTreeMap<String, Valor>> {
    let mut mapa = BTreeMap::new();
    for rec in entrada.get(chave).map(|v| v.lista()).unwrap_or(&[]) {
        let tipo = rec.get("tipo").and_then(|v| v.texto()).unwrap_or("?");
        let nome = rec.get("nome").and_then(|v| v.texto()).unwrap_or("?");
        let campos = rec.get("campos").and_then(|v| v.objeto()).cloned().unwrap_or_default();
        mapa.insert(format!("{tipo}/{nome}"), campos);
    }
    mapa
}

pub fn detectar(entrada: &Valor) -> Relatorio {
    let declarados = mapa_recursos(entrada, "declarado");
    let observados = mapa_recursos(entrada, "observado");
    let mut desvios = Vec::new();
    let mut recursos: Vec<&String> = declarados.keys().chain(observados.keys()).collect();
    recursos.sort();
    recursos.dedup();
    for recurso in &recursos {
        match (declarados.get(*recurso), observados.get(*recurso)) {
            (Some(_), None) => desvios.push(Desvio {
                recurso: (*recurso).clone(), campo: "(recurso inteiro)".into(),
                declarado: "presente".into(), observado: "—".into(),
                severidade: "alto", causa: causa("", "presente", "—"),
            }),
            (None, Some(_)) => desvios.push(Desvio {
                recurso: (*recurso).clone(), campo: "(recurso inteiro)".into(),
                declarado: "—".into(), observado: "presente".into(),
                severidade: "medio", causa: causa("", "—", "presente"),
            }),
            (Some(dec), Some(obs)) => {
                let mut campos: Vec<&String> = dec.keys().chain(obs.keys()).collect();
                campos.sort();
                campos.dedup();
                for campo in campos {
                    let d = dec.get(campo);
                    let o = obs.get(campo);
                    if d != o {
                        let ds = d.map(|v| v.mostrar()).unwrap_or_else(|| "—".into());
                        let os = o.map(|v| v.mostrar()).unwrap_or_else(|| "—".into());
                        desvios.push(Desvio {
                            recurso: (*recurso).clone(), campo: campo.clone(),
                            severidade: severidade(campo),
                            causa: causa(campo, &ds, &os),
                            declarado: ds, observado: os,
                        });
                    }
                }
            }
            (None, None) => {}
        }
    }
    let peso = |s: &str| match s { "critico" => 45, "alto" => 25, "medio" => 12, _ => 4 };
    let graus: i64 = desvios.iter().map(|d| peso(d.severidade)).sum::<i64>().min(180);
    let contar = |s: &str| desvios.iter().filter(|d| d.severidade == s).count();
    Relatorio {
        recursos: recursos.len(),
        criticos: contar("critico"), altos: contar("alto"),
        medios: contar("medio"), baixos: contar("baixo"),
        desvio_graus: graus,
        rumo: if graus == 0 { "norte exato: infra fiel ao código" }
              else if graus <= 30 { "desvio leve: corrigir na próxima janela" }
              else if graus <= 90 { "bússola desmagnetizada: reconciliar já" }
              else { "rumo perdido: parar e realinhar antes de aplicar" },
        desvios,
    }
}

pub const DEMO_JSON: &str = r#"{
  "declarado": [
    {"tipo": "bucket", "nome": "backups", "campos": {"publico": false, "criptografia": "aes256", "rotulo": "prod"}},
    {"tipo": "servico", "nome": "api", "campos": {"replicas": 3, "imagem": "api:1.5.0", "cpu": 2}},
    {"tipo": "banco", "nome": "principal", "campos": {"versao": "15.4", "tamanho": "db.m5.large"}},
    {"tipo": "fila", "nome": "jobs", "campos": {"retencao_dias": 7}}
  ],
  "observado": [
    {"tipo": "bucket", "nome": "backups", "campos": {"publico": true, "criptografia": "aes256", "rotulo": "prod"}},
    {"tipo": "servico", "nome": "api", "campos": {"replicas": 5, "imagem": "api:latest", "cpu": 2}},
    {"tipo": "banco", "nome": "principal", "campos": {"versao": "15.4", "tamanho": "db.m5.xlarge"}},
    {"tipo": "servidor", "nome": "temporario", "campos": {"tamanho": "t3.micro"}}
  ]
}"#;

pub fn relatorio_demo() -> Relatorio {
    detectar(&crate::json::analisar(DEMO_JSON).expect("demo válida"))
}

pub fn resumo_texto(r: &Relatorio) -> String {
    let mut linhas = vec![
        "ARA 771 — Drift Detector (bússola desmagnetizada)".to_string(),
        format!("Recursos comparados: {} · desvios: {} (críticos {}, altos {}, médios {}, baixos {})",
                r.recursos, r.desvios.len(), r.criticos, r.altos, r.medios, r.baixos),
        format!("Agulha desviada {}° do norte — {}", r.desvio_graus, r.rumo),
    ];
    if r.desvios.is_empty() {
        linhas.push("Nenhum drift: a infra real segue o código. 🧭".into());
    }
    for d in &r.desvios {
        linhas.push(format!("  [{}] {}/{}: declarado {} × observado {}",
                            d.severidade, d.recurso, d.campo, d.declarado, d.observado));
        linhas.push(format!("      causa provável: {}", d.causa));
    }
    linhas.join("\n") + "\n"
}

pub fn relatorio_json(r: &Relatorio) -> Valor {
    let mut raiz = BTreeMap::new();
    raiz.insert("recursos".into(), Valor::Numero(r.recursos as f64));
    raiz.insert("desvio_graus".into(), Valor::Numero(r.desvio_graus as f64));
    raiz.insert("rumo".into(), Valor::Texto(r.rumo.into()));
    raiz.insert("criticos".into(), Valor::Numero(r.criticos as f64));
    raiz.insert("altos".into(), Valor::Numero(r.altos as f64));
    raiz.insert("medios".into(), Valor::Numero(r.medios as f64));
    raiz.insert("baixos".into(), Valor::Numero(r.baixos as f64));
    raiz.insert("desvios".into(), Valor::Lista(r.desvios.iter().map(|d| {
        let mut m = BTreeMap::new();
        m.insert("recurso".into(), Valor::Texto(d.recurso.clone()));
        m.insert("campo".into(), Valor::Texto(d.campo.clone()));
        m.insert("declarado".into(), Valor::Texto(d.declarado.clone()));
        m.insert("observado".into(), Valor::Texto(d.observado.clone()));
        m.insert("severidade".into(), Valor::Texto(d.severidade.into()));
        m.insert("causa".into(), Valor::Texto(d.causa.into()));
        Valor::Objeto(m)
    }).collect()));
    Valor::Objeto(raiz)
}
