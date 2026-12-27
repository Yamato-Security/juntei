# Caché de miniaturas { #thumbnail-cache }

## Qué registra la caché de miniaturas { #what-the-thumbnail-cache-records }

El Explorador guarda las miniaturas que muestra de imágenes, vídeos, documentos, carpetas y otros archivos en una
caché dentro del perfil de cada usuario, para no tener que volver a generarlas. Los cuadros de diálogo Abrir y
Guardar como, y otros programas que piden miniaturas al shell, usan la misma caché. Cada miniatura se conserva como
la imagen que generó Windows (BMP, JPEG o PNG), bajo un ID de caché de 64 bits. Windows Search almacena ese mismo ID
para cada archivo que indiza (`System.ThumbnailCacheId`), lo que vincula una miniatura con la ruta de su archivo.

Una miniatura permanece en la caché después de que su archivo se elimine o se mueva, o de que se retire la unidad que
lo contenía, hasta que se vacía la caché (por ejemplo, con la opción *Vistas en miniatura* del Liberador de espacio
en disco) o Windows la vuelve a generar. Muestra el aspecto que tenía el archivo cuando se creó la miniatura.

| Windows | Versión del formato | Archivos de caché |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Los mismos que Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Los de Windows 8, más `_1600` y `_wide_alternate` |
| Windows 10 y 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

El número es el tamaño máximo de las miniaturas de ese archivo: su lado más largo mide como mucho esa cantidad de
píxeles. Microsoft no documenta qué contienen `sr`, `wide`, `exif`, `wide_alternate` y `custom_stream`. Todas las
versiones tienen además `thumbcache_idx.db`, un índice que da, para cada ID de caché, el desplazamiento de la entrada
en cada archivo de caché. El índice de Windows Vista guarda también la hora de la última modificación del archivo a
partir del cual se creó cada miniatura. Los archivos `iconcache_*.db` de la misma carpeta contienen iconos, no
miniaturas, y Juntei no los lee.

<span class="evidence-strength">Mejor conclusión:</span> un programa que se ejecutaba como el usuario, normalmente el
Explorador, pidió una miniatura de un archivo o una carpeta que en ese momento tenía este contenido. La caché no
registra cuándo ocurrió ni, en la mayoría de las entradas, dónde estaba el archivo: el índice de Windows Search puede
dar la ruta.

## Ubicaciones y recopilación { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Recopile la carpeta `Explorer` completa de cada perfil, también desde las instantáneas de volumen: una copia más
antigua puede contener miniaturas que los archivos actuales ya no tienen. Recopile con ella el índice de Windows
Search (`Windows.edb`, o `Windows.db` en Windows 11 22H2 y posteriores) para vincular las miniaturas con rutas. El
Explorador escribe en los archivos mientras el usuario tiene la sesión iniciada.

## Precauciones para el analista { #analyst-cautions }

- Las cachés no tienen horas. Solo el índice de Windows Vista tiene una, la hora de la última modificación del
  archivo de origen (`FileModified`), que no es ni cuándo se creó la miniatura ni cuándo se mostró. Los registros de
  `$MFT` y del Diario USN de los archivos de caché muestran cuándo cambiaron.
- Un ID de caché identifica un archivo, no una imagen: Windows da el mismo ID a todas las miniaturas de un archivo,
  una en cada tamaño. No es un hash de la imagen. Windows Search lo almacena para el archivo indizado, por lo que la
  miniatura de un archivo que nunca se indizó no se puede vincular con una ruta de esta forma.
- `Identifier` suele ser el ID de caché en hexadecimal en minúsculas, sin ceros a la izquierda. Para algunos
  elementos, Windows escribe otra cosa: una unidad (`C:\`), el identificador de clase de una carpeta del shell
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` es la Papelera de reciclaje) o la etiqueta del volumen, su número de
  serie y el número de referencia de archivo NTFS del archivo en hexadecimal, separados por `?`
  (`?180b1e67?1000000006353` es la entrada 0x6353 de la MFT con número de secuencia 1, en un volumen sin etiqueta cuyo
  número de serie es 180B-1E67). Yogesh Khatri descubrió que Windows 8 y posteriores también pueden escribir un nombre
  de archivo o una ruta UNC para archivos de unidades extraíbles y de recursos compartidos de red, y para algunos
  archivos eliminados. Estos identificadores son pistas incluso cuando Windows Search no tiene nada.
