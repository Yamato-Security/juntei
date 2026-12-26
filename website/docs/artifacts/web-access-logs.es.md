# Registros de acceso web { #web-access-logs }

## Qué recogen los registros { #what-the-logs-record }

Apache httpd, Nginx y Apache Tomcat escriben una línea por solicitud en sus registros de acceso. En Windows se instalan
con XAMPP o WampServer, a partir de las compilaciones de Apache Lounge y nginx.org o como parte de aplicaciones Java
que incluyen Tomcat. La mayoría de las instalaciones mantienen los formatos predeterminados, que son variantes del
Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` en Apache y Tomcat): la dirección del cliente, el ident (casi siempre `-`), el usuario de la
  autenticación HTTP, la hora con el desfase UTC del servidor, la línea de solicitud, el estado y el tamaño del cuerpo
  de la respuesta.
- **Combined** (`combined` en los tres servidores): lo mismo y, a continuación, los encabezados `Referer` y
  `User-Agent` entre comillas.
- **Host virtual**: `vhost_common` de Apache y `vhost_combined` de Debian anteponen el nombre del sitio, o
  `name:port`.
- **Campos adicionales**: todo lo que un formato personalizado añade después de estos campos. Por ejemplo, el tiempo
  de procesamiento, los recuentos de bytes de mod_logio y la dirección reenviada (`"$http_x_forwarded_for"`) que añade
  el formato `main` del `nginx.conf` de Nginx para Windows.

<span class="evidence-strength">Mejor conclusión:</span> un cliente con la dirección registrada envió al servidor la
línea de solicitud registrada a la hora registrada, y el servidor respondió con el estado y el tamaño registrados. El
registro no muestra el cuerpo de la solicitud ni lo que la aplicación hizo con ella.

## Ubicación y recopilación { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Los administradores suelen mover los registros a otra unidad o darles el nombre del sitio, por lo que Juntei reconoce
los registros de acceso por su contenido. La entrada de directorio y `auto-parse` leen los primeros 16 KiB de cada
archivo cuyo nombre parece el de un registro: un archivo `.log` y sus copias rotadas (`access.log.1`,
`access.log.2.gz`), o un archivo con `access` en el nombre que no tiene extensión, tiene la extensión `.txt` o lleva un
número o una fecha de rotación (`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`). El
archivo se lee cuando al menos una de sus primeras 16 líneas es una línea de registro de acceso y no menos de la mitad
lo son, de modo que los registros de errores, los registros de IIS y los demás archivos `.log` quedan fuera. Las copias
comprimidas con gzip se leen del mismo modo. Utilice `-f` para un registro con cualquier otro nombre.

El servidor se toma del nombre del archivo (`nginx_access.log`, `tomcat_access.log`,
`<prefix>_access_log.<date>.txt` de Tomcat) o de la más cercana de las cuatro carpetas superiores que nombre uno
(`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`,
`/var/log/httpd`). Un registro con otro nombre en otra carpeta también se lee, con `Server` vacío.

Recopile toda la carpeta `logs`, incluidas las copias rotadas y comprimidas. El staging de imágenes de disco copia los
archivos con `access` en el nombre desde las carpetas de los servidores, y cualquier otro archivo con uno de los
nombres anteriores cuyo comienzo sea un registro de acceso.

Juntei también comprueba archivos rotados con fecha como `access.log-20261226.gz`. Si la primera solicitud ocupa toda la muestra, comprueba el inicio y valida el registro completo durante el análisis.

## Precauciones para el analista { #analyst-cautions }

- **La dirección del cliente es la de la conexión.** Detrás de un proxy inverso o un equilibrador de carga es la del
  proxy, salvo que el servidor se haya configurado para registrar la dirección reenviada (mod_remoteip, el módulo
  realip de Nginx o `RemoteIpValve` de Tomcat). Una dirección reenviada procede de un encabezado que cualquier cliente
  puede enviar.
- **Las horas son de la solicitud, no de la escritura.** Apache y Tomcat registran la hora a la que llegó la
  solicitud; Nginx, la hora a la que terminó. Cada línea se escribe cuando termina la solicitud, así que la línea de una
  solicitud lenta, con una hora anterior, puede aparecer después de las de solicitudes posteriores. Ordene por
  `Timestamp`, no por línea, cuando reconstruya una secuencia.
- **El nombre de usuario es el que envió el cliente.** `User` es el usuario de la autenticación HTTP. Con un estado
  `401` es el nombre que probó el cliente, no una cuenta verificada.
- **El registro no tiene cuerpos de solicitud.** De un POST a una web shell solo se ven la ruta y la consulta. Busque
  los propios archivos y la creación de procesos por parte de la cuenta del servidor.
- **El estado y el tamaño describen la respuesta.** Un `404` o un `400` significa que el ataque no llegó a ninguna
  página, no que no ocurriera nada. `BytesSent` es el tamaño del cuerpo en `common` y `combined` (`-` si no hay
  cuerpo), y el tamaño con los encabezados cuando el formato registra `%O`.
- **Las secuencias de escape se decodifican.** Los servidores escriben las comillas, las barras invertidas y los bytes
  que no son ASCII imprimible como secuencias de escape: Apache `\"`, `\\` y `\xhh`, Nginx `\xHH` (`\x22` para una
  comilla), Tomcat `\"`, `\\` y `\uXXXX`. Juntei las decodifica: los bytes escapados que forman UTF-8 se convierten en
  caracteres, y los caracteres de control y los bytes que no son UTF-8 se escriben como `\xhh`. Por eso, `\x41` en un
  valor puede ser texto que envió el cliente o un byte decodificado. `Raw` conserva la línea tal como se registró.
