# Directivas de grupo en Active Directory { #group-policy-in-active-directory }

## Cómo se almacena la directiva de grupo { #how-group-policy-is-stored }

Un objeto de directiva de grupo (GPO) tiene dos partes:

- el **contenedor de directiva de grupo** (GPC), un objeto `groupPolicyContainer` de la partición de dominio de
  Active Directory, bajo `CN=Policies,CN=System,<domain>`. Contiene el nombre del GPO (su GUID), su nombre para
  mostrar, su estado (`flags`: 1 deshabilita la configuración de usuario, 2 la configuración de equipo), su versión
  (`versionNumber`: la versión de usuario en los 16 bits altos, la versión de equipo en los 16 bits
  bajos), las extensiones del lado cliente que necesita cada mitad (`gPCMachineExtensionNames`,
  `gPCUserExtensionNames`), su filtro WMI (`gPCWQLFilter`) y sus permisos;
- la **plantilla de directiva de grupo** (GPT), una carpeta `Policies\{GUID}\` de SYSVOL, replicada en todos los
  controladores de dominio. Contiene `GPT.INI` (la misma versión) y la configuración: `Registry.pol`, scripts, la
  plantilla de seguridad `GptTmpl.inf`, archivos XML de las preferencias de directiva de grupo (Group Policy
  Preferences, GPP) y paquetes de instalación de software.

Un GPO no hace nada hasta que se vincula. El atributo `gPLink` de un dominio, una OU o un sitio enumera sus GPO
como entradas `[LDAP://<GPO DN>;<options>]`: la opción 1 deshabilita un vínculo y la opción 2 lo exige. La última
entrada tiene el orden de vínculos 1, la máxima prioridad. `gPOptions` con el valor 1 en un contenedor bloquea la
herencia: los vínculos de los contenedores superiores dejan de aplicarse, salvo los exigidos. Un equipo o un usuario
está en el ámbito de los vínculos de su dominio y de cada OU por encima de él; el cliente de directiva de grupo no
lee los vínculos de los contenedores `CN=` como `CN=Users` y `CN=Computers`.

Un GPO que está en el ámbito solo se aplica a una cuenta si sus permisos conceden a esa cuenta tanto **Leer** (Read)
como el derecho extendido **Aplicar directiva de grupo** (Apply Group Policy), lo que constituye el filtrado de
seguridad, y, si tiene un filtro WMI, si todas las consultas del filtro devuelven algo en el equipo. De forma
predeterminada, Authenticated Users tiene ambos derechos, y Domain Admins, Enterprise Admins y SYSTEM pueden
modificar el GPO.

<span class="evidence-strength">Mejor conclusión:</span> la base de datos indica qué GPO existían, cómo estaban
vinculados, a quién podían aplicarse, quién podía modificarlos y cuándo cambió por última vez cada atributo, en el
momento de la copia. Muestra qué cuentas estaban en el ámbito según estas reglas; que un GPO llegara a ejecutarse en
un equipo lo demuestran las evidencias del propio equipo.

## Qué registran los equipos { #what-the-computers-record }

Cada equipo registra el resultado de su último procesamiento de directivas de grupo en su hive `SOFTWARE`, bajo
`Microsoft\Windows\CurrentVersion\Group Policy`:

| Clave | Qué contiene |
|---|---|
| `State\Machine` y `State\<user SID>` | El DN y el sitio de la cuenta en el último procesamiento, y su inicio y fin (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Cada GPO procesado: su GUID, nombre para mostrar, versión y vínculo, y si lo denegó el filtrado de seguridad (`AccessDenied`) o su filtro WMI (`WQLFilterPass`) |
| `History\{CSE}\<n>` y `Shadow\{CSE}\<n>` | Los GPO que cada extensión del lado cliente aplicó al equipo |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | Lo mismo para un usuario |

La caché de directiva de grupo (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
conserva copias de las carpetas de GPO que aplicó un equipo, y `C:\Windows\System32\GroupPolicy\` contiene la
directiva local. Juntei las lee igual que SYSVOL. La
[guía de archivos de directiva de grupo y estado de las directivas en el Registro](group-policy.md) describe estas
claves y archivos; `gpo-analysis` los lee con los mismos analizadores. Su equivalente en los registros de eventos
es el registro
`Microsoft-Windows-GroupPolicy/Operational`: los eventos 5312 y 5313 enumeran los GPO aplicados y los filtrados con
el motivo, como `Denied (WMI Filter)` o `Denied (Security)`. Analícelo con
[Hayabusa](https://github.com/Yamato-Security/hayabusa); `gpo-analysis` no lee registros de eventos.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

La carpeta de la base de datos puede ser otra (su ruta está en el hive `SYSTEM` del controlador de dominio, en
`Services\NTDS\Parameters`). Recopile la carpeta completa: la base de datos está abierta mientras el controlador de
dominio está en funcionamiento, y sus cambios más recientes solo están en los registros de transacciones hasta que
se escriben en la base de datos. Recopile SYSVOL del mismo controlador de dominio y, de los demás equipos, sus hives
`SOFTWARE` y `NTUSER.DAT` con sus registros de transacciones y su carpeta `System32\GroupPolicy`. Para una copia
cuyos registros no se reprodujeron, consulte [Una base de datos sucia](../commands/gpo-analysis.md#a-dirty-database).

La misma clave indica las carpetas de los registros de transacciones (`Database log files path`) y del punto de control (`DSA Working Directory`), que pueden estar en otro volumen. Recopílelas también. Si la colección contiene el hive `SYSTEM`, Juntei encuentra allí los registros.

## Lectura de las tablas { #reading-the-tables }

### GPOs { #gpos }

- `Domain` es el dominio del GPO. `PartialReplica` marca la copia de solo lectura que un catálogo global tiene del
  GPO de otro dominio: se enumera, pero sus recuentos y sus columnas de SYSVOL y de hosts quedan vacíos (consulte
  los límites de la interpretación de [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` y `ComputerVersion` tal como los almacena AD. Una mitad cuya
  versión es 0 no tiene configuración para el cliente (`HalfEmpty` cuenta las cuentas que quedan fuera por ello).
- `MachineExtensions` y `UserExtensions` nombran las extensiones del lado cliente que necesitan las mitades. Un
  cliente normalmente solo ejecuta esas.
- `Created` y `Changed` son `whenCreated` y `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` y `NameChanged` son el último cambio de cada atributo según los
  metadatos de replicación; `LastChangeDC` es el controlador de dominio que hizo el más reciente de ellos.
- `Links` cuenta los vínculos habilitados y `LinkedTo` enumera todos los vínculos. `InScopeUsers` e
  `InScopeComputers` cuentan las cuentas que están bajo los vínculos; `AffectedUsers` y `AffectedComputers`, las
  cuentas a las que se aplica el GPO. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` y
  `HalfEmpty` cuentan las demás; `WMI-FilterPass`, `WMI-FilterFail` y `WMI-FilterUnknown`, las
  estimaciones del filtro WMI.
- Con SYSVOL: `SysvolFolder`, `SysvolVersion` (con sus mitades) y `VersionMismatch`; una versión de
  `GPT.INI` distinta de la de AD puede significar que SYSVOL se modificó sin las herramientas de directiva de grupo.
  `UnregisteredExtensions` enumera las extensiones que necesita el contenido de SYSVOL y que AD no incluye.
- Con equipos recopilados: `CacheVersions` (la versión de la caché de cada equipo),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` y `HostVersions`; `HostVersionDiffers` cuenta los
  equipos que aplicaron una versión distinta de la de AD, lo que ayuda a fechar un cambio.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Links { #links }

Una fila por entrada de `gPLink`, en el orden almacenado (`Position`). `LinkOrder` es el orden que muestra la GPMC
(1 = la máxima prioridad, la última entrada). Además, `LinkEnabled`, `Enforced`, `BlockInheritance` (el
`gPOptions` del contenedor) y `Applies`, que indica si el cliente usa el vínculo: los vínculos en contenedores
eliminados o en contenedores `CN=`, los vínculos deshabilitados y los vínculos a GPO que faltan o están eliminados
no se aplican, y los vínculos de sitio no se pueden determinar sin conexión. `DuplicateLink` marca un GPO que vuelve
a aparecer en el mismo `gPLink` (solo cuenta su primera entrada). `PartialReplica` marca un vínculo en un
contenedor de la copia de otro dominio que tiene un catálogo global, o a un GPO de esa copia, que no se analiza; un
vínculo a un GPO de un dominio que la base de datos no contiene tiene como destino `GPO of another domain`.
`LinksChanged`, `LinksChangedOn` y `LinksVersion` son el último cambio del `gPLink` del contenedor;
`BlockInheritanceChanged`, el de su `gPOptions`.

### Permissions { #permissions }

Una fila por entrada de la DACL, en orden, y otra para el propietario. `ApplyGroupPolicy` y `Read` indican si la
entrada concede los derechos que necesita el filtrado de seguridad; `CanEdit` y `EditRights`, si permite a la cuenta
o al grupo de la entrada modificar el GPO (escribir, crear, eliminar, cambiar los permisos o el propietario).
`UnexpectedEditor` marca un editor distinto de Domain Admins, Enterprise Admins, SYSTEM y CREATOR OWNER, o un
propietario distinto de estos, del grupo Administrators, de Group Policy Creator Owners y de sus miembros. Las
entradas marcadas como `Inherit only` no se aplican al propio GPO. Modificar la configuración de un GPO también
requiere acceso de escritura a su carpeta de SYSVOL, que la base de datos no registra.

### Affected { #affected }

Una fila por mitad de GPO y cuenta: la configuración de equipo para los equipos y la configuración de usuario para
los usuarios. `Status` es `Applies`, o `Denied (Apply Group Policy)` o `Denied (Read)` cuando una entrada de
denegación excluye la cuenta (las cuentas a las que simplemente no se conceden los derechos solo se cuentan).
`Precedence` ordena los GPO que se aplican a la cuenta (el 1 prevalece en los conflictos). `Link`, `LinkOrder`,
`LinkEnforced`, `Inheritance` y `AllLinks` indican cómo llega el GPO a la cuenta; `AllowedBy` y `AllowedChain`,
qué cuenta o grupo concede Aplicar directiva de grupo y a través de qué grupos, por ejemplo
`alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult` es `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` o `No WMI filter`, y `WMI-FilterBasis` enumera los valores
comparados. `HostEvidence` es `Confirmed applied`, `Denied on host (security filtering)`,
`Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`,
`Not in the host's applied list` o `No host evidence`, con `HostVersion` y `HostVersionStatus` frente a
`AD-Version`.

### Changes { #changes }

Una fila por atributo de un GPO, de un contenedor que lo vincula (solo `gPLink` y `gPOptions`) o de un filtro WMI.
`Version` cuenta los cambios del atributo (1: no ha cambiado desde que se estableció). `Changed` y
`OriginatingDC` indican cuándo y dónde se hizo el último cambio. `InvocationState` es `retired` cuando el
controlador de dominio ha recibido desde entonces un nuevo identificador de invocación (tras una restauración o la
reversión a una instantánea de máquina virtual), con `InvocationRetiredTime`.

### Settings y Files { #settings-and-files }

`Settings` contiene los registros de `parse-file group-policy` de cada carpeta de GPO, con las mismas columnas
(consulte [Archivos de directiva de grupo](group-policy.md#files)), precedidas de `Host` (el equipo de una caché o
de una directiva local) y `GPO` (el nombre del GPO en AD), y seguidas de `Tags`. `RecordType` indica qué se leyó:
`Preference` (con el elemento en `Section` y, para una tarea, `Command` y `Parameters`), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata`, etc. `Changed` es la hora del último cambio de un elemento
de preferencia, en UTC según MS-GPPREF. `Tags` nombran lo que es una configuración (`ImmediateTask`,
`ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`, `UserRight`,
`GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`, `CredentialSetting`,
`RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`); no dicen nada de la intención. `Files` enumera todos los
archivos de las carpetas, con `Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` o
`Local policy on <computer>`), su SHA-256, las horas de la copia recopilada y las etiquetas `ExecutableOrScript` y
`SoftwareInstallation`; para las horas NTFS propias de los archivos, use la `$MFT` del volumen.

### AppliedOnHosts, Orphans y los registros de transacciones { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` tiene una fila por GPO de las listas de un equipo, a partir de los registros de
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`), con el
`Domain` del GPO, la versión aplicada frente a la de AD, el vínculo, el sitio del equipo, la hora de
la última escritura de la clave y las horas del último procesamiento. `InAD` es `Yes`, `Deleted`, `No` o, para un
GPO de un dominio que la base de datos no contiene por completo, `Other domain (not analyzed)`. `Orphans` enumera,
con el `Domain` del GPO, `SYSVOL folder without a GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`,
`Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`, `Applied on a host but not in ntds.dit` y
`In a host's Group Policy cache but not in ntds.dit`. En el caso de un GPO malicioso, una fila así puede ser la única
evidencia. `TransactionLogHits` cuenta cada GUID de GPO en cada registro de transacciones, en UTF-16 y en ASCII;
para un GUID que `ntds.dit` no tiene, el objeto del GPO puede existir solo en el registro no reproducido.

## Precauciones para el analista { #analyst-cautions }

- Las tablas reflejan la copia de la base de datos. Las pertenencias a grupos eliminadas, los vínculos anteriores y
  los valores anteriores han desaparecido; los metadatos de replicación solo conservan el último cambio de cada
  atributo.
- El reloj de un controlador de dominio y el retraso de replicación afectan a todas las horas del directorio.
  `OriginatingDC` nombra el controlador de dominio en el que se hizo un cambio, no la cuenta que lo hizo; eso sí
  puede indicarlo el registro de eventos Security (evento 5136 con la auditoría de cambios del directorio
  habilitada).
- `Affected` estima el ámbito sin conexión. Los sitios, el procesamiento de bucle invertido, la selección de
  destinatarios de nivel de elemento y la mayoría de los filtros WMI no se pueden determinar, y un equipo que estaba
  apagado o sin conexión no aplicó nada.
- Los valores `cpassword` de GPP están cifrados con una clave que publicó Microsoft (MS14-025): trate cualquier
  fila con `cpassword` como una credencial expuesta, sea cual sea la fecha.
- Los GPO eliminados permanecen en `CN=Deleted Objects` con pocos atributos hasta que se purgan; su carpeta de
  SYSVOL suele eliminarse con ellos.
