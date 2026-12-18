<p align="center"><img src="assets/demo.gif" alt="ARA 2003 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2003 logo" width="120"></p>

# ARA 2003 — Planificador de Dron de Entrega

**Rutas de dron de última milla con carga, viento y límites de clima: va / cautela / no va, con honestidad.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2003/actions/workflows/ci.yml/badge.svg)

## Qué hace

Desde distancia, carga, viento, batería, velocidad de crucero y entregas por vuelo estima tiempo de vuelo, energía, reserva, margen de alcance y entregas por hora, con avisos de clima.

- Interfaz única: corredores de entrega en azoteas (dark premium dashboard, accent `#f472b6`)
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 2003](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, no external crates)

```bash
./bin/ara2003 demo
./bin/ara2003 plan exemplo/entrada.json
./bin/ara2003 grafico assets/grafico.svg
./bin/ara2003 serve   # http://127.0.0.1:20030
make check
```

## Demo determinista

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

## Entrada de ejemplo

See [`exemplo/entrada.json`](exemplo/entrada.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2003","porta":20030}` |
| GET | `/api/demo` | resultado de la demo determinista |
| POST | `/api/plan` | ejecuta el análisis con tu JSON |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con preferencia guardada en `localStorage`.

## Límites honestos

Solo un modelo de planificación. No sustituye la regulación aérea, la autorización de espacio aéreo, los servicios meteorológicos ni los procedimientos del operador. Nunca vueles contra las normas locales.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