- `HeaderChecksum` y `DataChecksum` son las sumas de comprobación CRC-64 que escribió Windows. `invalid` significa
  que la entrada se dañó o se modificó después de que Windows la escribiera. Para datos de más de 1024 bytes, la suma
  de comprobación de Windows solo cubre los primeros 1024 bytes y 4 bytes de cada 400 a partir de ahí, por lo que
  `valid` no demuestra que ningún byte haya cambiado. `SHA256` cubre la imagen completa.
- `Width` y `Height` proceden de la propia imagen; desde Windows 8, `StoredWidth` y `StoredHeight` son lo que indica
  el encabezado de la entrada. Coinciden en todas las cachés escritas por Windows que se probaron.
- `InIndex` es `false` cuando el índice no apunta a la entrada: por ejemplo, una copia más antigua de una miniatura
  que quedó en el archivo, o un índice copiado en un momento distinto que el archivo de caché. Una fila sin `Cache`
  es una entrada del índice cuyas entradas de caché no se leyeron: los archivos de caché no se recopilaron o ya no
  contienen la miniatura.
- Las entradas recuperadas mediante carving (`Carved` es `true`) se encontraron en el espacio libre de un archivo de
  caché o después de una zona dañada: son miniaturas que Windows ya no usa. Ninguna de las cachés escritas por
  Windows que se probaron tenía alguna.
- Windows 8.1 y posteriores escriben valores de `IndexFlags` que a menudo contienen el tamaño de la imagen de origen
  (`0x0000000000384258` para una imagen de 900 × 600), pero no de forma fiable. Juntei los muestra tal como están
  escritos.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: los archivos de caché y los índices
leídos, las entradas con datos de imagen y las recuperadas mediante carving, las entradas del índice sin entrada de
caché, las entradas cuya suma de comprobación no coincide y las entradas por usuario. La salida nunca se escribe sobre
uno de los archivos de entrada, ni siquiera con `-C`.

Con `-d`, Juntei lee los archivos llamados `thumbcache_*.db`, carpeta por carpeta, y asocia los archivos de caché de
cada carpeta con su `thumbcache_idx.db`. Un archivo que tiene nombre de caché de miniaturas pero no lo es se cuenta en
el resumen y se omite. Con `-f`, Juntei lee el archivo sea cual sea su nombre, y un archivo de caché se lee con el
`thumbcache_idx.db` que está junto a él, si lo hay.

Los daños no detienen la ejecución. Juntei recorre las entradas desde la primera; donde no puede seguir una entrada,
busca en el resto del archivo entradas cuya suma de comprobación del encabezado coincida, y busca en el espacio libre
de la misma forma. Una entrada truncada, que declara más bytes de los que tiene el archivo o cuyo identificador o
imagen se extiende más allá del final de la entrada conserva lo que se pudo leer, y `Problems` indica qué estaba mal. No se leen
los archivos de caché de más de 4 GiB, los índices de más de 64 MiB ni las cachés de las versiones preliminares de
Windows 8 (versiones 26 y 28).

### Imágenes { #images }

`--extract` crea una carpeta para cada archivo de caché que tiene datos de imagen, `<DIR>/<user>/<cache file>/`, o
`<DIR>/<cache file>/` cuando la ruta no nombra ningún usuario. Cuando dos archivos de caché compartirían la misma
carpeta, como un archivo de caché y su copia procedente de una instantánea de volumen, la segunda carpeta se numera
(`thumbcache_256.db_2`). Cada imagen se guarda tal como la almacenó Windows, con el nombre de su archivo de caché y
su `EntryIndex`: `thumbcache_256.db_0007.jpg`, con `.bmp`, `.jpg` o `.png` según su tipo, o `.bin` cuando los datos
no son una imagen que Juntei reconozca. Las entradas sin datos no guardan nada. Una imagen que ya existe no se
sustituye sin `-C`, y el campo `Problems` de su entrada lo indica. Los archivos de caché en sí nunca se sustituyen,
ni siquiera con `-C`.

