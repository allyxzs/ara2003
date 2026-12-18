<p align="center"><img src="assets/demo.gif" alt="ARA 2003 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2003 logo" width="120"></p>

# ARA 2003 — Planejador de Drone de Entrega

**Rotas de drone de última milha com carga, vento e limites de clima — vai / cautela / não vai, com honestidade.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2003/actions/workflows/ci.yml/badge.svg)

## O que faz

A partir de distância, carga, vento, bateria, velocidade de cruzeiro e entregas por voo, estima tempo de voo, energia, reserva, margem de alcance e entregas por hora, com avisos de clima.

- Interface única: corredores de entrega em telhados (dark premium dashboard, accent `#f472b6`)
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 2003](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, no external crates)

```bash
./bin/ara2003 demo
./bin/ara2003 plan exemplo/entrada.json
./bin/ara2003 grafico assets/grafico.svg
./bin/ara2003 serve   # http://127.0.0.1:20030
make check
```

## Demo determinística

```text
ARA 2003 — Delivery Drone Planner (demo, 2026-12-18)
verdict: go
- flight_min: 15.16 min
- energy_wh: 101.29 Wh
- reserve_pct: 79.74 %
- range_margin_km: 28.51 km
- deliveries_hour: 6.63
- wind_penalty_pct: 40.00 %
warnings: none
```

## Entrada de exemplo

See [`exemplo/entrada.json`](exemplo/entrada.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2003","porta":20030}` |
| GET | `/api/demo` | resultado da demo determinística |
| POST | `/api/plan` | executa a análise com seu JSON |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

Apenas um modelo de planejamento. Não substitui regulação de aviação, autorização de espaço aéreo, serviços de meteorologia nem procedimentos de segurança do operador. Nunca voe contra as regras locais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
