# ara1991 · Campfire Cooking Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Comidas en la fogata, brasas y hierro fundido — un cuaderno que respeta el fuego.**

## Qué hace

Estima el carbón para sartén, olla de hierro, parrilla o paquetes de aluminio, da un plan de calor de brasas y rango de tiempo, lista de cuidados del hierro fundido y avisos de seguridad según el viento.

## Demo (determinista, sin conexión)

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

![Captura de la interfaz](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1991 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1991 serve        # http://127.0.0.1:19910
./bin/ara1991 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1991","porta":19910}` |
| `GET /api/demo` | resultado de la demo determinista |
| `POST /api/fire` | cálculo principal, cuerpo JSON como `exemplo/fire.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local y privado: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

El fuego no es un juguete: las reglas locales, permisos y prohibiciones de quema siempre ganan a este cuaderno; revísalas antes de encender nada y nunca enciendas fuego donde está prohibido. Nunca dejes un fuego o brasas sin vigilancia, ten agua y pala a mano, cuidado con el viento y la vegetación seca, y apaga hasta que esté frío al tacto. Tiempos y carbón son estimaciones; la comida debe alcanzar temperaturas internas seguras (usa un termómetro).

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
