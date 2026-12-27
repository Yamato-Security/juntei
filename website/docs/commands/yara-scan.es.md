# Análisis YARA { #yara-scan }

Este comando analiza los archivos recopilados con el motor portátil escrito en Rust. Es compatible con Windows, macOS y Linux. Los archivos se leen como datos y nunca se ejecutan. Este comando es independiente del análisis automático de artefactos.

## Elegir reglas { #choose-rules }

Core es la opción predeterminada y prioriza precisión y rendimiento. Extended amplía la búsqueda. Full ofrece la mayor cobertura, pero puede generar más falsos positivos.

```bash
juntei yara-scan -d evidence/ -o yara-core/
juntei yara-scan -d evidence/ --ruleset extended -o yara-extended/
juntei yara-scan -d evidence/ --ruleset full -o yara-full/ -t jsonl
juntei yara-scan -d evidence/ --rules local-rules/ -o yara-offline/
```

`--rules <FILE_OR_DIRECTORY>`: Un archivo o directorio local de reglas UTF-8; no se descarga nada. Los directorios se recorren recursivamente. Las inclusiones permanecen en el directorio seleccionado y se expanden una vez, en orden de dependencia. Las reglas inválidas o no compatibles detienen la compilación en lugar de descartarse silenciosamente.

## Límites y alcance { #limits-and-scope }

Se admiten todos los archivos normales, incluidos los recuperados de cuarentena. Se omiten enlaces simbólicos y archivos especiales. No se descomprimen archivos ni imágenes de disco ni se analiza memoria en vivo. Use archivos extraídos estables y un directorio de salida nuevo fuera de las evidencias.

- `-T, --threads <N>`: Análisis paralelos; por defecto, número de CPU limitado a 8.
- `--timeout <SECONDS>`: Tiempo máximo de evaluación por archivo en segundos; predeterminado: 60.
- `--max-file-mib <MIB>`: Tamaño máximo opcional en MiB; sin límite por defecto. También se aplica a las MFT salvo que se anule. Los archivos que superen un límite explícito se registran como omitidos.
- `--rules-release YYYYMMDD`: Fecha de la versión Forge o latest por defecto. Se guardan las fuentes descargadas y sus hashes para reproducir el análisis.

## Resultados { #results }

- `YaraDetections.csv` / `YaraDetections.jsonl`: Coincidencias de regla y archivo, con rutas relativas, nombres de los equipos de origen, hashes, metadatos y un número limitado de desplazamientos de las coincidencias. No se exportan los bytes coincidentes.
- `YaraFiles.csv` / `YaraFiles.jsonl`: Cobertura por archivo, incluidas omisiones, errores de lectura, tiempos agotados y resultados parciales.
- `Summary.json`: Estado final, opciones, cantidades, versión del motor y hashes de las fuentes.
- `Rules.yar`: Reglas descargadas exactas o una instantánea de las reglas locales con inclusiones resueltas.
- `CompilationWarnings.txt` / `CompilationError.txt`: Advertencias de compilación o error si falla la compilación.

Códigos de salida: 0 indica finalización, 3 cobertura incompleta, 2 fallo de configuración/salida y 130 cancelación. Una coincidencia es una pista para la búsqueda, no una prueba de que el sistema esté comprometido; que no haya coincidencias no demuestra que el sistema sea seguro. Revise los títulos de las reglas y el contexto del artefacto. La cuarentena debe decodificarse antes de poder identificar su contenido.

## Coincidencias MFT y recuperación { #mft-recovery }

Las MFT se procesan una a una, sin límite de tamaño predeterminado, en dos pasadas: primero los bytes sin procesar se mapean en memoria y se analizan como cualquier archivo; después cada registro FILE se lee del archivo uno a uno y cada flujo DATA residente se analiza como un archivo independiente, sea cual sea el resultado de la primera pasada. Solo se recuperan los flujos que coinciden por sí mismos. El contenido no residente se cuenta, no se exporta, porque sus bytes no están en la MFT; los registros dañados se informan y dejan la cobertura incompleta.

`--max-file-mib <MIB>` → `--max-mft-mib <MIB>` · `--max-mft-recoveries <N>`

La recuperación se limita por defecto a 1000 flujos por ejecución. Se indican los límites, registros dañados y tiempos agotados. Los nombres guardados llevan una extensión de cuarentena; no se recrean los directorios de las evidencias.

`YaraMFTResults.csv` / `YaraMFTResults.jsonl` · `RecoveredMFT/` · `.quarantined`

## Más detalles { #further-details }

- [Motor: Boreal](https://github.com/vthib/boreal)
- [Paquetes de reglas: YARA Forge](https://github.com/YARAHQ/yara-forge)
- [Uso detallado y referencia de campos (inglés)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.md)
- [Uso detallado y referencia de campos (japonés)](https://github.com/Yamato-Security/juntei/blob/main/docs/yara-scan.ja.md)
