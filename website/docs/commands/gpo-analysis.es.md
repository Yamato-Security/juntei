# Análisis de directivas de grupo { #group-policy-analysis }

Los atacantes que controlan un dominio suelen usar la directiva de grupo para llegar a todos los equipos a la vez:
una tarea programada inmediata, un script de inicio o un nuevo administrador local en un GPO se ejecuta, en la
siguiente actualización de directivas, en cada equipo al que se aplica el GPO. `juntei gpo-analysis` reconstruye
la directiva de grupo sin conexión a partir del `ntds.dit` de un controlador de dominio, junto con SYSVOL y los
equipos recopilados cuando se dispone de ellos, para responder a estas preguntas:

- qué GPO existen, cuáles cambiaron, cuándo cambió cada configuración y en qué controlador de dominio;
- qué hacen (tareas programadas, scripts, grupos locales, servicios, valores del Registro, derechos de usuario);
- dónde están vinculados y quién puede modificarlos;
- a quién se aplican y qué indica cada equipo recopilado que aplicó;
- qué existe en una fuente pero no en otra (un GPO que solo está en SYSVOL, un vínculo a un GPO que falta, un GPO
  que solo está en los registros de transacciones de una base de datos sucia).

La [guía de directivas de grupo](../artifacts/group-policy-ad.md) explica las evidencias, cada tabla y hasta qué punto
se puede confiar en cada valor.

## Uso { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Ejemplos { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Entradas { #inputs }

- `-f` lee un solo archivo `ntds.dit` y busca sus registros de transacciones y su punto de control.
- `-d` lee todos los `ntds.dit` que hay bajo el directorio (una subcarpeta de la salida por base de datos cuando
  hay varias), las carpetas de GPO de SYSVOL (`Policies\{GUID}`, también bajo `SYSVOL_DFSR`) y todos los equipos
  recopilados, que se localizan igual que los localiza `auto-parse`.
- `--sysvol` indica dónde está SYSVOL cuando se encuentra en otro lugar: una carpeta `Policies`, la carpeta
  `SYSVOL` o una recopilación que lo contenga. Las copias de las carpetas privadas de la Replicación DFS
  (`DfsrPrivate`) se leen y se etiquetan como tales.
- `--hosts` indica una recopilación de equipos. Juntei lee el hive `SOFTWARE` de cada equipo, el `NTUSER.DAT` de
  sus usuarios, su caché de directiva de grupo y su directiva local (`System32\GroupPolicy`), con los registros de
  transacciones de los hives reproducidos.

`auto-parse` sigue la ruta de SYSVOL registrada en `Netlogon\Parameters\SysVol` aunque `ntds.dit` y SYSVOL estén en unidades distintas. Seleccione la carpeta que contiene los volúmenes del controlador de dominio. `gpo-analysis -d` incluye las demás copias en `Files` y `Settings` y explica las exclusiones en `Problems`. Para comparar un par concreto, combine `-f` con `--sysvol`.

Los archivos de directiva y el estado de la directiva de grupo de los equipos se leen con los analizadores de
`parse-file group-policy` y `parse-registry group-policy`; consulte la
[guía de archivos de directiva de grupo y estado de las directivas en el Registro](../artifacts/group-policy.md).

No se descifra nada: los hashes de contraseñas y la clave de cifrado de la base de datos nunca se leen, y un
`cpassword` de las preferencias de directiva de grupo (Group Policy Preferences, GPP) se notifica como presente,
sin su valor. Las entradas solo se leen, y el directorio de salida debe estar fuera de ellas.

## Tablas de salida { #output-tables }

Cada ejecución escribe las mismas 13 tablas, `GPO-<Table>.csv` (o `.json` o `.jsonl`), aunque alguna esté vacía
(solo la tabla Affected puede omitirse a petición):

