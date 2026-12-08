# Level and capital rules

Not part of `data/get-all`; implemented in `leekwars_data::rules`.

## Capital per level

`total_capital(level) = 50 + 5·(level − 1) + 45·⌊level / 100⌋`, plus 95 at level 301
(the maximum). Level 301 has 1,780 capital.

## Base characteristics

| Characteristic | Base |
|---|---|
| Life | 100 + 3·(level − 1) |
| Frequency | 100 |
| Cores | 1 |
| RAM | 6 |
| TP | 10 |
| MP | 3 |
| Others | 0 |

## Prices

Capital buys characteristic points by tiers. A tier applies once `from` points of that
characteristic have been bought; each purchase costs `capital` and gives `points`. The last
tier applies forever.

| Characteristic | Tiers (`from`: capital → points) |
|---|---|
| Life | 0: 1 → 4 · 1000: 1 → 3 · 2000: 1 → 2 |
| Strength, wisdom, agility, resistance, science, magic | 0: 1 → 2 · 200: 1 → 1 · 400: 2 → 1 · 600: 3 → 1 |
| Frequency | 0: 1 → 1 |
| Cores, RAM | 20, 30, 40, … 100 capital for the 1st, 2nd, 3rd, … 9th point, then 100 |
| TP | 30, 35, 40, … 100 capital per point (15 tiers), then 100 |
| MP | 20, 40, 60, … 180 capital per point (9 tiers), then 180 |

A purchase that starts in a tier is priced by that tier even if it crosses the next threshold
(1,000 life + 334 purchases at 3 = 2,002).

API: `buy(stat, capital)` (points bought and capital actually spent), `cost(stat, points)`
(`None` if no sequence of purchases lands exactly there), `Allocation` (capital per
characteristic → bonuses, waste, final characteristics at a level).
