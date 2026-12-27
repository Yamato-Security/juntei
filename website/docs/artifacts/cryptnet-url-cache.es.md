# CryptnetUrlCache { #cryptneturlcache }

## Qué registra la caché { #what-the-cache-records }

CryptoAPI mantiene en disco una caché de lo que descarga por URL: listas de revocación de certificados (CRL),
respuestas OCSP, certificados de emisores y las listas de certificados de confianza de Windows Update. Cada cuenta
tiene su propia caché. `certutil -urlcache` usa la misma caché, por lo que un archivo que un atacante descargó con
`certutil -urlcache -f <URL> <file>` permanece en ella con la URL de la que procede, además de en la ruta donde se
guardó.

Cada entrada consta de dos archivos con el mismo nombre:

- **`MetaData\<name>`**: un encabezado de 116 bytes seguido de la URL y la ETag del servidor en UTF-16LE. El
  encabezado contiene la hora de la última sincronización, el tamaño del contenido y tres estructuras que Microsoft
  documenta en `wincrypt.h`: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (el tipo de objeto, un estado de captura previa y
  las horas this-update y next-update de una CRL o de una respuesta OCSP),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (cuándo se puede eliminar la entrada) y
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (la hora Last-Modified de HTTP, el max-age y la ETag).
- **`Content\<name>`**: los bytes descargados, sin modificar.

