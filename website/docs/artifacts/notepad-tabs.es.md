# Pestañas del Bloc de notas { #notepad-tabs }

## Qué registran los archivos { #what-the-files-record }

El Bloc de notas de Windows 11, la aplicación de Microsoft Store, se abre con las pestañas que tenía la última vez
que se cerró, incluido el texto sin guardar. Conserva esa sesión en dos carpetas de su carpeta de paquete:

- **`TabState`**: un archivo `<GUID>.bin` por pestaña. Una pestaña abierta desde un archivo contiene la ruta del
  archivo, su tamaño y su hora de última escritura tal como el Bloc de notas los leyó o guardó, su codificación y sus
  finales de línea. Toda pestaña contiene la selección, la configuración (ajuste de línea, lectura de derecha a
  izquierda, caracteres de control Unicode y, en las versiones compatibles con Markdown, el formato) y el texto.
  Mientras el Bloc de notas se ejecuta, cada cambio se añade después del texto como un fragmento de edición: dónde
  empieza, cuántos caracteres se eliminaron y los caracteres escritos o pegados. Al cerrarse, el Bloc de notas escribe
  el texto modificado sobre el anterior y descarta los fragmentos. Junto a un archivo de pestaña, el Bloc de notas
  puede guardar dos pequeños archivos de estado (`<GUID>.0.bin` y `<GUID>.1.bin`) con una selección y una
  configuración más recientes para esa pestaña.
- **`WindowState`**: dos copias por ventana, `<GUID>.0.bin` y `<GUID>.1.bin`. Cada una enumera las pestañas de la
  ventana en orden por sus identificadores, la pestaña activa y la posición y el tamaño de la ventana. El Bloc de notas
  escribe las copias por turnos, así que la más antigua va un cambio por detrás y aún puede incluir una pestaña que se
  acaba de cerrar.

El Bloc de notas no conserva el texto sin guardar en ningún otro lugar: una nota escrita en una pestaña sin título, o
los cambios en un archivo que nunca se guardaron, solo están en estos archivos. Cada parte de los archivos termina con
una suma de comprobación CRC32.

<span class="evidence-strength">Mejor conclusión:</span> cuando el Bloc de notas escribió su sesión por última vez,
el Bloc de notas de este usuario tenía abiertas estas pestañas con este texto, y estos archivos estaban abiertos en él.
Los archivos no indican cuándo se abrió una pestaña ni cuándo se escribió el texto.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Recopile las dos carpetas de todos los perfiles. La entrada de directorio y `auto-parse` leen todos los archivos con
nombre de GUID (`<GUID>.bin`, `<GUID>.0.bin` y `<GUID>.1.bin`) de una carpeta llamada `TabState` o `WindowState`, y
leen juntas las dos carpetas que están bajo la misma carpeta `LocalState`. El usuario es la carpeta de perfil en la que
se encuentra la carpeta del paquete.

Cuando se cierra una pestaña, el Bloc de notas elimina sus archivos, después de preguntar si se debe guardar el texto
sin guardar. El archivo de una pestaña cerrada puede quedar como archivo eliminado en la `$MFT`, el Diario USN o el
espacio no asignado, y la copia de WindowState más antigua aún puede nombrar la pestaña. La configuración del Bloc de
notas está en el archivo `Settings\settings.dat` del paquete, que este comando no lee. El Bloc de notas clásico de
Windows 10 y versiones anteriores no guarda ninguna sesión, y otros editores como Notepad++ guardan la suya en otro
lugar.

## Precauciones para el analista { #analyst-cautions }

- **Solo la última sesión.** El texto que se guardó, se descartó o se cerró ya no está en estos archivos, ni tampoco
  las ediciones que el Bloc de notas incorporó al texto la última vez que se cerró. En las pruebas, los fragmentos de
  edición solo estaban en los archivos mientras el Bloc de notas se ejecutaba, así que los archivos recopilados de un
  equipo en funcionamiento pueden tenerlos. Juntei los reproduce, de modo que `Text` es lo que mostraba la pestaña.
- **La pestaña de un archivo guardado sin cambios no contiene texto.** Las versiones recientes del Bloc de notas no
  guardan texto, tamaño ni hora para esa pestaña: el texto está en el archivo. Las versiones de 2024
  guardaban el texto y también un SHA-256 del archivo. En una pestaña con cambios sin guardar, `Text` contiene los
  cambios, y el archivo en disco puede ser distinto.
- **`FileModified` es la hora del archivo, no la del usuario.** Es la hora de última escritura del archivo cuando el
  Bloc de notas lo leyó o lo guardó por última vez, con precisión de 100 nanosegundos; el Bloc de notas la conserva
  para detectar cuándo cambia el archivo en el disco. Las versiones recientes solo la conservan mientras la pestaña
  tiene cambios sin guardar. Si la hora de última escritura del archivo en la `$MFT` es distinta, el archivo cambió
  después de que el Bloc de notas lo leyera.
