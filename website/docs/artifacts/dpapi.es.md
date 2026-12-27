# Credenciales y claves de DPAPI { #dpapi-credentials-and-keys }

## Qué protege DPAPI { #what-dpapi-protects }

La API de protección de datos (DPAPI, Data Protection API) es el mecanismo con el que Windows y muchos programas
guardan secretos en el disco: contraseñas guardadas en el Administrador de credenciales (Credential Manager) y en
la bóveda (vault), claves Wi-Fi, contraseñas de tareas programadas y la clave con la que un navegador Chromium
cifra sus contraseñas y cookies guardadas. Cada secreto es un «blob» de DPAPI cifrado con una clave maestra, y cada
clave maestra se almacena cifrada con algo que solo tiene su propietario: la contraseña del usuario o, para los
secretos del propio equipo, el secreto LSA `DPAPI_SYSTEM`.

`juntei parse-dpapi` lee estos archivos en conjunto, porque un blob significa poco sin la clave maestra que nombra:

- **Sin ninguna clave**, informa de lo que se almacena en claro: de cada clave maestra, su versión, sus
  algoritmos, sus iteraciones y sus secciones, y si es la clave preferida (con su caducidad); de cada entrada de
  CREDHIST, sus algoritmos; de cada credencial de la bóveda, su esquema, su nombre descriptivo y su última
  escritura; de cada perfil Wi-Fi, el nombre de la red y su seguridad; de cada navegador, el tipo de clave; y, de
  cada elemento protegido, qué clave maestra necesita y de quién es.
- **Con una contraseña, un hash NT, una clave de copia de seguridad del dominio, una clave maestra o
  `DPAPI_SYSTEM`**, abre las claves maestras, sigue la cadena de CREDHIST hasta las claves creadas con contraseñas
  anteriores y lee los elementos protegidos: de cada credencial, su destino, su nombre de usuario, su tipo, su
  persistencia y su última escritura; de cada credencial de la bóveda, su destino y su nombre de usuario.
