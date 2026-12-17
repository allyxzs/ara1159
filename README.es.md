<p align="center"><img src="assets/demo.gif" alt="ARA 1159 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1159 logo" width="120"></p>

# ARA 1159 — Plan Gradual para Niños

**Pasitos semana a semana — una rampa suave para la práctica infantil, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1159/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1159 crea planes graduales de práctica para niños: desde la duración inicial hasta la meta, limita el aumento semanal al 10%, programa sesiones y descanso y marca hitos cada cuatro semanas.

- Interfaz naranja de panel dividido con escalerilla
- Rampa semanal limitada a +10%, hitos y días de descanso
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1159](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1159 demo
./bin/ara1159 plan exemplo/plano.json
./bin/ara1159 grafico assets/grafico.svg
./bin/ara1159 serve   # http://127.0.0.1:11590
make check
```

## Demo determinista

```text
ARA 1159 — Plan Gradual para Niños (demo, 2026-12-17)
- week  1     15 min
- week  2   16.5 min
- week  3   18.2 min
- week  4     20 min  * milestone
- week  5     22 min
- week  6   24.2 min
- week  7     25 min
- week  8     25 min  * milestone
sesión final 25 min · práctica total 497.7 min · 24 sessions · 2 hitos
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | comprobación de estado `{"ok":true,"agente":"ara1159","porta":11590}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | crea un plan gradual |

## Pruebas

```bash
make check
```

El núcleo, la API, los diccionarios trilingües y los README están cubiertos por las pruebas.

## Privacidad

Todo funciona en tu máquina, solo en `127.0.0.1`. Sin cuentas, sin telemetría, sin llamadas de red externa; tus datos nunca salen del ordenador.

## Límites honestos

Un organizador de planificación, no consejo médico, psicológico ni pedagógico. No sustituye a un pediatra, docente ni a ningún profesional; respeta el ritmo, el sueño y el juego del niño y detente si hay dolor o malestar.

## Licencia

MIT — consulta [LICENSE](LICENSE).