- **Las líneas de solicitud binarias no son HTTP.** Una línea de solicitud como `\x16\x03\x01...` es un protocolo de
  enlace TLS enviado a un puerto HTTP sin cifrar: un escáner o un cliente mal configurado.
- **El nombre del servidor procede de los nombres de archivos y carpetas.** Decide qué reglas Sigma específicas de un
  servidor se aplican. Compruebe `Server` en los registros que se hayan renombrado o movido.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei escribe `WebAccessLogs-Requests` y, con `--sigma` o `--sigma-rules`, `WebAccessLogs-SigmaAlerts` en el directorio de
salida, en CSV de forma predeterminada o en JSON o JSONL con `-t`. Añada `-C` para reemplazar tablas existentes. La
salida nunca se escribe sobre un archivo de entrada, ni siquiera con `-C`. El resumen cuenta los registros por
servidor, las solicitudes, las líneas que no son líneas de registro de acceso y, si hay análisis Sigma, las reglas y
sus coincidencias.

Cada línea se convierte en una fila, archivo por archivo en el orden de las rutas y línea por línea. Las primeras 64
líneas de un archivo deciden si sus líneas empiezan por un host virtual cuando una línea por sí sola no permite
saberlo, por ejemplo cuando tanto el sitio como el cliente son nombres de host. Una línea que no es una línea de
registro de acceso conserva su fila con la hora vacía, `Raw` y el motivo en `Problems`. Las líneas que se leen con
algún problema, como una solicitud con comillas que el servidor no escapó o un agente de usuario sin la comilla de
cierre, conservan lo que se leyó e indican qué estaba mal. Las líneas de más de 1 MiB se notifican, pero no se leen.
Un archivo gzip dañado conserva las líneas anteriores al daño, y la ejecución termina con un error.

## Reglas Sigma { #sigma-rules }

