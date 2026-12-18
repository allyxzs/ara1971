# ara1971 · Fermented Drinks Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Kombucha, kéfir y tepache: tiempo, azúcar y gas, con notas honestas de seguridad.**

## Qué hace

Planifica bebidas fermentadas caseras (kombucha, kéfir de agua, kéfir de leche, tepache): azúcar total, volumen de cultivo inicial, ventana de listo ajustada por temperatura, progreso y acidez objetivo, con avisos explícitos sobre alcohol residual, moho y presión en la botella.

## Demo (determinista, sin conexión)

```bash
./bin/ara1971 demo
./bin/ara1971 ferment exemplo/ferment.json
```

```json
{
  "drink": "kombucha",
  "volume_l": 2,
  "sugar_total_g": 140,
  "starter_ml": 200,
  "ready_min_days": 5,
  "ready_max_days": 9,
  "progress_pct": 98.5,
  "target_ph": 3.2,
  "status": "ready",
  "warnings": [
    "residual_alcohol",
    "discard_mold",
    "pressure_bottle"
  ]
}
```

![Screenshot](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1971 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1971 serve        # http://127.0.0.1:19710
./bin/ara1971 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1971","porta":19710}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/ferment` | cálculo principal, cuerpo JSON como `exemplo/ferment.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos centrales, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres READMEs.

## Privacidad

Local-first: solo escucha en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Guía de fermentación casera solamente, no es una autoridad de seguridad alimentaria. Las bebidas fermentadas pueden contener alcohol residual en cantidad que esta herramienta no mide: no las sirvas como sin alcohol y ten cuidado extra con niños, embarazo, medicamentos y quien evita el alcohol. Descarta cualquier lote con moho, olor pútrido o viscosidad: no pruebes para comprobar. Las botellas cerradas acumulan presión y pueden estallar; usa botellas aptas para presión, deja espacio libre y refrigera cuando esté listo.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx — Comida, Sabor y Orígenes).
