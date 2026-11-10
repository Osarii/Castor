# Fiber → Castor: corridas medidas (2026-11-09)

Modo experimento sobre 7a4fe1b (misión 006). 12 corridas de a una, 3 por lado. Claude total: US$ 1,69.

## Resumen por mutación (agente que repara)

| Mutación | Castor | Reparaciones | Entrada nueva (media ± desv.) | Entrada total | Salida | Tiempo (mediana) | Claude US$ (media) | Consulta Castor |
|---|---|---|---|---|---|---|---|---|
| dependencia-faltante (Codex) | sin | 2, 1, 1 | 19,2k ± 2,2k | 93,0k | 0,31k | 2m21s | 0,148 | – |
| dependencia-faltante (Codex) | con | 1, 1, 1 | 16,1k ± 0,1k | 74,6k | 0,29k | 2m42s | 0,176 | guía 4.11, 0,8–1,0 s |
| require-en-esm (Antigravity) | sin | 1, 1, 1 | 44,7k ± 6,1k | 249,9k | 14,5k | 2m34s | 0,102 | – |
| require-en-esm (Antigravity) | con | 1, 1, 1 | 38,8k ± 11,1k | 256,8k | 11,7k | 2m43s | 0,137 | guía 6.09/5.41, 0,8 s |

## Todas las corridas

| corrida | mutación | Castor | resultado | reparaciones | tiempo | Claude $ | Claude tok (in/cache/out) | Codex tok | Antigravity tok | consulta Castor |
|---|---|---|---|---|---|---|---|---|---|---|
| 922a6f0d | dependencia-faltante | sin | VERIFIED | 2 | 4m37s | 0.1978 | 41.4k/67.9k/21.6k | 20.6k/68.1k/298 | 49.5k/257.0k/11.3k | - |
| 43bdad32 | dependencia-faltante | con | VERIFIED | 1 | 2m42s | 0.1599 | 33.4k/38.8k/17.9k | 16.1k/58.5k/255 | - | guia_agregada (4.112), 974 ms |
| 17f800b7 | require-en-esm | sin | VERIFIED | 1 | 3m29s | 0.0843 | 24.8k/104.5k/4.9k | - | 53.4k/271.5k/24.9k | - |
| c8ef1f3c | require-en-esm | con | VERIFIED | 1 | 2m33s | 0.0979 | 24.5k/38.8k/9.0k | - | 25.8k/218.0k/10.7k | guia_agregada (6.086, 5.413), 787 ms |
| eb25cc72 | dependencia-faltante | sin | VERIFIED | 1 | 2m21s | 0.1620 | 33.6k/38.8k/18.2k | 20.7k/67.8k/296 | - | - |
| b715802d | dependencia-faltante | con | VERIFIED | 1 | 2m30s | 0.1651 | 34.1k/86.2k/17.7k | 16.0k/58.5k/346 | - | guia_agregada (4.112), 802 ms |
| 2eed7904 | require-en-esm | sin | VERIFIED | 1 | 2m23s | 0.0901 | 23.4k/38.8k/7.9k | - | 40.7k/172.1k/10.3k | - |
| ee5abc0d | require-en-esm | con | VERIFIED | 1 | 2m43s | 0.1517 | 34.3k/200.2k/12.6k | - | 37.9k/145.2k/7.2k | guia_agregada (6.086, 5.413), 848 ms |
| ac73b880 | dependencia-faltante | sin | VERIFIED | 1 | 1m08s | 0.0843 | 25.8k/58.4k/5.4k | 16.1k/85.8k/343 | - | - |
| 0e0a32fb | dependencia-faltante | con | VERIFIED | 1 | 2m59s | 0.2034 | 42.0k/96.5k/22.0k | 16.2k/58.5k/275 | - | guia_agregada (4.112), 978 ms |
| 4bcd1ea0 | require-en-esm | sin | VERIFIED | 1 | 2m34s | 0.1310 | 32.1k/78.7k/11.8k | - | 40.1k/171.9k/8.2k | - |
| f633bdf6 | require-en-esm | con | VERIFIED | 1 | 3m41s | 0.1613 | 38.2k/170.8k/13.6k | - | 52.8k/290.7k/17.3k | guia_agregada (6.086, 5.413), 815 ms |
