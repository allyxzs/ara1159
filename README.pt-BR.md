<p align="center"><img src="assets/demo.gif" alt="ARA 1159 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1159 logo" width="120"></p>

# ARA 1159 — Plano de Crianças

**Passinhos semana a semana — uma rampa gentil para a prática das crianças, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1159/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1159 monta planos graduais de prática para crianças: do tempo inicial ao alvo, limita o aumento semanal a 10%, agenda sessões e descanso e marca conquistas a cada quatro semanas.

- Interface laranja em painel dividido com escadinha
- Rampa semanal limitada a +10%, conquistas e dias de descanso
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1159](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1159 demo
./bin/ara1159 plan exemplo/plano.json
./bin/ara1159 grafico assets/grafico.svg
./bin/ara1159 serve   # http://127.0.0.1:11590
make check
```

## Demo determinística

```text
ARA 1159 — Plano de Crianças (demo, 2026-12-17)
- week  1     15 min
- week  2   16.5 min
- week  3   18.2 min
- week  4     20 min  * milestone
- week  5     22 min
- week  6   24.2 min
- week  7     25 min
- week  8     25 min  * milestone
sessão final 25 min · prática total 497.7 min · 24 sessions · 2 conquistas
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificação de saúde `{"ok":true,"agente":"ara1159","porta":11590}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | monta um plano gradual |

## Testes

```bash
make check
```

Núcleo, API, dicionários trilíngues e READMEs são cobertos pelos testes.

## Privacidade

Tudo roda na sua máquina, só em `127.0.0.1`. Sem contas, sem telemetria, sem chamadas de rede externa; seus dados nunca saem do computador.

## Limites honestos

Um organizador de planejamento, não orientação médica, psicológica ou pedagógica. Não substitui pediatra, professor nem qualquer profissional; respeite o ritmo, o sono e a brincadeira da criança e pare se houver dor ou sofrimento.

## Licença

MIT — veja [LICENSE](LICENSE).
