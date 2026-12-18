# ara1991 · Campfire Cooking Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Refeições na fogueira, brasas e ferro fundido — um caderno que respeita o fogo.**

## O que faz

Estima o carvão para frigideira, panela de ferro, grelha ou pacotes de alumínio, traz plano de calor das brasas e faixa de tempo, lista de cuidados com o ferro fundido e alertas de segurança conforme o vento.

## Demo (determinística, offline)

```bash
./bin/ara1991 demo
./bin/ara1991 fire exemplo/fire.json
```

```json
{
  "dish": "skillet potatoes and eggs",
  "method": "skillet",
  "servings": 4,
  "coal_needed_kg": 1.9,
  "coal_have_kg": 2.5,
  "cook_minutes": "12-20",
  "heat_plan": "two-zone coals: a hot ring under the skillet edge, a cooler center to park food",
  "cast_iron_care": [
    "preheat the iron gradually, never empty over the hottest coals",
    "oil lightly after cooking while warm; wipe, do not soak",
    "dry over residual heat before storing"
  ],
  "safety": [
    "check local fire rules, permits and bans before lighting anything",
    "never leave fire or hot coals unattended",
    "water bucket and shovel within reach",
    "extinguish until cold to the touch before leaving"
  ],
  "warnings": []
}
```

![Print da interface](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1991 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1991 serve        # http://127.0.0.1:19910
./bin/ara1991 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês por padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1991","porta":19910}` |
| `GET /api/demo` | resultado da demo determinística |
| `POST /api/fire` | cálculo principal, corpo JSON como `exemplo/fire.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local e privado: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Fogo não é brinquedo: regras locais, licenças e proibições de queima sempre vencem este caderno — confira antes de acender qualquer coisa e nunca acenda fogo onde é proibido. Nunca deixe fogo ou brasas sem vigilância, tenha água e pá à mão, atenção ao vento e à vegetação seca, e apague até esfriar ao toque. Tempos e carvão são estimativas; o alimento deve atingir temperaturas internas seguras (use termômetro).

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