- **El texto eliminado es una reconstrucción.** `DeletedText` enumera en orden los caracteres que quitaron los
  fragmentos de edición: una serie de pulsaciones de Retroceso o Supr es una entrada, y el texto seleccionado y
  sobrescrito al escribir es otra. Incluye cada error de escritura y solo abarca las ediciones desde la última vez que
  se cerró el Bloc de notas. Las pestañas de Markdown no tienen fragmentos de edición: el Bloc de notas vuelve a
  escribir todo su texto.
- **Saltos de línea y posiciones.** El Bloc de notas guarda los saltos de línea como CR dentro de la pestaña; Juntei
  los muestra como LF. Los finales de línea propios del archivo están en `LineEndings`. Las selecciones cuentan
  unidades de código UTF-16, y un salto de línea cuenta como una. En las pruebas, `LineEndings` fue CRLF para un archivo
  cuyos saltos de línea eran solo CR.
- **La ventana puede ir un cambio por detrás.** La copia actual de WindowState es la más reciente que está completa y
  supera su comprobación CRC32. Una pestaña que ninguna ventana incluye no tiene posición; compruebe si se recopilaron
  todos los archivos de WindowState.
- **Ante daños se conserva lo que se puede leer.** Un archivo de pestaña truncado o que no supera una comprobación
  CRC32 conserva los valores leídos antes del daño, y `Problems` indica qué está mal. Un fragmento de edición dañado se
  aplica tal como se leyó. Contraste ese texto con otras fuentes.
- **El usuario procede de la carpeta.** Una copia fuera de la carpeta de paquete de un perfil no tiene usuario.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: las carpetas del Bloc de notas por
usuario, las pestañas por tipo y estado, los archivos de WindowState y cada pestaña con texto sin guardar, con el
comienzo de su texto y su número de ediciones sin guardar. Añada `-C` para sobrescribir una salida existente. La salida
nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Con `-f`, Juntei también lee los archivos de la misma pestaña (o la otra copia de la misma ventana) en la misma carpeta:
un archivo de pestaña trae consigo sus archivos de estado, y un archivo de estado, su archivo de pestaña. Un archivo con
otro nombre, como una copia exportada, se reconoce por su contenido. Los archivos de más de 128 MiB no se leen. Los
daños no detienen la ejecución: un archivo que no es del Bloc de notas, o que está vacío, figura como no leído, y todo
lo demás conserva lo que se pudo leer.

## Campos de salida { #output-fields }

Cada archivo de pestaña (o archivo de estado sin archivo de pestaña) es una fila `Tab`, y cada copia de WindowState es
una fila `Window`. Las filas Tab siguen el orden de pestañas de su ventana; las filas Window van después, empezando por
la copia actual.

