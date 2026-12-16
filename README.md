# ARA 771 — Drift Detector

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 771">

**A infra real divergindo do código desmagnetiza a bússola — este detector mede o desvio em graus.**

O ARA 771 (Rust, só std, zero crates) compara o estado **declarado** (o código de infraestrutura) com o **observado** (a infra real) campo a campo e aponta cada desvio com **severidade** (crítico/alto/médio/baixo — bucket público e criptografia pesam mais que rótulo) e **causa provável** (autoscaler, tag `latest`, abertura manual emergencial, shadow infra…). O conjunto vira um número só: quantos **graus a agulha desviou do norte**, do "norte exato" ao "rumo perdido: parar e realinhar antes de aplicar". Tudo local e determinístico — os estados vêm do JSON que você fornecer, nada é consultado na nuvem.

![print da bússola](assets/print.png)

## Exemplo real (demo)

`./bin/ara771 demo` compara 4 recursos declarados com a infra observada:

```text
ARA 771 — Drift Detector (bússola desmagnetizada)
Recursos comparados: 5 · desvios: 6 (críticos 1, altos 4, médios 1, baixos 0)
Agulha desviada 157° do norte — rumo perdido: parar e realinhar antes de aplicar
  [alto] banco/principal/tamanho: declarado db.m5.large × observado db.m5.xlarge
      causa provável: alteração manual no console/CLI sem atualizar o código
  [critico] bucket/backups/publico: declarado false × observado true
      causa provável: abertura manual emergencial não revertida
  [alto] fila/jobs/(recurso inteiro): declarado presente × observado —
      causa provável: recurso apagado à mão ou nunca aplicado
  [alto] servico/api/imagem: declarado api:1.5.0 × observado api:latest
      causa provável: tag mutável (latest) puxou versão nova sem passar pelo código
  [alto] servico/api/replicas: declarado 3 × observado 5
      causa provável: autoscaler ou escala manual fora do código
  [medio] servidor/temporario/(recurso inteiro): declarado — × observado presente
      causa provável: recurso criado à mão, fora do código (shadow infra)
```

![gráfico da rosa dos ventos](assets/grafico.svg)

## Como rodar (CLI)

Requer Rust/cargo (zero crates externas).

```bash
./bin/ara771 demo                          # detecção determinística do exemplo
./bin/ara771 detectar exemplo/infra.json   # declarado × observado (exit 2 se houver drift)
./bin/ara771 detectar --json meu.json      # relatório em JSON
./bin/ara771 grafico assets/grafico.svg    # SVG da rosa dos ventos
./bin/ara771 serve                         # bússola web em http://127.0.0.1:7710
```

O JSON de entrada traz as listas `declarado`/`observado` de recursos (`tipo`, `nome`, `campos`) — veja `exemplo/infra.json`.

## Interface web

`./bin/ara771 serve` abre a **bússola desmagnetizada** em `http://127.0.0.1:7710`: rosa dos ventos de latão, agulha que gira até o desvio medido e a tabela de desvios com severidade e causa provável.

## API JSON (só localhost)

| Rota | O que faz |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara771","porta":7710}` |
| `GET /api/demo` | relatório da demo em JSON |
| `POST /api/detectar` | corpo = JSON declarado/observado; devolve desvios e graus |

## Testes

```bash
make check   # cargo test + gráfico byte a byte + demo + exemplo
```

## Privacidade

Servidor só em `127.0.0.1:7710`, sem rede externa, sem CDN, sem telemetria. Nenhum dado sai da máquina.

## Licença

MIT © 2026 allyxzs