## Campos de salida { #output-fields }

| Campo | Significado |
|---|---|
| `SourceFile` | El archivo de caché, o `thumbcache_idx.db` para una entrada del índice sin entrada de caché, relativo al directorio de entrada (su nombre con `-f`). |
| `User` | El usuario en cuya carpeta de perfil está el archivo, según su ruta. |
| `Cache` | La caché en la que está la entrada, según el encabezado de su archivo: de `16` a `2560`, `sr`, `wide`, `exif`, `wide_alternate` o `custom_stream` (`type 14` para un tipo que la versión no nombra). Vacío para una entrada del índice. |
| `EntryIndex` | El número de la entrada en el archivo, contando desde 0 en el orden del archivo, como en el nombre de su imagen. |
| `CacheID` | El ID de caché, 16 dígitos hexadecimales. Consulte [Vincular una miniatura con su archivo](#link-a-thumbnail-to-its-file). |
| `Identifier` | La cadena de identificador de la entrada. Consulte las precauciones anteriores. |
| `ImageType` | `BMP`, `JPEG` o `PNG`, según la firma de los datos, o `unknown`. Vacío cuando la entrada no tiene datos. |
| `Width`, `Height` | El tamaño de la imagen en píxeles, según su encabezado. |
| `DataSize` | El tamaño de los datos de imagen en bytes, según el encabezado de la entrada. 0 para una entrada sin miniatura. |
| `SHA256` | El SHA-256 de los datos de imagen. |
| `ImageFile` | Con `--extract`: la imagen guardada. |
| `FileModified` | Windows Vista: la hora de la última modificación del archivo a partir del cual se creó la miniatura, según el índice (UTC). |
| `InIndex` | `true` cuando el índice apunta a esta entrada, `false` cuando no, y vacío cuando no se leyó junto al archivo de caché ningún índice de la misma versión. |
| `IndexCaches` | Las cachés que el índice nombra para el ID de caché, unidas con `; `. |
| `IndexFlags` | Los indicadores de la entrada del índice correspondiente al ID de caché, en hexadecimal tal como están escritos. |
| `HeaderChecksum`, `DataChecksum` | `valid` o `invalid`: si coinciden las sumas de comprobación CRC-64 de la entrada. `DataChecksum` está vacío cuando no se pudieron leer los datos. |
| `Extension` | Windows Vista: la extensión de archivo que conserva la entrada. |
| `StoredWidth`, `StoredHeight` | Windows 8 y posteriores: el tamaño de la miniatura en el encabezado de la entrada. |
| `FormatVersion`, `WrittenBy` | La versión del formato y las versiones de Windows que la escriben: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` o `Windows 10 or 11`. |
| `Offset` | Dónde empieza la entrada en el archivo de caché, o la entrada del índice en el índice. |
| `Carved` | `true` para una entrada encontrada en el espacio libre o después de una zona dañada. |
| `Problems` | Daños: una entrada truncada, un identificador o una imagen que se extiende más allá de su entrada, tamaños que la entrada no puede tener, una imagen que no se pudo guardar, una entrada del índice que apunta a un desplazamiento donde el archivo de caché no tiene ninguna entrada con su ID de caché. No lo suprima. |

JSON y JSONL tienen los mismos campos, con los números y los booleanos tipados, `null` para los valores que una
entrada no tiene, e `IndexCaches` y `Problems` como listas. Los daños que no afectan a ninguna entrada concreta, como
datos posteriores a la última entrada o un índice cuyo encabezado cuenta más entradas de las que contiene, se
notifican en los mensajes de la ejecución.

## Vincular una miniatura con su archivo { #link-a-thumbnail-to-its-file }

El índice de Windows Search conserva `System_ThumbnailCacheId` entre las propiedades de cada elemento: en
`OtherProperties` de la salida CSV y en `Properties` en JSON y JSONL. Tanto `parse-ese windows-search`
(`Windows.edb`) como `parse-sqlite windows-search` (`Windows.db` de Windows 11 22H2 y posteriores) lo muestran como
número decimal; escrito en hexadecimal con 16 dígitos, es el `CacheID`. Este script imprime la ruta de cada elemento
indizado que tiene una miniatura, con la caché que la contiene:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Una miniatura cuyo ID de caché no está en el índice todavía se puede relacionar con su archivo mediante una copia más
antigua del índice procedente de una instantánea de volumen, por su `Identifier` o a simple vista.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda las entradas como `FileExistence/Thumbcache.csv` (o `.json`/`.jsonl`) y las añade a la línea de
tiempo combinada de `-j`. No guarda las imágenes: para obtenerlas, ejecute `parse-file thumbcache --extract` sobre
las carpetas recopiladas. Desde imágenes de disco se copian los archivos de caché y los índices. Con `-Z`, las horas
`FileModified` de Windows Vista se muestran con su desfase.

`super-timeline` genera un evento por cada hora `FileModified` de Windows Vista, `Thumbnail source file last
modified (Windows Vista thumbnail index)`, con el ID de caché, la caché y los detalles de la imagen. Cada caché que
contiene la miniatura da una fila y, por tanto, un evento con la misma hora. Las cachés de Windows 7 y posteriores no
tienen horas, por lo que `super-timeline` no genera eventos a partir de ellas.

## Estrategia de investigación { #investigation-strategy }

1. Guarde las imágenes con `--extract` y revíselas: las fotos, los documentos, las vistas previas de carpetas y los
   fotogramas de vídeo pueden mostrar contenido que se eliminó después.
2. Vincule los ID de caché con rutas mediante el índice de Windows Search, como se describe arriba. Revise el
   `Identifier` de las entradas que no se vinculan: las unidades, los volúmenes, los medios extraíbles y las rutas de
   red apuntan a archivos situados fuera de los discos del propio equipo.
3. Compare los valores de `SHA256` entre usuarios, entre equipos y con imágenes encontradas en otros lugares: una
   miniatura idéntica en dos perfiles sugiere que ambos usuarios vieron la misma imagen.
4. Use las horas de `$MFT` y los registros del Diario USN de los archivos de caché, y sus copias en instantáneas de
   volumen, para acotar cuándo se escribieron las miniaturas.

## Versiones probadas { #tested-versions }

Las pruebas usan las cachés públicas de Windows 11 del DFIR Artifact Museum y la base de datos de Windows Search del
mismo equipo (7 vínculos por ID de caché); cachés que Windows 11 versión 26H2 (compilación 26300) escribió en una VM
de laboratorio para imágenes creadas para las pruebas, cuyos ID de caché notificó Windows mediante su API de
miniaturas y la propiedad de Windows Search; y cachés sintéticas de todas las versiones del formato, con archivos
dañados. También se leyeron y compararon las cachés de prueba de dissect.thumbcache de fox-it de Windows Vista, 7,
8.1, 10 y 11, las cachés de Windows 7 de los especímenes de Greendale y las cachés de Windows 10 del museo, pero no
forman parte de las pruebas. No había disponible ninguna caché escrita por Windows 8 (versión 30): esa versión sigue
la estructura publicada. Consulte [Validación de analizadores](../resources/validation.md#thumbnail-caches).

## Más información { #further-details }

- [Índice de Windows Search](windows-search.md): las rutas de los archivos a los que pertenecen las miniaturas
- [Papelera de reciclaje](recycle-bin.md), [$MFT](mft.md) y [Diario USN](usn-journal.md): si esos archivos siguen
  ahí
- [libwtcdb: formato de la base de datos de la caché de miniaturas del Explorador de Windows](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Artifact Exchange de Velociraptor: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
