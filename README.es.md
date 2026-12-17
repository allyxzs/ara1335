<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1335" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1335" width="120"></p>

# ARA 1335 — Curador de Poesía

**Selecciona y contextualiza colecciones de poesía en una antología equilibrada — cobertura de temas, dispersión de épocas y equilibrio de extensión, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1335/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1335 hace la curaduría de una antología desde una colección de poesía descrita por metadatos — título, autor, año, temas y número de versos por poema — y un tamaño objetivo para la antología. Una selección greedy determinística elige, en cada paso, el poema con mayor ganancia marginal: los temas nuevos pesan más, luego abrir una época nueva, un autor nuevo, el equilibrio de extensión (corto / medio / largo) y la cercanía a la mediana de versos de la colección. El resultado es la selección en orden cronológico de lectura, cada poema con nota de curaduría y nota de contexto, más la cobertura de temas/épocas y los vacíos que quedaron en la colección.

- Selección greedy que maximiza la cobertura de temas y la dispersión de épocas, equilibrando la extensión
- Nota de contexto por poema: época, extensión y qué temas introduce
- Informe de cobertura (temas, épocas, autores, total de versos) y vacíos explícitos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada — estante lila de lomos junto a las páginas abiertas de la antología
- CLI + API JSON local, demo determinística sin conexión, gráfico SVG generado por el propio código
- Validación de entrada: poemas duplicados, campos faltantes, años/versos fuera de rango y tamaño objetivo imposible se rechazan con errores claros

## Interfaz

![ARA 1335](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1335 demo
./bin/ara1335 curate exemplo/acervo.json
./bin/ara1335 grafico assets/grafico.svg
./bin/ara1335 serve   # http://127.0.0.1:13350
make check
```

`demo` y `curate` aceptan `--lang en|pt|es` para el título.

## Demo determinística

Colección ficticia fija (12 poemas inventados, objetivo 6, fecha de referencia 2026-12-17), totalmente sin conexión:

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

## Ejemplo de entrada

Mira [`exemplo/acervo.json`](exemplo/acervo.json) — datos ficticios y fijos:

```json
{"target": 5, "poems": [{"title": "Harbor at First Light", "author": "Mara Vell",
  "year": 1894, "themes": ["sea", "night", "memory"], "lines": 18}]}
```

También se aceptan alias de claves en portugués/español (`titulo`, `autor`, `ano`, `temas`, `versos`, `alvo`).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1335","porta":13350}` |
| GET | `/api/demo` | antología de la demo determinística |
| POST | `/api/curate` | curaduría de `{"target":6,"poems":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren el núcleo greedy, la validación, el parsing JSON (incluidos los alias), las rutas del servidor, los diccionarios trilingües (mismo conjunto de claves en EN/PT/ES, selector, preferencia guardada) y los tres READMEs enlazándose entre sí.

## Privacidad

Corre solo en `127.0.0.1:13350`, sin conexión, sin telemetría, sin CDN y sin nube. Tu colección nunca sale de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es curaduría por reglas sobre metadatos que aportas. **No** lee los poemas, no evalúa la calidad literaria ni libera derechos de publicación — los temas y años valen lo que valgan los metadatos que aportes, y la elección editorial final es tuya.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