| Campo | Interpretación |
|---|---|
| `RecordType` | `Tab` o `Window`. |
| `User`, `UserSource` | El perfil en el que están las carpetas, y `ProfilePath`. Vacío para una copia fuera de un perfil. |
| `TabID` | El GUID de la pestaña, tomado del nombre de su archivo. |
| `TabType` | `File` (abierta desde un archivo o guardada en un archivo) o `Untitled`. Vacío para un archivo de estado sin archivo de pestaña. |
| `TabStatus` | `Saved` (una pestaña de archivo sin cambios sin guardar), `Modified` (una pestaña de archivo con cambios sin guardar), `Unsaved` (una pestaña sin título con texto) o `Empty` (una pestaña sin título sin texto). Vacío cuando el archivo está cortado antes del indicador de cambios sin guardar del Bloc de notas. |
| `FilePath` | El archivo de una pestaña `File`, tal como lo escribió el Bloc de notas. |
| `FileModified` | La hora de última escritura del archivo en UTC cuando el Bloc de notas lo leyó o lo guardó. Consulte las precauciones anteriores. |
| `SavedFileSize` | El tamaño del archivo en bytes cuando el Bloc de notas lo leyó o lo guardó. Vacío cuando el Bloc de notas no guardó tamaño ni hora. |
| `FileSHA256` | El SHA-256 del archivo, en las versiones de 2024; las versiones recientes no guardan ninguno. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` o `UTF-8`. |
| `LineEndings` | `CRLF`, `CR` o `LF`, tal como el Bloc de notas los registró para el archivo. |
| `Text` | El texto de la pestaña con las ediciones sin guardar reproducidas y los saltos de línea como LF. Vacío para una pestaña de archivo guardado que no contiene texto. |
| `UnsavedChunks` | El número de fragmentos de edición después del texto: las ediciones desde la última vez que se cerró el Bloc de notas. |
| `DeletedText` | El texto que quitaron los fragmentos de edición, una entrada por cada serie de eliminaciones, hasta 65 536 caracteres. |
| `SelectionStart`, `SelectionEnd` | La selección o la posición del cursor, en unidades de código UTF-16. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | La configuración de la pestaña para el ajuste de línea, la lectura de derecha a izquierda y los caracteres de control Unicode. |
| `Formatting` | `Unformatted`, `Markdown` o `Markdown syntax`, en las versiones compatibles con Markdown. |
| `Options` | Los bytes de opciones que siguen a la configuración, en hexadecimal, tal como se almacenan. |
| `WindowID` | El GUID de la ventana: en una fila Tab, la ventana cuya copia actual incluye la pestaña. |
| `TabPosition`, `IsActiveTab` | El lugar de la pestaña en esa ventana, empezando por 1, y si era la pestaña activa. |
| `TabCount`, `TabOrder` | En una fila Window: cuántas pestañas incluye y sus identificadores en orden. |
| `ActiveTabID`, `ActiveTabPosition` | La pestaña activa y su lugar, empezando por 1. |
| `MissingTabFiles` | Pestañas que la ventana incluye sin un archivo de pestaña en la carpeta `TabState` leída con ella, como una pestaña cerrada después de escribirse la copia más antigua. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | La posición y el tamaño de la ventana en píxeles, tal como se almacenan. Una ventana maximizada puede empezar en valores negativos como -8. |
| `Sequence` | El número de secuencia del archivo de estado o de la copia de WindowState: el más alto es el más reciente. |
| `IsCurrent` | Si esta copia de WindowState es la que se usa para colocar las pestañas. |
| `SlackBytes` | Bytes después de la suma de comprobación de una copia de WindowState. El Bloc de notas no reduce los archivos, por lo que pueden contener partes de listas de pestañas anteriores; Juntei los cuenta, pero no los decodifica. |
| `SourceFile` | El archivo de pestaña, el archivo de estado o la copia de WindowState, relativo al directorio de entrada. |
| `StateFile` | El archivo de estado cuya selección y configuración se muestran. Vacío cuando proceden del archivo de pestaña. |
| `Problems` | Comprobaciones CRC32 fallidas, archivos y fragmentos de edición truncados, valores fuera de rango, archivos de estado que pertenecen a otra versión del archivo de pestaña y pestañas que una ventana incluye pero que no tienen archivo. No lo suprima. |

JSON y JSONL conservan los mismos campos: los recuentos, las posiciones y los valores de ventana son números, la
configuración es `true` o `false`, `DeletedText`, `TabOrder`, `MissingTabFiles` y `Problems` son listas y los valores
vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `FileAndFolderOpening/NotepadTabs.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. `super-timeline` genera un evento a partir del `FileModified` de cada pestaña,
etiquetado como `Notepad tab stored file modification`, con `FilePath` como ruta y el usuario. Las horas en que se
escribieron los propios archivos de pestaña proceden de la `$MFT` ([`parse-ntfs mft`](mft.md)), no de este comando.

## Estrategia de investigación { #investigation-strategy }

1. Lea el resumen: las pestañas con texto sin guardar y el comienzo de cada una aparecen agrupadas por usuario.
2. Lea el `Text` de las pestañas `Unsaved` y `Modified` y, después, `DeletedText` para ver lo que se quitó desde la
   última vez que se cerró el Bloc de notas.
3. Use `FilePath` como lista de los archivos que el usuario tenía abiertos en el Bloc de notas y compárela con
   [Jump Lists](jump-lists.md), [Accesos directos LNK](lnk.md), [RecentDocs](recentdocs.md) y la `$MFT`. Compare
   `FileModified` con las horas propias del archivo.
4. Examine la copia de WindowState más antigua y `MissingTabFiles` en busca de una pestaña cerrada recientemente, y la
   `$MFT` y el Diario USN en busca de archivos `TabState` eliminados y de las horas en que el Bloc de notas escribió
   los archivos.

## Versiones probadas { #tested-versions }

Las pruebas usan archivos que el Bloc de notas 11.2609 escribió en Windows 11 (compilación 26300) en una VM de
laboratorio: pestañas de archivo en todas las codificaciones con finales de línea CRLF y LF, guardadas y modificadas sin
guardar, una pestaña sin título con ediciones de Retroceso y Supr y una línea en japonés, una pestaña cerrada sin
guardar, una pestaña de Markdown y una segunda ventana, copiados mientras el Bloc de notas se ejecutaba y después de
cerrarse. Los archivos de prueba públicos cubren el Bloc de notas 11.2504 (Notepad-State-Library de ogmini), versiones
de 2024 con texto árabe de derecha a izquierda y la compilación 26200 con Markdown (notepad_parser de AbdulRhman
Alfaifi). Archivos sintéticos y dañados cubren el resto. Un lector independiente en Python y notepad_parser dan los
mismos valores. Consulte [Validación](../resources/validation.md#notepad-tabs).

## Más información { #further-details }

- [Notepad-State-Library de ogmini](https://github.com/ogmini/Notepad-State-Library) y
  [sus entradas de blog sobre el Bloc de notas de Windows](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  y [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) y [Accesos directos LNK](lnk.md): otros rastros de los archivos que abrió un usuario
- [$MFT](mft.md): las horas propias de los archivos de pestaña y los archivos de pestaña eliminados