| Tabla | Una fila por |
|---|---|
| `GPOs` | GPO: estado, versiones, extensiones, filtro WMI, propietario, horas del último cambio de cada atributo importante, vínculos, recuentos de las cuentas a las que se aplica, comparaciones con SYSVOL y con los hosts, etiquetas |
| `Links` | Entrada de `gPLink` en un dominio, una OU o un sitio: orden de vínculos, habilitado, exigido, bloqueo de herencia, si el cliente lo aplica y cuándo cambiaron por última vez los vínculos del contenedor |
| `Permissions` | Entrada de la DACL de un GPO, y su propietario: Aplicar directiva de grupo (Apply Group Policy), Leer, los derechos que permiten modificar el GPO y los editores que no son los predeterminados |
| `WMIFilters` | Filtro WMI: nombre, autor, consultas, horas, los GPO que lo usan |
| `Affected` | Mitad de GPO y usuario o equipo al que se aplica (o al que excluye una entrada de denegación), con el vínculo, la cadena de grupos que lo concede, la estimación del filtro WMI y la confirmación del host |
| `Changes` | Atributo de un GPO, de un contenedor que lo vincula (`gPLink`, `gPOptions`) o de un filtro WMI, a partir de los metadatos de replicación: cuándo cambió por última vez, su versión y el controlador de dominio de origen |
| `Settings` | Registro de `parse-file group-policy` de una carpeta de GPO de SYSVOL, de la caché de directiva de grupo de un equipo o de la directiva local, con el nombre del GPO y etiquetas |
| `Files` | Archivo de esas carpetas, con su tamaño, sus horas tal como se encontraron y su SHA-256 |
| `AppliedOnHosts` | GPO que un equipo recopilado indica como aplicado o denegado, para el equipo o para un usuario |
| `Orphans` | GUID de GPO encontrado en una fuente pero ausente en otra |
| `TransactionLogs` | Archivo del conjunto de registros de transacciones que está junto a la base de datos |
| `TransactionLogHits` | GUID de GPO encontrado en un registro de transacciones |
| `Problems` | Problema encontrado: el estado de la base de datos, registros que faltan, registros dañados, archivos ilegibles |

## Flujo de trabajo de investigación { #investigation-workflow }