El nombre es el MD5 en mayúsculas de la URL en UTF-16LE. El nombre de una respuesta OCSP lleva delante un segundo
hash: `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Mejor conclusión:</span> un proceso que se ejecutaba con la cuenta de la caché
descargó la URL, o comprobó que su copia en caché seguía vigente, a la hora de la última sincronización. El archivo
Content es lo que devolvió el servidor. La caché no registra qué programa hizo la solicitud.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

La ruta `Packages` es la caché de un contenedor de aplicación, ya sea de una aplicación de Microsoft Store o de una
aplicación integrada. Recopile las dos subcarpetas de cada caché: los archivos MetaData por sí solos proporcionan las
URL y las horas, pero no el contenido descargado. La entrada de directorio y `auto-parse` encuentran todas las
carpetas `CryptnetUrlCache`, y una carpeta copiada con otro nombre se lee si tiene las subcarpetas `MetaData`
o `Content`. Kumade recopila de forma predeterminada la caché de `AppData\LocalLow` de todos los perfiles,
incluidas las de SYSTEM y las de las cuentas de servicio.

## Precauciones para el analista { #analyst-cautions }

- **La mayoría de las entradas son comprobaciones de certificados del propio Windows.** Las CRL, las respuestas OCSP,
  los certificados de emisores y los CAB de listas de confianza de `ctldl.windowsupdate.com` aparecen en todos los
  equipos. Fíjese primero en las descargas cuyo contenido no son datos de certificados. El resumen las enumera: todo
  salvo el contenido ASN.1 (DER), PEM o vacío y los CAB de los tipos de objeto de listas de confianza.
- **Solo se conserva la última sincronización.** Volver a descargar la misma URL sustituye la entrada, por lo que la
  hora de la última sincronización corresponde a la descarga o revalidación más reciente, no a la primera. Una cadena
  de consulta distinta es una URL distinta y, por tanto, otra entrada.
- **La cuenta identifica la caché, no la acción de un usuario.** `certutil` ejecutado por un usuario escribe en la
  caché de ese usuario. Ejecutado como SYSTEM, por ejemplo desde un servicio o una tarea programada, escribe en
  `systemprofile`. Los servicios que se ejecutan como LocalService o NetworkService escriben en la suya. Juntei
  indica la cuenta en `Profile` y el paquete de un contenedor de aplicación en `Package`.
- **Compruebe la recopilación antes de concluir que se borró un archivo.** La ausencia puede deberse a una recopilación incompleta, cuarentena o eliminación. `certutil -urlcache <URL> delete` elimina una entrada y `certutil -urlcache * delete` las elimina todas. Consulte `Problems`. Cuando varios nombres solo difieren en mayúsculas y minúsculas, Juntei empareja únicamente coincidencias exactas y únicas.
- **Las horas del servidor describen el archivo del servidor.** `LastModified`, la ETag, `ThisUpdate`,
  `NextUpdate` y `PublishTime` proceden del servidor o del objeto descargado. Pueden relacionar la misma carga útil
  alojada en otro sitio, pero no reflejan actividad en el equipo.
- **Las horas están en UTC.** Todas las horas son valores FILETIME en UTC.
- **Compruebe el nombre en la caché.** `NameMatchesURL` vale `false` si hay una discrepancia y queda vacío si no se puede verificar la URL. Una discrepancia por sí sola no explica cómo llegó allí el archivo. Consulte `Problems`.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen: las cachés y las entradas contadas
por cuenta, los tipos de objeto y de contenido, las descargas que no son datos de certificados y las entradas a las
que les falta el archivo Content. Añada `-C` para sobrescribir una salida existente. La salida nunca se escribe sobre
uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por entrada, caché por caché en el orden de las rutas y, dentro de cada una, por nombre de
archivo. Con `-f`, el archivo Content se lee de la carpeta `Content` situada junto a la carpeta MetaData. Los daños no
detienen la ejecución: un archivo MetaData demasiado corto para su encabezado, una URL o una ETag que sobrepasa el
final del archivo, o un encabezado con otra estructura conserva todo lo que se pudo leer, y `Problems` indica qué
estaba mal.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `LastSyncTime` | Cuándo descargó Windows la URL o comprobó su copia en caché por última vez (UTC, RFC 3339). Vacío para un archivo Content sin su archivo MetaData. |
| `URL` | La URL tal como se solicitó, con su cadena de consulta. |
| `Host` | El nombre de host o la dirección de la URL. |
| `Profile` | La cuenta de la caché: la carpeta bajo `Users` o `ServiceProfiles`, `SYSTEM` o `SYSTEM (SysWOW64)`. Vacío cuando la ruta no permite saberlo. |
| `Package` | El paquete del contenedor de aplicación, para una caché bajo `Packages\<package>\AC`. |
| `ObjectType` | `None` (sin información de captura previa, lo que no demuestra que se usara `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` o `PinRulesCab` (las listas de confianza de Windows Update), o `Unknown (n)`. |
| `ContentKind` | Lo que revelan los primeros bytes del archivo Content: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (una única estructura DER que ocupa todo el archivo), `Text`, `Data` o `Empty`. Vacío cuando no hay archivo Content. |
| `ContentSize` | Tamaño indicado en MetaData. Si falta, se usa el tamaño del archivo Content que se pudo leer. |
| `MD5`, `SHA1`, `SHA256` | Hashes del archivo Content. |
| `ETag` | La ETag del servidor tal como se envió, con sus comillas. |
| `LastModified` | El encabezado `Last-Modified` del servidor (UTC). |
| `MaxAge` | El `Cache-Control: max-age` del servidor, en segundos. |
| `ResponseType` | `HTTP`, o `None` cuando no se conservaron detalles de la respuesta HTTP. |
| `ResponseFlags` | `Validated` cuando la copia en caché se comprobó con el servidor, más cualquier otro indicador en hexadecimal. |
| `ThisUpdate`, `NextUpdate` | Las horas this-update y next-update de una CRL, una respuesta OCSP o una lista de confianza (UTC). |
| `PublishTime` | Hora prevista de publicación de la próxima actualización, si consta (UTC). |
| `PreFetchStatus` | La actualización en segundo plano que hace Windows de una CRL, una respuesta OCSP o una lista de confianza: `Pending`, `OCSP offline` (error 4304), `Unchanged` (error 4350), `Invalid content` (error 13) o `Error n`. |
| `ExpireTime` | Caducidad del objeto (UTC). La eliminación real depende de la política de caché. |
| `FlushExemptSeconds` | `Default` (el valor del Registro `CryptnetDefaultFlushExemptSeconds`, 28 días salvo que se haya cambiado), `Disabled` (nunca se elimina) o un número de segundos. |
| `ProxyID` | Parte del hash MD5 que Windows calcula a partir de los encabezados `Via`, ETag y `Last-Modified` de la respuesta, en hexadecimal. Vacío cuando es cero. |
| `NameMatchesURL` | Si el nombre del archivo (sin el `<hash>_` inicial, si lo hay) es el MD5 de la URL. |
| `SourceFile` | El archivo MetaData, relativo al directorio de entrada. |
| `ContentFile` | El archivo Content, relativo al directorio de entrada. |
| `Problems` | Un archivo que falta o está dañado, un tamaño o un nombre que no coincide, o texto que no es UTF-16 válido. No lo suprima. |

JSON y JSONL conservan los mismos campos: `ContentSize` y `MaxAge` son números, `NameMatchesURL` es un
booleano, `Problems` es una lista y los valores vacíos son `null`.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `NetworkActivity/CryptnetUrlCache.csv` (o `.json`/`.jsonl`)
y los añade a la línea de tiempo combinada de `-j`. `super-timeline` genera un evento por entrada a partir de su
`LastSyncTime`, `CryptnetUrlCache download or revalidation`, con la URL como ruta y la cuenta de la caché como
usuario. Las horas del servidor permanecen en los detalles.

## Estrategia de investigación { #investigation-strategy }

1. Lea la lista del resumen con las descargas que no son datos de certificados: ejecutables, scripts, archivos
   comprimidos y documentos obtenidos por URL.
2. Revise las entradas de direcciones IP o de hosts desconocidos, también para SYSTEM y las cuentas de servicio. Si `ObjectType` es `None`, contraste el contenido con los registros de procesos para identificar el programa.
3. Busque los hashes en fuentes de inteligencia de amenazas y en el disco: la copia guardada puede haberse renombrado
   o eliminado aunque la caché la siga conservando.
4. Compare las horas de la última sincronización con los eventos de creación de procesos (Security 4688 o Sysmon 1)
   de `certutil.exe` y con Prefetch, y revise las entradas a las que les falta el archivo Content.

## Versiones probadas { #tested-versions }

Ninguna colección pública contiene archivos de CryptnetUrlCache, por lo que las pruebas usan cachés sintéticas
escritas con la misma estructura que usa Windows: cachés de usuario, de contenedor de aplicación, de SYSTEM y de
NetworkService, descargas al estilo de `certutil`, CRL, respuestas OCSP, CAB de listas de confianza, una entrada sin
su archivo Content, un archivo Content sin su archivo MetaData y archivos MetaData dañados. El
CryptnetURLCacheParser de AbdulRhman Alfaifi lee en ellas las mismas URL, horas, tamaños, ETag y MD5. La estructura
también se cotejó con cachés reales que no son públicas.

## Más información { #further-details }

- [Redes](networks.md): perfiles e interfaces de red
- [Prefetch](prefetch.md): cuándo se ejecutó `certutil.exe`
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