- **Los secretos en sí** (contraseñas, claves Wi-Fi, claves de navegador, claves maestras) solo se escriben con
  `--reveal`. En caso contrario, la salida muestra solo la longitud de cada secreto. Consulte
  [Secretos y `--reveal`](#reveal).

<span class="evidence-strength">Mejor conclusión:</span> esta cuenta guardó una credencial para este destino con
este nombre de usuario, escrita por última vez en esta hora; o el equipo almacenó una clave para esta red Wi-Fi.
Una credencial guardada muestra que alguien la guardó en ese perfil, no que se usara ni cuándo se usó.

## Archivos y qué demuestra cada uno { #files-and-what-each-proves }

| Registro | Archivo | Qué demuestra |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | La cuenta tenía claves de DPAPI, y qué clave fue la preferida y hasta cuándo. Los algoritmos de la clave muestran la generación de Windows que la creó (SHA-512 y AES-256 desde Windows 7; un HMAC SHA-1 y 3DES antes). Una sección `DomainKey` indica una cuenta de dominio; la caducidad de `Preferred` menos 90 días es aproximadamente el momento en que se creó la clave actual. |
| `MasterKey` | `Preferred` | Qué clave maestra es la actual y cuándo creará Windows una nueva. Su caducidad se indica en la fila de esa clave. Con `-f`, la clave que nombra se lee de la misma carpeta. |
| `CredHist` | `Protect\CREDHIST` | La contraseña de la cuenta se cambió: una entrada por cada contraseña anterior. Una vez abierta, cada entrada da los hashes de esa contraseña anterior, que abren las claves maestras que siguen cifradas con ella. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Una entrada del Administrador de credenciales: credenciales guardadas de Escritorio remoto, de recursos compartidos de red y otras credenciales de Windows (`cmdkey`, «Remember my credentials») y, en el perfil de SYSTEM, las contraseñas de las tareas programadas configuradas para ejecutarse como otra cuenta. Sin claves, solo se pueden leer su clave maestra y su descripción. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | La bóveda (`Web Credentials` o `Windows Credentials`) y la clave maestra que abre sus dos claves. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Una entrada de la bóveda: contraseñas web de Internet Explorer y de Edge heredado, y contraseñas que las aplicaciones guardaron con el `PasswordVault` de Windows. Su esquema, su nombre descriptivo y su última escritura están en claro; el destino, el nombre de usuario y el secreto requieren las claves de la bóveda. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | El equipo conocía esta red inalámbrica: su nombre, su autenticación y su cifrado. Su clave está protegida con la clave de máquina de SYSTEM. |
| `BrowserKey` | `User Data\Local State` | El navegador Chromium (Chrome, Edge, Brave, Opera, Vivaldi y otros) tenía un perfil para este usuario, y la clave con la que cifra las contraseñas y las cookies guardadas (`encrypted_key` y, desde Chrome 127, `app_bound_encrypted_key`, vinculada a la aplicación). |

`parse-dpapi` solo lee las claves de los navegadores. No descifra `Login Data` ni `Cookies`; la página
[Navegadores web](browser.md) lee sus campos no cifrados.

## Ubicación y recopilación { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

Recopile la carpeta `Protect` completa de cada usuario junto con las credenciales y las bóvedas: un blob no se
puede abrir sin su clave maestra, y una clave maestra creada con una contraseña anterior necesita `CREDHIST`. Las
carpetas `Protect` están ocultas y las claves de máquina solo las puede leer SYSTEM. La entrada de directorio
encuentra estos archivos por el lugar donde Windows los guarda, a cualquier profundidad, de modo que las carpetas
de una recopilación o de una imagen montada pueden indicarse tal cual. `DPAPI_SYSTEM` se lee de un hive `SYSTEM` y
un hive `SECURITY` de la misma carpeta, o del único hive `SYSTEM` y el único hive `SECURITY` encontrados, tras
reproducir sus registros de transacciones. `-f` lee un solo archivo con cualquier nombre, que se reconoce por su nombre o su
contenido, y `--master-keys <DIR>` añade una carpeta de claves maestras recopiladas en otro lugar.

## Material de claves { #key-material }

Qué abre cada uno:

| Material de claves | Abre |
|---|---|
| `--password [USER=]PASSWORD` | Las claves maestras de ese usuario. Las cuentas locales las protegen con el SHA-1 de la contraseña; las cuentas de dominio, con el hash NT y, desde Windows 10 versión 1607, con una clave PBKDF2 derivada de él. Juntei prueba las tres formas. |
| `--ntlm-hash [USER=]HASH` | Las claves maestras de una cuenta de dominio, en las dos formas del hash NT. No abre las claves de una cuenta local, que necesitan la propia contraseña. |
| `--pvk FILE` | Las claves maestras de todos los usuarios del dominio, sean cuales sean sus contraseñas, mediante la sección `DomainKey` de la clave maestra. El archivo es la clave de copia de seguridad de DPAPI del dominio como archivo `.pvk` sin cifrar (una clave privada RSA), el formato en que la exportan las herramientas habituales. |
| `--dpapi-system HEX` | Las claves de máquina y de usuario de SYSTEM y las claves de LOCAL SERVICE y NETWORK SERVICE: claves Wi-Fi, credenciales de SYSTEM (contraseñas de tareas programadas) y la capa de SYSTEM de las claves de navegador vinculadas a la aplicación. Solo se prueba con claves maestras de la carpeta `Protect` de SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` y su carpeta `User`) y de los perfiles de LOCAL SERVICE y NETWORK SERVICE, fuera de cualquier carpeta `Users` de la recopilación, y con una clave maestra indicada con `-f` cuyo SID es desconocido o de un servicio. Indique la clave de máquina y después la clave de usuario (40 bytes en total, en hexadecimal; se ignoran `0x`, `:` y los espacios, y también sirve el secreto de 44 bytes con su versión). Sin esta opción, se lee de los hives `SYSTEM` y `SECURITY` que encuentra `-d`, tanto el valor actual como el anterior. |
| `--master-key GUID:HEX` | Los elementos protegidos con esa clave maestra, indicada como la clave de 64 bytes o su SHA-1 de 20 bytes, obtenida por ejemplo de una imagen de memoria. Cada elemento se comprueba con la firma de la clave, por lo que una clave incorrecta da `Wrong password or key`. La fila de la propia clave maestra indica `GivenKey` y no repite la clave. |
| `CREDHIST` (encontrado con `-d`) | Una vez abierto con la contraseña o el hash actuales, su entrada más reciente da los hashes de la contraseña anterior, estos abren la siguiente entrada, y así sucesivamente. Las claves maestras que siguen cifradas con cualquiera de esas contraseñas también se abren entonces (`KeySource` `CredHist`). |

Una contraseña o un hash se asocia a un usuario con `USER=`, donde `USER` es el nombre de una carpeta de perfil,
como en `--password analyst=...`, o un SID, como en `--ntlm-hash S-1-5-21-...-1105=...`. Un valor sin `USER=` se
prueba con todos los usuarios. Los nombres de usuario de Windows no pueden contener `=`, así que el primer `=`
marca el final del usuario; indique una contraseña que contenga `=` como `*=PASSWORD` para probarla con todos los
usuarios. Cada opción puede repetirse. Una clave maestra que está fuera de una carpeta `Protect\<SID>` solo se
prueba con los valores indicados para un SID, porque el SID forma parte de la clave.

Windows crea una nueva clave maestra cada 90 días y conserva las anteriores, de modo que los blobs antiguos se
siguen abriendo. Cuando un usuario cambia su contraseña, Windows vuelve a cifrar las claves maestras existentes con
la nueva y añade la contraseña anterior a CREDHIST. Un archivo de clave maestra de antes del cambio, como uno de una
instantánea de volumen o de una recopilación anterior, sigue cifrado con la contraseña anterior, y CREDHIST lo
abre. Cuando un administrador restablece una contraseña, la anterior no se añade a CREDHIST, porque Windows no la
conoce: las claves cifradas con la contraseña anterior solo se abren con esa misma contraseña anterior o con la
clave de copia de seguridad del dominio.

## Secretos y `--reveal` { #reveal }

Para `-o`, elija una carpeta de acceso restringido fuera del árbol de evidencias. Juntei rechaza los enlaces simbólicos como destino del informe. Con `-C`, solo sustituye el informe anterior cuando termina de escribir el nuevo archivo sin errores. En Linux y macOS, solo el propietario tiene acceso de forma predeterminada. En Windows, compruebe los permisos de la carpeta. Si redirige la salida estándar, el intérprete de comandos controla la creación del archivo.

Sin `--reveal`, la salida tiene las mismas columnas, pero `Secret` y `SecretFormat` están vacías y
`SecretLength` da la longitud del secreto en bytes. No se escribe ningún hash ni ningún otro valor derivado de un
secreto. Con `--reveal`, Juntei muestra en stderr una advertencia de una línea que indica que la salida contiene
contraseñas y claves descifradas, y `Secret` contiene:

- el secreto de una credencial o de una credencial de la bóveda, como texto cuando es texto válido sin caracteres de
  control y, si no, en hexadecimal (`Hex`). Las contraseñas de dominio (`CredentialType` `Domain password` y
  `Domain visible password`) y las credenciales de la bóveda se leen como UTF-16LE (`SecretFormat` `UTF-16LE`). Las
  demás credenciales contienen lo que escribió el programa que las guardó: UTF-16LE en el caso de las herramientas
  propias de Windows y a menudo UTF-8 en el de otros programas, como los asistentes de credenciales (credential
  helpers) de Git. Juntei las muestra como UTF-8 cuando son texto UTF-8 válido y, si no, como UTF-16LE. Algunos bytes
  se leen como texto de las dos maneras (el texto UTF-16LE `東山` es el texto UTF-8 `qgq\`), y entonces `Problems`
  indica que el secreto también se lee como texto UTF-16LE;
- una clave Wi-Fi tal como está escrita en el perfil (una frase de contraseña como texto, una clave sin procesar
  en hexadecimal);
- en hexadecimal: las claves maestras (64 bytes), las dos claves de la directiva de la bóveda una tras otra, las
  claves de navegador (32 bytes) y, de una entrada de CREDHIST, el SHA-1 y después el hash NT de la contraseña
  anterior (36 bytes).

Las contraseñas, los hashes y las claves indicados en la línea de comandos nunca se escriben en la salida, el
registro de ejecución, `Problems` ni los mensajes de error. Cuando una opción tiene un valor con formato
incorrecto, se nombra la opción, no el valor. Aun así, esas contraseñas, hashes y claves pueden quedar en el
historial del shell y en los registros de procesos del equipo de análisis. Guarde una salida con secretos
revelados con el mismo cuidado que la evidencia de la que procede. `auto-parse` nunca revela nada y no acepta
contraseñas.

## Uso legal y ético { #legal-and-ethical-use }

Descifrar una credencial puede requerir autorización legal, como una orden judicial, el consentimiento del
propietario o la política de su organización, incluso cuando usted tiene la evidencia en su poder. Use solo
contraseñas, hashes y claves que esté autorizado a usar, abra solo lo que la investigación necesite y trate lo que
revele como evidencia. No use una credencial recuperada para iniciar sesión en un sistema o servicio, salvo que se
haya autorizado expresamente.

## Precauciones para el analista { #analyst-cautions }

- **Las horas proceden solo del contenido de los archivos.** Las claves maestras y las entradas de CREDHIST no
  contienen ninguna hora, y la última escritura de un archivo del Administrador de credenciales está dentro de la
  parte cifrada, por lo que solo aparece cuando se abre el archivo. La última escritura de una credencial de la
  bóveda está en claro. Nunca se usan las horas del sistema de archivos.
- **Una credencial no es un inicio de sesión.** Una credencial guardada demuestra que el perfil la guardó.
  Compruebe los eventos de inicio de sesión y los registros de RDP y SMB en ambos extremos antes de afirmar que se
  usó.
- **`Wrong password or key` abarca varias causas:** la contraseña incorrecta, una contraseña de otra cuenta, un
  hash NT indicado para una cuenta local, una clave creada con una contraseña anterior sin su CREDHIST o una clave
  maestra de otro equipo. `Master key missing` significa que el elemento nombra una clave maestra que no se
  encontró: recopile la carpeta `Protect` de su propietario o indíquela con `--master-keys`.
- **El usuario** se obtiene de la carpeta del perfil y de la carpeta `Protect\<SID>` del mismo perfil (`UserSource`).
  Un elemento cuya clave maestra se encontró toma el propietario de esa clave (`Master key`) cuando el perfil no
  indica ninguno o indica otro: las claves Wi-Fi, que se abren con las claves de SYSTEM, o los elementos de una
  carpeta de perfil que contiene claves de dos SID. Una entrada de CREDHIST nombra el SID al que pertenece.
- **Claves de navegador vinculadas a la aplicación.** Chrome 127 y versiones posteriores cifran la clave en tres
  capas: un paso del servicio de elevación de Chrome, marcado por un indicador, después la clave DPAPI del usuario y
  después la clave de usuario de SYSTEM. Juntei las abre en el orden inverso. Los indicadores `1` (AES-256-GCM) y `2`
  (ChaCha20-Poly1305) se abren; el indicador `3` cifra la clave con una clave del almacenamiento de claves CNG de
  Windows, que Juntei no lee, y se notifica como `Not supported`, con el indicador en `Flags`. Una clave almacenada
  sin el paso del indicador (32 bytes) se lee tal cual.
- **Los daños** se notifican, pero no detienen el análisis: un archivo truncado o dañado conserva lo que se pudo leer,
  y `Problems` indica qué estaba mal. Una entrada de CREDHIST dañada detiene la cadena en esa entrada, por lo que no
  se puede llegar a las contraseñas más antiguas. No se prueban las claves maestras ni las entradas de CREDHIST con
  más de 100 000 iteraciones PBKDF2 (Windows 10 y 11 escriben 8000), y una ejecución deja de probar claves tras
  100 000 000 de iteraciones PBKDF2 (alrededor de un minuto), para que unos archivos colocados a propósito no puedan
  bloquearla: ambos casos se notifican como `Not tried`. Si una ejecución alcanza ese límite, indique cada contraseña
  o hash solo para su usuario (`USER=`) o analice menos archivos.

## Análisis con Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

Sin `-o` ni `-t`, solo se muestra un resumen: los archivos encontrados, las claves maestras, cuántos valores de
`DPAPI_SYSTEM` dieron los hives y los registros de cada tipo con cuántos se descifraron. Con `-t csv`, `-t json`
o `-t jsonl` y sin `-o`, los registros se escriben en stdout. Añada `-C` para sobrescribir una salida existente.
Cuando no se encuentra ningún archivo, Juntei muestra `No DPAPI files (...) were found in <DIR>`. Los archivos de
más de 16 MiB (64 MiB en el caso de `Local State`) se notifican y no se leen.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` o `BrowserKey`. |
| `Decrypted` | `Yes` cuando se abrió la parte protegida (o la clave Wi-Fi está en claro); en otro caso, `No`. |
| `KeySource` | Qué lo abrió: `Password`, `NTLMHash`, `CredHist` (una contraseña anterior de CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` o `Unprotected` (una clave Wi-Fi en claro). En una clave de navegador vinculada a la aplicación se indica el origen de cada capa. |
| `Reason` | Por qué no se abrió: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` o `No secret stored`. |
| `MasterKeyGUID` | El GUID de la clave maestra, o de la clave maestra que necesita un elemento (dos en una clave vinculada a la aplicación: la de SYSTEM y después la del usuario). |
| `User`, `UserSID`, `UserSource` | El propietario, y qué lo indica: `Profile folder`, `Protect folder`, `System profile`, `Master key` o `CREDHIST entry`. |
| `LastWritten` | La última escritura de una credencial (una vez abierta) o de una credencial de la bóveda, en UTC. |
| `PreferredExpiryTime`, `Preferred` | En una clave maestra: la caducidad que le asigna el archivo `Preferred` (UTC) y si ese archivo la nombra. |
| `Version`, `Flags` | La versión de la clave maestra o de la entrada de CREDHIST y los indicadores de la clave maestra; los indicadores de una credencial; el indicador de una clave vinculada a la aplicación. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Cómo está protegida la clave maestra o la entrada de CREDHIST, por ejemplo `SHA-512`, `AES-256` y `8000`. |
| `Sections` | Las secciones del archivo de clave maestra: `MasterKey`, `BackupKey`, `CredHist` y `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | La entrada de CREDHIST a la que remite la clave maestra o la entrada, y el GUID de la clave de copia de seguridad del dominio. |
| `Description` | La descripción del blob, por ejemplo `Local Credential Data`, `Enterprise Credential Data` o `Google Chrome`. |
| `Name` | El nombre de la bóveda, el nombre descriptivo de la credencial de la bóveda o el nombre del perfil Wi-Fi. |
| `Target`, `TargetAlias`, `Identity` | Para qué es una credencial (por ejemplo `Domain:target=TERMSRV/rdp.example.test` o `LegacyGeneric:target=...`), su alias y el nombre de usuario guardado con ella. En las credenciales de la bóveda, el recurso y el nombre de usuario. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password`, etc.; `Session`, `Local machine` o `Enterprise` (se mueve con el perfil móvil). |
| `Comment`, `CredentialAttributes` | El comentario de una credencial y los nombres de sus atributos. Los valores de los atributos no se escriben, porque pueden contener secretos. |
| `Schema` | El nombre del esquema de una credencial de la bóveda, tomado de su archivo `.vsch` o de los esquemas conocidos de Windows; si no, su GUID. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | El nombre y la seguridad de una red Wi-Fi, y el tipo de la clave (`passPhrase` o `networkKey`); en una clave de navegador, `encrypted_key` o `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | El navegador, según la ruta de `Local State`, y su carpeta `User Data`. |
| `Secret`, `SecretLength`, `SecretFormat` | Consulte [Secretos y `--reveal`](#reveal). |
| `SourceFile` | El archivo, relativo al directorio de entrada. |
| `Problems` | Un archivo truncado o dañado, un blob cuya firma no coincide con su clave maestra, una estructura desconocida y notas similares. No lo suprima. |

JSON y JSONL conservan los mismos campos: los números son números, `Problems` es una lista y los valores vacíos
son `null`.

## Análisis automático { #automatic-parsing }

`auto-parse` ejecuta `parse-dpapi -d` en cada equipo recopilado y guarda los registros como `Accounts/DPAPI.csv`
(o `.json`/`.jsonl`), con `DPAPI-logs.txt`. No proporciona contraseñas y nunca revela nada: los registros contienen
los metadatos descritos arriba y lo que abre el propio `DPAPI_SYSTEM` del equipo (perfiles Wi-Fi, credenciales de
SYSTEM y claves de máquina), con solo la longitud de los secretos. Ejecute usted mismo `parse-dpapi` con material
de claves para abrir el resto. Con imágenes VHDX y E01, los archivos de DPAPI, los esquemas de las bóvedas y los
hives `SYSTEM` y `SECURITY` se extraen antes del análisis.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`super-timeline` genera tres tipos de eventos, con el usuario, la clave maestra, el origen de la clave y el destino, el
nombre de usuario, el tipo y el comentario de la credencial en los detalles. Ningún evento contiene un secreto, ni
siquiera a partir de una salida generada con `--reveal`.

| Evento | Origen | Ruta |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` de una credencial abierta | El destino; si no, el archivo |
| `Vault credential last written` | `LastWritten` | El destino; si no, el archivo |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | El GUID de la clave maestra |

La caducidad es un plazo, no algo que haya ocurrido, pero fecha la clave actual: Windows la fijó 90 días después de
crear la clave, así que muestra que DPAPI se usaba en ese perfil unos 90 días antes de la caducidad.

## Estrategia de investigación { #investigation-strategy }

1. Ejecute primero `parse-dpapi` sin claves, o lea `Accounts/DPAPI.csv`: muestra qué perfiles contienen
   credenciales y bóvedas, qué redes Wi-Fi conocía el equipo y qué abren las propias claves del equipo, sin tocar
   ningún secreto.
2. Lea las credenciales de SYSTEM que se abrieron: los destinos `Domain:batch=TaskScheduler:Task:{GUID}` son
   tareas programadas almacenadas con una contraseña, y el nombre de usuario muestra la cuenta con la que se
   ejecutan. Compárelas con [Archivos de tareas programadas](scheduled-tasks.md) y [TaskCache](taskcache.md).
3. Con autorización y material de claves, abra las credenciales de los usuarios. Los destinos `TERMSRV/<host>` son
   inicios de sesión de Escritorio remoto guardados, y los destinos `Domain:target=<host>`, recursos compartidos de
   red y otros inicios de sesión de Windows: compárelos con [Acceso remoto (lado del usuario)](remote-access.md),
   [Caché de mapas de bits de RDP](rdp-cache.md) y los eventos de inicio de sesión de los equipos remotos.
4. Use `LastWritten` y la caducidad de la clave preferida para situar en la línea de tiempo cuándo se guardaron las
   credenciales, y las entradas de CREDHIST para contar los cambios de contraseña.

## Versiones probadas { #tested-versions }

Las pruebas usan una recopilación sintética que escribe el propio generador de Juntei (`test_files/dpapi/`): una
cuenta local con tres contraseñas, una clave maestra al estilo de Vista con HMAC-SHA-1 y 3DES, una cadena de
CREDHIST, ocho archivos del Administrador de credenciales, una bóveda con una credencial web y una credencial de
aplicación, claves de Chrome, Edge, Brave y Chromium con los indicadores de vinculación a la aplicación 1, 2 y 3,
dos cuentas de dominio con una clave de copia de seguridad del dominio, hives SYSTEM y SECURITY con
`DPAPI_SYSTEM`, claves de máquina y claves de usuario de SYSTEM, una credencial de tarea programada, perfiles Wi-Fi
y 16 archivos dañados. Unos archivos que Windows 11 versión 26H2 (compilación 26300) escribió para una cuenta local
temporal cubren un cambio de contraseña real: las claves maestras de antes y de después, CREDHIST, seis
credenciales, una bóveda con dos credenciales y las claves de Edge 159 y Brave 1.101 (Chromium 159). El módulo `dpapi` y
`secretsdump` de impacket abren todos estos secretos con el mismo resultado; consulte
[Validación](../resources/validation.md#dpapi). Edge y Brave no escribieron claves vinculadas a la aplicación en
el equipo del laboratorio, así que los pasos de los indicadores se probaron con contenidos creados para las
pruebas: en los archivos sintéticos y, en el equipo del laboratorio, dentro de dos capas de DPAPI que escribió
Windows. No se dispuso de ninguna clave escrita por el propio Chrome.

## Más información { #further-details }

- [Secretos LSA](lsa-secrets.md): si el equipo contiene `DPAPI_SYSTEM` y cuándo se estableció
- [Cuentas locales SAM](sam.md) y [Cuentas de Active Directory](ntds.md): las cuentas que hay detrás de los SID
- [Navegadores web](browser.md): el historial, las descargas y las cookies de los navegadores
- [Redes](networks.md): cuándo se conectó el equipo a una red Wi-Fi
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Solución de problemas de la API de protección de datos](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: Estructura CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [Módulo DPAPI de impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
