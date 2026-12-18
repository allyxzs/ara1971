# ara1971 · Fermented Drinks Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Kombucha, kefir e tepache — tempo, açúcar e gás, com notas honestas de segurança.**

## O que faz

Planeja bebidas fermentadas caseiras (kombucha, kefir de água, kefir de leite, tepache): açúcar total, volume de fermento inicial, janela de prontidão ajustada pela temperatura, progresso e acidez-alvo, com alertas explícitos sobre álcool residual, mofo e pressão na garrafa.

## Demo (determinística, offline)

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

Gráfico gerado pela própria ferramenta (`./bin/ara1971 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1971 serve        # http://127.0.0.1:19710
./bin/ara1971 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1971","porta":19710}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/ferment` | cálculo principal, corpo JSON como `exemplo/ferment.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos centrais, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: só escuta em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Orientação de fermentação caseira apenas, não é autoridade de segurança alimentar. Bebidas fermentadas podem conter álcool residual em quantidade que esta ferramenta não mede: não as sirva como sem álcool e tenha cuidado redobrado com crianças, gestação, medicamentos e quem evita álcool. Descarte qualquer lote com mofo, cheiro podre ou viscosidade — não prove para conferir. Garrafas fechadas acumulam pressão e podem estourar; use garrafas próprias para pressão, deixe espaço livre e refrigere quando pronto.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx — Comida, Sabor & Origens).