1. Lea primero `GPO-Problems`. A una base de datos en estado de apagado incorrecto (dirty shutdown) le pueden faltar
   sus cambios más recientes: consulte [Una base de datos sucia](#a-dirty-database).
2. En `GPOs`, ordene por `Created`, `Changed` y las columnas `*Changed` para encontrar los GPO nuevos y los
   modificados recientemente. Lea `Tags`: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` y `NoSysvolFolder` merecen un examen.
3. En `Changes`, siga los atributos importantes (`gPLink` de un contenedor, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) junto con el controlador de dominio en el que se hizo cada
   cambio.
4. En `Permissions`, busque filas `UnexpectedEditor`: cuentas que pueden modificar un GPO pero no son los editores
   predeterminados.
5. En `Settings`, filtre por las etiquetas `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` y `DefenderPolicy`, y compare
   `Changed` con las horas de `Changes`.
6. En `Orphans` y `TransactionLogHits`, busque GPO que solo conocen SYSVOL, un equipo o los registros de
   transacciones.
7. En `Affected`, vea a quién se aplica un GPO y confírmelo después con `HostEvidence` y
   `AppliedOnHosts`, y con los registros de eventos de directiva de grupo de los equipos (analizados con
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Genere una [súper línea de tiempo](super-timeline.md) para situar la creación de GPO, los cambios de vínculos y
   los cambios de elementos de preferencias entre las demás evidencias.

## Límites de la interpretación { #interpretation-limits }

- La pertenencia a grupos, el estado de las cuentas y los vínculos son los de la copia de la base de datos, no los
  del momento en que se aplicó un GPO.
- Los metadatos de replicación solo dan el último cambio de cada atributo, con su versión (cuántas veces cambió).
- Los sitios de los equipos no se registran en la partición de dominio: los vínculos de sitio se enumeran pero no
  se resuelven, por lo que un GPO vinculado a un sitio no tiene filas en `Affected`.
- El procesamiento de bucle invertido no se resuelve. Una configuración de bucle invertido recibe la etiqueta
  `Loopback` en `Settings`.
- Los filtros WMI solo se estiman a partir del objeto de equipo para consultas sencillas sobre
  `Win32_OperatingSystem` y `Win32_ComputerSystem`; el resultado lo indica, y los usuarios obtienen `Unknown`.
  Una estimación `Fail` conserva su fila.
- El filtrado de seguridad modela la cuenta, sus grupos (anidados, el grupo principal), Everyone,
  Authenticated Users y, para los controladores de dominio, ENTERPRISE DOMAIN CONTROLLERS y los grupos BUILTIN del
  dominio. Los SID asociados a la sesión de inicio de sesión (INTERACTIVE, NETWORK, This Organization) no se modelan.
- Los clientes normalmente solo procesan las extensiones del lado cliente que nombran las listas de extensiones del
  GPO en AD; un GPO cuya carpeta de SYSVOL contiene configuración para una extensión que no figura en ellas puede no
  haberse ejecutado nunca. Las evidencias de los hosts y los registros de eventos de directiva de grupo deciden.
- Un controlador de dominio que es catálogo global también contiene copias de solo lectura de los demás dominios del
  bosque, únicamente con los atributos del conjunto de atributos parcial. Sus GPO, contenedores y vínculos se
  enumeran con `PartialReplica` establecido, pero no se comparan con SYSVOL ni con los equipos, y sus usuarios y
  equipos no se resuelven. Analice cada dominio con la base de datos de uno de sus propios controladores de dominio.
- Cada dominio tiene su propia Default Domain Policy y su propia Default Domain Controllers Policy, con los mismos
  GUID en todos los dominios, por lo que las carpetas de GPO y las entradas de los equipos se asocian por dominio y
  GUID. `SYSVOL\domain\Policies` se toma como el dominio del propio controlador de dominio;
  `SYSVOL\<domain>\Policies` y el `sysvol\<domain>\Policies` de la caché indican el dominio. La entrada de un equipo
  toma su dominio del `DSPath` del GPO, de su ruta de SYSVOL o de su vínculo y, si no, del DN del propio equipo. Las
  entradas de dominios que la base de datos no contiene por completo se enumeran en `AppliedOnHosts` como
  `Other domain (not analyzed)`; no se cuentan y no se consideran huérfanas.

## Una base de datos sucia { #a-dirty-database }

Es posible que los últimos cambios de directiva de grupo solo figuren en los registros. Juntei busca primero en las carpetas que indica el Registro del controlador de dominio (`NTDS\Parameters`) y después junto a `ntds.dit` (normalmente en `Windows\NTDS`). Si no encuentra una configuración de Registro que corresponda a la base de datos, también puede usar `Windows\Logs`. Los reproduce en memoria sin modificar las evidencias. Si no es seguro reproducirlos o se usa `--no-log-replay`, Juntei lee las páginas originales. En ambos casos busca los GUID de los GPO en los registros. Un GUID por sí solo no demuestra que una transacción se haya confirmado.

Para obtener una copia coherente, recupere una copia de la carpeta completa en un equipo Windows. No ejecute nunca
esto sobre las evidencias originales:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

El segundo volcado del encabezado debe indicar `State: Clean Shutdown`. Después, ejecute `gpo-analysis` sobre la
copia recuperada. Si no se recopilaron los registros, los cambios que solo ellos contenían se pierden para este
método.

## En auto-parse y super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) ejecuta `gpo-analysis` en cada equipo recopilado que contiene un
`ntds.dit`, con `--hosts` apuntando a todas las evidencias, de modo que cada equipo recopilado confirma lo que se
aplicó. Las tablas están en `LateralMovement` como `GPO-<Table>.csv` (JSON en `LateralMovement/GPO/`), junto con
`GPO-logs.txt`. [`super-timeline`](super-timeline.md) etiqueta la creación y el cambio de GPO y de filtros WMI y el
último cambio de cada atributo. Las ediciones de preferencias y el procesamiento de directivas de grupo de cada
equipo proceden de los archivos de directiva de grupo y del estado de las directivas en el Registro, que
`auto-parse` también analiza en cada equipo.
