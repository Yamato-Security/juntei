# Base de datos de la entidad de certificación de AD CS { #ad-cs-certification-authority-database }

## Qué registra la base de datos { #what-the-database-records }

Una entidad de certificación (CA) de los Servicios de certificados de Active Directory (AD CS) guarda todas las
solicitudes de certificado que recibe en una base de datos ESE que lleva el nombre de la CA. Cuatro de sus tablas
indican quién pidió qué certificado y qué fue de la solicitud:

- `Requests`: una fila por solicitud, con la cuenta a la que se destina (`$RequesterName`), la cuenta que la envió
  (`$CallerName`), cuándo la recibió y la resolvió la CA, su resultado (emitida, pendiente, denegada, con error o
  revocada), el código y el mensaje de estado, y la hora y el motivo de la revocación.
- `Certificates`: el certificado emitido y la copia de sus campos que guarda la CA (número de serie, validez, sujeto,
  plantilla, longitud de clave, hash SHA-1).
- `RequestAttributes`: los pares nombre-valor que acompañaban a la solicitud, como la plantilla, el equipo solicitante
  y un atributo `SAN`.
- `CertificateExtensions`: las extensiones del certificado, o de una solicitud que no se emitió, con quién añadió cada
  una (la solicitud, el módulo de directivas, un administrador).