`--sigma` analiza cada solicitud con las [reglas de servidor web](https://github.com/Yamato-Security/iis-sigma-rules)
incluidas que no son exclusivas de IIS: las reglas sin `service`, o cuyo servicio es `apache`, `nginx` o `tomcat`
para un registro de ese servidor. Se aplican 21 de las reglas incluidas (20 de detección y una de correlación): las
reglas genéricas de servidor web de SigmaHQ (inyección SQL, scripts entre sitios, inyección de plantillas, recorrido de
directorios, cargas útiles de Java y JNDI, cadenas de web shells y de ReGeorg, rutas de Windows, enumeración de código
fuente y de nombres cortos, agentes de usuario de herramientas de reconocimiento y el punto de conexión de F5
iControl) y las reglas de rutas NemesIIS e IIS2Bleed de la comunidad. Las reglas del servicio IIS, como las de Yamato
Security para recorrido de directorios, navegación forzada y adivinación de contraseñas en IIS, quedan fuera. Tres
reglas leen `sc-win32-status`, que los registros de acceso no tienen, así que aquí nunca coinciden y la correlación de
IIS2Bleed basada en una de ellas nunca se activa.

Cada solicitud se evalúa con los nombres de campo de IIS W3C que usan las reglas: `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` y `sc-bytes`. Las líneas con host virtual
añaden `s-sitename` y `s-port`; las líneas combined añaden `cs(Referer)` y `cs(User-Agent)`. Un `-` registrado es un
valor nulo; un campo que el formato no tiene se trata como ausente. Se añaden las vistas decodificadas del URI de `parse-file iis`,
de modo que las reglas ven los mismos valores para la misma solicitud en cualquiera de los dos registros.
`--sigma-rules` añade sus propias reglas y correlaciones; las reglas para otro servidor no se aplican, y las reglas
exclusivas de IIS producen un error. Las correlaciones agrupan las solicitudes por equipo, servidor, host virtual y
puerto, o por carpeta de registros cuando no hay host virtual.

`--rule-notices` muestra los créditos y los textos de licencia de las reglas incluidas, como en
`parse-file iis`.

En `auto-parse`, ambos analizadores comparten la ruta de las reglas personalizadas. Si estas solo se aplican al otro tipo de servidor, este analizador sigue usando las reglas incluidas.

## Campos de salida { #output-fields }

`WebAccessLogs-Requests`:

| Campo | Interpretación |
|---|---|
| `Comp` | El nombre del equipo indicado con `--computer` (lo establece `auto-parse`). |
| `Timestamp` | La hora registrada convertida a UTC (RFC 3339). Vacío en una línea que no es una línea de registro de acceso. |
| `TimeZoneOffset` | El desfase UTC del servidor tal como se registró, como `+09:00`. |
| `SourceFile`, `SourceLine` | El registro, relativo al directorio de entrada, y el número de línea dentro de él (tras la descompresión). |
| `Server` | `Apache`, `Nginx` o `Tomcat`, según el nombre del archivo o de la carpeta. Vacío cuando los nombres no lo indican. |
| `Site` | El host virtual, sin su puerto. |
| `ClientIP` | La dirección o el nombre de host del cliente tal como se registró. |
| `Method`, `URIStem`, `URIQuery` | El método de la línea de solicitud, su ruta y su consulta (tras el primer `?`), con su codificación URL tal como se registró. Vacíos cuando no se pudo dividir la línea de solicitud. |
| `Status` | El estado HTTP. |
| `ServerPort` | El puerto del `name:port` que antecede a la línea. |
| `BytesSent` | El tamaño registrado. Vacío para `-`. |
| `User`, `Ident` | El usuario de la autenticación HTTP y el campo ident. |
| `UserAgent`, `Referer` | Los encabezados de una línea combined. |
| `HTTPVersion` | El protocolo, como `HTTP/1.1`. Vacío en una solicitud HTTP/0.9. |
| `RequestLine` | La línea de solicitud completa, decodificada. |
| `LogFormat` | `common`, `combined`, `vhost_common` o `vhost_combined`. |
| `ExtraFields` | Los campos que siguen a los de common o combined, decodificados y sin sus comillas. |
| `Problems` | Por qué una línea no es una línea de registro de acceso, o qué estaba mal en una que se leyó. No lo suprima. |
| `Raw` | La línea tal como se registró. |

`WebAccessLogs-SigmaAlerts` tiene una fila por cada coincidencia de regla: `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` y `Status` de la
solicitud y, después, `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` y `RuleSource`.

JSON y JSONL mantienen los mismos campos: `SourceLine` es un número, `ExtraFields` y `Problems` son listas y los
valores vacíos son `null`. En CSV, `Problems` se une con `; ` y `ExtraFields` se escribe como una lista JSON, porque
los campos pueden contener cualquier texto.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda las tablas como `NetworkActivity/WebAccessLogs-Requests.csv` y
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (o `.json`/`.jsonl`) y las añade a la línea de tiempo combinada de
`-j`. Sus opciones `--sigma` y `--sigma-rules` analizan estos registros además de los de IIS. `super-timeline` añade
cada coincidencia de Sigma a la hora de su solicitud, con el título de la regla como tipo de marca de tiempo. Un
servidor con mucho tráfico registra millones de solicitudes, por lo que las propias solicitudes solo se añaden con
`--include-web-requests`, como `Apache HTTP request`, `Nginx HTTP request` o `Tomcat HTTP request`.

## Estrategia de investigación { #investigation-strategy }

1. Ejecute el análisis con `--sigma` y empiece por las alertas: agrúpelas por `ClientIP` y regla y, después, lea todas
   las solicitudes de esas direcciones en torno a la primera alerta.
2. Busque solicitudes correctas (`200`) a archivos de script en carpetas de carga y a páginas desconocidas, y una misma
   ruta solicitada una y otra vez con una consulta distinta cada vez: las señales de una web shell en uso.
3. Filtre por `Problems` y por las líneas de solicitud que no son HTTP: los escáneres y los exploits suelen enviar
   líneas que el servidor no pudo leer.
4. Compare las horas con la creación de archivos en la raíz web (`$MFT` y Diario USN) y con los procesos iniciados por
   la cuenta del servidor.

## Versiones probadas { #tested-versions }

Las pruebas usan registros que Apache httpd 2.4.71, Nginx 1.30.6 y Apache Tomcat 10.1.63 escribieron para ellas en todos
los formatos predeterminados, en `vhost_common` de Apache y `vhost_combined` de Debian y con campos adicionales; el
registro de prueba público de Apache de plaso; un registro público de Nginx del DFIR Artifact Museum, y registros
sintéticos con variantes poco comunes, líneas dañadas, copias rotadas y comprimidas y archivos que no son registros de
acceso. Una lectura independiente en Python y los valores que espera plaso coinciden con Juntei, y las mismas
solicitudes escritas como registro de IIS W3C dan las mismas alertas en `parse-file iis --sigma`. Consulte
[Validación de analizadores](../resources/validation.md).

## Más información { #further-details }

- [Registros W3C de IIS y HTTPERR](../commands/execution.md#parse-file-iis): las mismas columnas de solicitud y las
  mismas reglas para IIS
- [Súper línea de tiempo](../commands/super-timeline.md): cómo añadir las solicitudes con `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) y
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
