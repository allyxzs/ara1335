<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1335" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1335" width="120"></p>

# ARA 1335 — Curador de Poesia

**Seleciona e contextualiza acervos de poesia numa antologia equilibrada — cobertura de temas, dispersão de épocas e equilíbrio de extensão, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1335/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1335 faz a curadoria de uma antologia a partir de um acervo de poesia descrito por metadados — título, autor, ano, temas e número de versos por poema — e um tamanho alvo para a antologia. Uma seleção greedy determinística escolhe, a cada passo, o poema com maior ganho marginal: temas novos pesam mais, depois abrir uma época nova, um autor novo, o equilíbrio de extensão (curto / médio / longo) e a proximidade da mediana de versos do acervo. O resultado é a seleção em ordem cronológica de leitura, cada poema com nota de curadoria e nota de contexto, mais a cobertura de temas/épocas e as lacunas que ficaram no acervo.

- Seleção greedy maximizando cobertura de temas e dispersão de épocas, equilibrando a extensão
- Nota de contexto por poema: época, extensão e quais temas ele introduz
- Relatório de cobertura (temas, épocas, autores, total de versos) e lacunas explícitas
- Interface trilíngue EN (padrão) / PT / ES com preferência salva — prateleira lilás de lombadas ao lado das páginas abertas da antologia
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código
- Validação de entrada: poemas duplicados, campos faltando, anos/versos fora da faixa e tamanho alvo impossível são rejeitados com erros claros

## Interface

![ARA 1335](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1335 demo
./bin/ara1335 curate exemplo/acervo.json
./bin/ara1335 grafico assets/grafico.svg
./bin/ara1335 serve   # http://127.0.0.1:13350
make check
```

`demo` e `curate` aceitam `--lang en|pt|es` para o título.

## Demo determinística

Acervo fictício fixo (12 poemas inventados, alvo 6, data de referência 2026-12-17), totalmente offline:

```text
ARA 1335 — Poetry Curator (demo, 2026-12-17)
1. "Salt and Cedar" — Lina Mar (1789) [sea, nature] 44 lines · score 4.25 · 1789 · 1700s · 44 lines (long) · deepens themes already present
2. "A Field of Bells" — Oren Vale (1820) [faith, nature, childhood] 12 lines · score 10.34 · 1820 · 1800s · 12 lines (short) · introduces faith, childhood
3. "Letters Never Sent" — Alba Norte (1935) [love, war, memory] 24 lines · score 9.79 · 1935 · 1900-1949 · 24 lines (medium) · introduces love, war
4. "The Night Train North" — Vera Luz (1957) [exile, night, city] 28 lines · score 12.89 · 1957 · 1950-1999 · 28 lines (medium) · introduces exile, night, city
5. "Winter Apiary" — Tomas Rey (1968) [nature, childhood] 14 lines · score 1.87 · 1968 · 1950-1999 · 14 lines (short) · deepens themes already present
6. "What the River Keeps" — Ana Foz (2019) [sea, memory, nature] 22 lines · score 13.50 · 2019 · 2000s · 22 lines (medium) · introduces sea, memory, nature
6 of 12 poems · themes 10/10 (100.0%) · eras 5/5 · 6 authors · 144 lines (avg 24.0) · short 2 medium 3 long 1
gaps: none
```

## Exemplo de entrada

Veja [`exemplo/acervo.json`](exemplo/acervo.json) — dados fictícios e fixos:

```json
{"target": 5, "poems": [{"title": "Harbor at First Light", "author": "Mara Vell",
  "year": 1894, "themes": ["sea", "night", "memory"], "lines": 18}]}
```

Aliases de chaves em português/espanhol também são aceitos (`titulo`, `autor`, `ano`, `temas`, `versos`, `alvo`).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1335","porta":13350}` |
| GET | `/api/demo` | antologia da demo determinística |
| POST | `/api/curate` | curadoria de `{"target":6,"poems":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem o núcleo greedy, a validação, o parsing JSON (incluindo aliases), as rotas do servidor, os dicionários trilíngues (mesmo conjunto de chaves em EN/PT/ES, seletor, preferência salva) e os três READMEs se linkando.

## Privacidade

Roda só em `127.0.0.1:13350`, offline, sem telemetria, sem CDN e sem nuvem. Seu acervo nunca sai da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É curadoria por regras sobre metadados que você fornece. **Não** lê os poemas, não avalia qualidade literária nem libera direitos de publicação — temas e anos valem o que valerem os metadados que você fornecer, e a escolha editorial final é sua.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