Juntei escribe un registro por solicitud, combinado con las otras tres tablas. Decodifica el certificado emitido para
obtener su número de serie, su validez, su sujeto y su emisor, sus nombres alternativos del sujeto (UPN, nombre DNS,
dirección de correo electrónico, URL y otros), sus usos mejorados de clave y directivas de aplicación, su plantilla y
la extensión de SID (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Anota cuándo la solicitud o su certificado
nombra una identidad distinta de la del solicitante, y si el certificado permite la autenticación de cliente. En una investigación de ESC1, un usuario podría haber obtenido un certificado a nombre de un administrador del dominio. Compruebe la asignación de certificados en el controlador de dominio y busque pruebas independientes de autenticación.

<span class="evidence-strength">Mejor conclusión:</span> la CA recibió la solicitud de la cuenta solicitante a la hora
registrada y, según consta, la emitió, la denegó o no pudo procesarla; un certificado emitido nombra las identidades
registradas y permite los propósitos registrados.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Los valores del Registro `DBDirectory` y `DBLogDirectory` en
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` pueden trasladar la base de datos y sus registros a
otra carpeta. El servicio CertSvc mantiene abierta la base de datos mientras se ejecuta: recopile toda la carpeta
`CertLog` con un recopilador forense o desde una instantánea de volumen, o use una copia de seguridad hecha con
`certutil -backupDB`, que contiene la base de datos y sus registros.

!!! warning "Bases de datos sucias"
    Una base de datos copiada de una CA en ejecución suele estar sucia (dirty): las solicitudes y los cambios más
    recientes pueden estar todavía solo en sus registros de transacciones. Juntei reproduce en memoria los registros
    que están junto a la base de datos, sin modificar ningún archivo, y lo indica. `--no-log-replay` lee la base de
    datos tal como se recopiló. Consulte [Reproducción de registros de ESE](../commands/ese-recover.md).

`-d` examina los archivos `.edb` en `CertLog` y reconoce otras bases de la CA por la tabla `Requests`. Si la base se trasladó, indique la recopilación completa del equipo con el subárbol `SYSTEM`. `auto-parse` usa `DBDirectory`, `DBLogDirectory` y `DBSystemDirectory` para localizar la base, los registros y el punto de control en las unidades recopiladas del mismo equipo. Si indica una sola unidad, la búsqueda se limita a ella. Para copias sin registrar en imágenes se examinan los primeros 4 MiB del archivo ESE. Use `-f` si falta una base conocida.

## Precauciones para el analista { #analyst-cautions }

- **Una nota es una pista, no un veredicto.** Los certificados de servidor web contienen nombres de host, los agentes
  de inscripción solicitan certificados para otros usuarios y una cuenta cambiada de nombre conserva sus certificados.
  Lea la plantilla, el remitente y los atributos de la solicitud antes de decidir.
- **Solicitante y remitente.** `Requester` es la cuenta a la que se destina el certificado; `Caller` envió la
  solicitud. Difieren cuando un agente de inscripción solicita un certificado en nombre de otro usuario (ESC3 abusa de
  esto).
- Compare la columna `UPN` de la CA (`$UPN`) con el SAN del certificado. La CA puede registrar un nombre modificado antes de la inscripción. Aunque coincidan, en certificados de autenticación de cliente se avisa si una solicitud anterior aprobada para esa cuenta difiere. También se avisa si el UPN difiere del nombre de la cuenta y no tiene parte de dominio, o nombra una cuenta de equipo, la cuenta Administrator integrada u otra cuenta que solicitó certificados a esta CA. Un UPN que solo difiere del nombre de la cuenta, como uno con formato de correo electrónico, no recibe aviso. Revise los cambios de `userPrincipalName` en el evento [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) del controlador de dominio. La base por sí sola no confirma ESC9 ni ESC10.
- **Los SID se comparan dentro de la base de datos.** Un SID solo se asocia a una cuenta a través de los propios
  certificados de esa cuenta en la misma base de datos. Sin ellos, solo se reconoce la cuenta Administrador integrada
  de un dominio (RID 500).
- **Una solicitud denegada o con error muestra lo que se pidió.** Sus nombres y propósitos proceden de sus filas en
  `CertificateExtensions` (`ExtensionSource` es `CertificateExtensions`), no de un certificado.
- **El reloj de la CA.** `SubmittedTime`, `ResolvedTime` y `RevokedTime` son horas de la CA en UTC. `NotBefore` suele
  ser 10 minutos anterior al envío, para tener en cuenta las diferencias entre relojes. `RevocationEffectiveTime` lo
  elige el administrador que revocó el certificado y puede estar en el pasado.
- La publicación no demuestra que un controlador de dominio haya consultado la lista ni que se haya iniciado sesión correctamente.
- **Los huecos no demuestran un borrado.** Los administradores pueden eliminar filas (`certutil -deleterow`), pero ESE
  también puede saltarse un `RequestID` después de que la CA se reinicie: la base de datos de prueba sintética de
  Juntei, escrita con el propio ESE de Windows, tiene uno de esos huecos.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV es el formato de archivo predeterminado. Con `-t json` o `-t jsonl` y sin `-o`, los registros se escriben en
stdout. En los demás casos, sin `-o`, solo se muestra un resumen: las solicitudes por resultado, los certificados
decodificados, las solicitudes con notas de identidad y aquellas cuyo certificado permite la autenticación de cliente
para otra identidad. Añada `-C` para sobrescribir una salida existente. La salida nunca se escribe sobre uno de los
archivos de entrada, ni siquiera con `-C`.

Las solicitudes se ordenan por ruta de la base y por `RequestID`. Se conservan los certificados sin solicitud. Consulte `Problems` y el registro para detectar omisiones y errores de decodificación.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `SubmittedTime` | Cuándo recibió la CA la solicitud (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Cuándo la emitió, la denegó o no pudo procesarla (`ResolvedWhen`, UTC); para una solicitud emitida desde la cola de solicitudes pendientes, cuándo se emitió. |
| `RevokedTime` | Cuándo se registró la revocación (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | Desde cuándo se aplica la revocación (`RevokedEffectiveWhen`, UTC), según la fijó el administrador. |
| `RequestID` | El número de la solicitud en la base de datos. |
| `Disposition`, `DispositionValue` | Qué fue de la solicitud y el número almacenado (consulte [Disposiciones](#dispositions)). |
| `Requester` | La cuenta a la que se destina la solicitud (`DOMAIN\user`; las cuentas de equipo terminan en `$`). |
| `Caller` | La cuenta que envió la solicitud. |
| `RequestMachine` | El nombre DNS del equipo solicitante, tomado del atributo `rmd`, o su nombre, tomado de `ccm`. |
| `Template` | El nombre de la plantilla: el atributo `CertificateTemplate`, la extensión de nombre de plantilla del certificado o el `$CertificateTemplate` de la CA cuando es un nombre. |
| `TemplateOID` | El identificador de objeto de la plantilla, para plantillas de versión 2 y posteriores. |
| `SubjectDN` | El sujeto del certificado tal como lo registró la CA, o tal como figura en el certificado. |
| `RequestSubjectDN` | El sujeto que pedía la solicitud. |
| `UPN` | El `$UPN` de la CA (consulte las precauciones anteriores). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Los nombres alternativos del sujeto de estos tipos. |
| `SanSID` | Los SID de las URL del SAN con la forma de asignación segura `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | Los demás nombres alternativos del sujeto: `GUID={…}` (el GUID del objeto de directorio de un equipo), `IP=`, `DirName=`, `RID=` y `<OID>=#<hex>` para otros nombres. |
| `ExtensionSID` | El SID de la extensión de SID, que Windows usa para la asignación segura de certificados. |
| `ExtensionSource` | De dónde se leyeron los nombres, los propósitos y el SID: `Certificate`, o `CertificateExtensions` para una solicitud sin certificado. |
| `RequestedSAN` | El atributo de solicitud `SAN`, tal como lo envió el solicitante (`upn=…&dns=…`). La CA solo lo usa cuando `EDITF_ATTRIBUTESUBJECTALTNAME2` está activado (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | Los propósitos de las dos extensiones, por su nombre (los identificadores de objeto sin nombre se dejan tal cual). |
| `ClientAuthentication` | Los propósitos que permiten al certificado autenticar a un cliente: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` o `Any Purpose`, o `No EKU (any purpose)` para un certificado sin ninguna de las dos extensiones. Vacío cuando no se decodificó ningún certificado. |
| `IdentityNotes` | Dónde la solicitud o su certificado nombra otra identidad (consulte [Notas de identidad](#identity-notes)). |
| `SerialNumber` | El número de serie del certificado, en hexadecimal y en minúsculas. |
| `NotBefore`, `NotAfter` | La validez del certificado (UTC, segundos enteros). |
| `CertificateHash` | El hash SHA-1 (huella digital) del certificado. |
| `KeyAlgorithm`, `KeyLength` | El algoritmo de la clave pública y su longitud en bits. |
| `IssuerDN` | El emisor del certificado. |
| `RequestType`, `RequestTypeValue` | El formato de la solicitud y cómo llegó (`PKCS10, Full Response`), y el número almacenado. |
| `RequestFlags`, `RequestFlagsValue` | Los indicadores de la solicitud por su nombre (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` y otros), y el número almacenado. |
| `StatusCode`, `Status` | El resultado como HRESULT y su nombre (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | El mensaje de la CA, como `Denied by Policy Module` con el motivo, o `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Por qué se revocó el certificado (`Key compromise`, `Superseded`, `Certificate hold` y otros), y el número almacenado. Vacío si el certificado no se revocó. |
| `RequestAttributes` | Todos los atributos de la solicitud como `name=value`. |
| `Extensions` | Todas las filas de `CertificateExtensions` de la solicitud: identificador de objeto, nombre, quién la añadió y si es crítica o está deshabilitada. |
| `SourceFile` | La base de datos, relativa al directorio de entrada. |
| `Problems` | Lo que no se pudo leer, y las columnas de la CA que no coinciden con el certificado. No lo suprima. |

JSON y JSONL conservan los mismos campos en el mismo orden: los números siguen siendo números, las listas son
matrices y los valores vacíos son `null`. En CSV, los elementos de una lista se separan con `|`.

## Disposiciones { #dispositions }

| Valor | `Disposition` | Significado |
|---:|---|---|
| 8 | `Active` | En proceso |
| 9 | `Pending` | A la espera de que un administrador de certificados la emita o la deniegue |
| 12 | `Foreign certificate` | Un certificado importado de otra CA |
| 15 | `CA certificate` | El certificado propio de la CA |
| 16 | `CA certificate chain` | Un certificado de la cadena de la CA |
| 17 | `KRA certificate` | Un certificado de agente de recuperación de claves |
| 20 | `Issued` | Emitido |
| 21 | `Revoked` | Emitido y después revocado |
| 30 | `Failed` | La CA no pudo procesarla, por ejemplo, en el caso de una solicitud que no indica ninguna plantilla |
| 31 | `Denied` | Denegada por el módulo de directivas o por un administrador de certificados |

## Notas de identidad { #identity-notes }

Cada nota indica lo que se encontró, en este orden:

| Nota | Cuándo |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Está presente una de las seis notas que la siguen, hasta la del RID 500, y el certificado permite la autenticación de cliente (se enumeran los propósitos). |
| `SAN UPN … does not match the requester …` | La parte de usuario del UPN no es el nombre de la cuenta solicitante, y el UPN no es el `$UPN` de la CA. |
| `SAN DNS name … does not match the requesting computer …` | Un equipo solicitó un certificado para un nombre de host que no es el suyo (no se anotan los dominios primarios de su propio nombre). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Un usuario solicitó un certificado de autenticación de cliente que nombra un host. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | El SID de la extensión de SID o de una URL del SAN pertenece a otra cuenta, según el propio certificado de esa cuenta en la base de datos. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Los propios certificados del solicitante llevan otro SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | El SID termina en `-500`, el solicitante no es una cuenta llamada `Administrator` y ningún certificado de la base de datos indica de quién es. |
| `SAN URL SID … differs from the SID extension …` | El certificado nombra dos SID distintos. |
| `The SAN request attribute asked for … (…)` | El atributo `SAN` pedía un UPN, un nombre DNS o una URL de SID que no es del solicitante; la nota indica además si el certificado emitido lo contiene. |
| `Submitted by … on behalf of …` | El remitente no es el solicitante. |
| `SAN UPN … matches the CA record …` | El SAN coincide con el UPN de la CA, pero difiere de una solicitud anterior de la misma cuenta o, de forma sospechosa, del nombre de cuenta (vea las precauciones anteriores). Busque un cambio de UPN previo a la inscripción. |

## Listas de revocación de certificados (CRL) { #crls }

Añada `--crl-output` a `-o` para guardar la tabla `CRLs` en el mismo formato, una fila por lista, incluso vacía. `auto-parse` escribe `Accounts/CertLog-CRLs.csv` o su equivalente JSON. `super-timeline` muestra la publicación inicial y el último intento si se produjo en otro momento. Omite las horas previstas.

| Campo | Interpretación |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Emisor y clave de la CA, fila, partición, número, tipo y número base mínimo. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Validez, entrada en vigor y fin estimado de la propagación. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | Publicación inicial, último intento y próxima publicación prevista. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Intentos, indicadores, valor bruto, estado y detalles. Cero indica que la CA informó de éxito. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Cantidad registrada, números de serie y subconjunto retirado de la lista. |
| `SHA256`, `SourceFile`, `Problems` | Hash de la lista codificada, base de origen y errores de lectura. |

Compare el número de serie con la lista base y las listas delta aplicables. Una eliminación (motivo 8) puede levantar una suspensión. Se muestran los primeros 65 536 números por lista y se indica si hay truncamiento. Juntei no verifica la firma. Se leen hasta 16 MiB de valores largos por fila. Si falta un número en una lista grande, revise los errores de lectura.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `Accounts/CertLog.csv` (o `.json`/`.jsonl`) y los añade a la línea de tiempo
combinada de `-j`; `-Z` convierte todos los campos de hora, incluidos `NotBefore` y `NotAfter`. `super-timeline`
genera hasta tres eventos por solicitud, con el solicitante como usuario y, como ruta, el primer UPN del SAN o, si no
lo hay, el primer nombre DNS del SAN o, en su defecto, el sujeto:

| Campo | Evento |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` o `AD CS certificate request resolved` para las demás disposiciones |
| `RevokedTime` | `AD CS certificate revoked` |

La validez, la hora efectiva de la revocación y las notas de identidad permanecen en los detalles.

## Estrategia de investigación { #investigation-strategy }

1. Empiece por el recuento del resumen de certificados de autenticación de cliente para otra identidad, y lea los
   campos `IdentityNotes`, `Template` y `RequestAttributes` de esos registros.
2. Para un certificado sospechoso, busque en los registros Security de los controladores de dominio autenticaciones
   Kerberos con él (evento 4768 con campos de certificado) e inicios de sesión Schannel, y busque su número de serie y
   su huella digital en otras evidencias.
3. Compruebe qué plantillas se usaron con un atributo `SAN` o con un sujeto proporcionado en la solicitud, y qué
   cuentas las solicitaron; compárelo con la configuración de las plantillas en Active Directory.
4. Compare `Caller` y `Requester` para detectar actividad de agentes de inscripción, y revise `DispositionMessage` para
   encontrar solicitudes que un administrador de certificados volvió a enviar.
5. Compruebe si los certificados sospechosos se revocaron (`RevokedTime`) y si desde entonces se publicó una CRL que
   los incluya.

## Versiones probadas { #tested-versions }

Las pruebas usan una base de datos pública de una CA de Windows Server 2019 incluida en las pruebas de
fox-it/dissect.database, con tres solicitudes ESC1, y una base de datos sintética escrita con el propio ESE de
Windows 11 con la misma estructura y dejada sucia junto con sus registros de transacciones. Cada campo de cada
solicitud se comparó con una lectura hecha con dissect.database y el paquete `cryptography` de Python; consulte
[Validación de analizadores](../resources/validation.md#ad-cs-certification-authority-database).

## Más información { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, cambios en la autenticación basada en certificados en los controladores de dominio de Windows](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Registro de acceso de usuarios (UAL)](ual.md): clientes del rol de la CA, por día
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
