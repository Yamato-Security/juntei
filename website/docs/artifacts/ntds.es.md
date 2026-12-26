# Cuentas de Active Directory { #active-directory-accounts }

## Qué registra la base de datos { #what-the-database-records }

Un controlador de dominio guarda su copia de Active Directory en `ntds.dit`, una base de datos ESE. Cada objeto
del dominio es una fila de su `datatable`: usuarios, equipos, grupos, cuentas de servicio administradas, cuentas
de confianza y entidades de seguridad externas, que representan cuentas de otros dominios e identidades
conocidas. Un catálogo global contiene además una copia parcial de solo lectura de los demás dominios del bosque.
Las pertenencias a grupos son filas de `link_table`, una por cada valor del atributo `member` de cada grupo.

`parse-ese ntds` enumera todas las entidades de seguridad de la base de datos, incluidas las eliminadas, con:

- su identidad: nombre de cuenta, UPN, SID, RID, nombre distintivo y GUID del objeto
- el estado de su cuenta: los indicadores de `userAccountControl` por nombre, `adminCount`, el grupo principal,
  el ámbito y el tipo del grupo, los SPN y la delegación
- su descripción, su nombre de host y su sistema operativo
- sus horas: creación, modificación, establecimiento de la contraseña, los dos tipos de último inicio de sesión,
  última contraseña incorrecta, caducidad y eliminación
- sus pertenencias directas a grupos, por nombre y SID, con la hora en que se añadió cada una, y las pertenencias
  quitadas después, con la hora en que se quitaron

Responde a preguntas como estas: qué cuentas se crearon o eliminaron en torno a una intrusión, qué cuentas pueden
delegar, cuáles están marcadas como protegidas por `adminCount`, qué cuentas iniciaron sesión en este controlador
de dominio y cuándo, y a quién se añadió a un grupo privilegiado y cuándo.

Los hashes de contraseñas, los historiales de contraseñas, las claves de Kerberos, las contraseñas de confianza y
los demás secretos nunca se leen. Consulte [Secretos](#secrets).

## Ubicación y recopilación { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

La carpeta de la base de datos puede ser otra: el hive `SYSTEM` del controlador de dominio la indica en
`Services\NTDS\Parameters`, junto con las carpetas de sus registros de transacciones y de su punto de control,
que pueden estar en otro volumen. Recopile la carpeta completa con los registros. La base de datos está abierta
mientras el controlador de dominio está en funcionamiento, así que una copia tomada de una instantánea de volumen
suele estar sucia: sus cambios más recientes solo están en los registros. Juntei los reproduce en memoria como se
describe en [Reproducción de registros de ESE](../commands/ese-recover.md). Una copia de instalación desde medios
(`ntdsutil ifm`) ya es coherente.

La base de datos contiene todos los hashes de contraseñas del dominio, cifrados con una clave que se guarda en el
hive `SYSTEM`. Juntei nunca los lee, pero el archivo los sigue conteniendo: almacénelo y compártalo como la parte
más sensible de la evidencia.

Cada controlador de dominio tiene su propia copia. Los atributos replicados coinciden entre ellos cuando la
replicación se pone al día; los que no se replican, como `lastLogon` y `badPasswordTime`, difieren, así que
recopile todos los controladores de dominio cuando importen los inicios de sesión.

Una instancia de AD LDS (ADAM) guarda su directorio en `adamntds.dit`. Su esquema no tiene atributos de cuenta,
por lo que `parse-ese ntds` la notifica como no leída en lugar de enumerar sus objetos.

## Precauciones para el analista { #analyst-cautions }

- **Las horas no significan lo mismo.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` y `DeletionTime` se replican: todos los controladores de dominio tienen el mismo valor.
  `LastLogon` y `BadPasswordTime` son exclusivos de este controlador de dominio, y `Changed` es la última vez que
  este controlador de dominio escribió el objeto, también cuando se trata de un cambio replicado.
- **`LastLogonTimestamp` va con retraso.** Windows solo lo actualiza cuando el valor almacenado es más antiguo que
  `msDS-LogonTimeSyncInterval` (14 días de forma predeterminada, menos una parte aleatoria de hasta 5 días), por
  lo que puede ir hasta 14 días por detrás del último inicio de sesión. Sirve para encontrar cuentas inactivas, no
  para fechar un inicio de sesión.
- **Una hora vacía puede significar 0.** Windows escribe 0 para un inicio de sesión o una contraseña incorrecta
  que nunca se produjeron y para un `accountExpires` que nunca llega, lo que también significa
  0x7FFFFFFFFFFFFFFF. Juntei deja estos valores vacíos en lugar de escribir 1601 o 30828. Un `PasswordLastSet`
  de 0 significa que la contraseña nunca se estableció o que debe cambiarse en el siguiente inicio de sesión.
- **Los objetos eliminados pierden atributos.** Sin la Papelera de reciclaje de AD, un objeto eliminado se
  convierte en un tombstone (marca de exclusión) que solo conserva algunos atributos (entre ellos su SID, su
  nombre de cuenta y su último contenedor primario) y pierde sus pertenencias a grupos. Con la Papelera de
  reciclaje, un objeto eliminado conserva sus atributos durante la vigencia de los objetos eliminados (180 días de
  forma predeterminada) y después se convierte en un tombstone. Los tombstones se eliminan al terminar la vigencia
  de los tombstones (180 días de forma predeterminada). `Deleted` es `true` en ambos casos.
- **Una copia parcial está incompleta.** La copia de otro dominio que tiene un catálogo global solo contiene los
  atributos del conjunto de atributos parcial. De forma predeterminada, eso deja fuera `PasswordLastSet`,
  `LastLogon`, `BadPasswordTime`, `AdminCount` y el sistema operativo, y solo los grupos universales conservan
  sus miembros. `PartialReplica` marca estas entidades de seguridad; para el resto, lea un controlador de dominio
  del otro dominio.
- **Las horas de pertenencia requieren la replicación de valores vinculados.** Las pertenencias añadidas antes de
  que el bosque usara la replicación de valores vinculados (nivel funcional del bosque Windows Server 2003) no
  tienen horas. Una pertenencia quitada permanece en la base de datos hasta que termina la vigencia de los
  tombstones.
- **`adminCount` no se borra solo.** Se establece en 1 cuando una cuenta estuvo en un grupo protegido, y Windows
  no lo borra cuando la cuenta sale del grupo. Es una pista, no una pertenencia actual.
- **Una configuración de delegación es solo una configuración.** Indica lo que Kerberos permite para la cuenta, no
  que se usara la delegación. Busque su uso en los registros de eventos Security de los controladores de dominio
  (eventos 4769 y 4624).
- **Las pertenencias a grupos son directas.** No se expanden las pertenencias a través de grupos anidados ni el
  grupo principal: siga `MemberOf` hasta los registros de los grupos y lea `PrimaryGroup`.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV es el formato de archivo predeterminado. Con `-t json` o `-t jsonl` y sin `-o`, los registros se escriben en
stdout. Sin ninguna de las dos opciones, solo se muestra un resumen:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

El resumen también indica si se reprodujeron los registros y enumera las bases de datos de AD LDS, los archivos
que no son bases de datos de Active Directory y los problemas. Añada `-C` para sobrescribir una salida existente.
La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por entidad de seguridad, en el orden de la base de datos, base de datos por base de
datos. El tipo se deduce de las clases del objeto y, en las cuentas, de `userAccountControl`: un equipo con
`server_trust_account` es un controlador de dominio, y uno con `partial_secrets_account`, un controlador de
dominio de solo lectura; un usuario con `interdomain_trust_account` es una cuenta de confianza. Los objetos de
otras clases, como los contactos y los objetos `trustedDomain`, no son entidades de seguridad y se omiten.

Una base de datos que no se puede leer por completo conserva lo que se leyó: un archivo truncado o dañado da las
entidades de seguridad de las páginas que se pudieron leer, o un mensaje que explica por qué no es una base de
datos de Active Directory. Juntei nunca se detiene por daños.

## Campos de salida { #output-fields }

Las listas se unen con `|` en CSV y son matrices en JSON y JSONL. Las horas están en UTC, en formato RFC 3339.

| Campo | Interpretación |
|---|---|
| `Domain` | El nombre DNS del dominio al que pertenece la entidad de seguridad. Vacío para las entidades de seguridad conocidas de la partición de configuración. |
| `AccountName` | `sAMAccountName`. Las cuentas de equipo, las de servicio administradas y las de confianza terminan en `$`. Vacío para las entidades de seguridad externas. |
| `UserPrincipalName` | `userPrincipalName`, si está establecido. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` o `Foreign security principal`. |
| `ObjectClass` | La clase más específica del objeto, como `user`, `inetOrgPerson`, `computer` o `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | El identificador relativo del SID, para los SID con dos o más subautoridades. |
| `DistinguishedName` | El DN del objeto, construido a partir del árbol de la base de datos, con las comas y otros caracteres especiales escapados. El DN de un objeto eliminado está bajo `CN=Deleted Objects`, con `\0ADEL:<GUID>` en su nombre. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` para un objeto eliminado (`isDeleted`), ya sea un tombstone o uno que está en la Papelera de reciclaje. |
| `Enabled` | `false` cuando `userAccountControl` tiene `disabled`. Vacío para los grupos y las entidades de seguridad externas. |
| `UserAccountControlFlags` | Los indicadores de `userAccountControl` por nombre: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` y `use_aes_keys`. Los demás bits se escriben en hexadecimal. Windows calcula `locked_out` y `password_expired` cuando se consultan y no los mantiene actualizados en el valor almacenado. |
| `UserAccountControl` | El valor almacenado, como número. |
| `AdminCount` | `adminCount`: 1 cuando la cuenta está o estuvo en un grupo protegido. |
| `PrimaryGroupID` | `primaryGroupID`: el RID del grupo principal de la cuenta (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | El nombre del grupo principal, cuando la base de datos lo contiene. |
| `GroupType` | El ámbito y el tipo de un grupo: `builtin`, `global`, `domain_local` o `universal` (y `app_basic` o `app_query`), y después `security` o `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. Cualquier usuario del dominio puede pedir un ticket de servicio para una cuenta de usuario con un SPN. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` está establecido) y `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` está establecido). |
| `AllowedToDelegateTo` | Los servicios de la delegación restringida, tomados de `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Candidatos directos a la delegación basada en recursos en `msDS-AllowedToActOnBehalfOfOtherIdentity`, como `name (SID)` o SID. Juntei comprueba el derecho de acceso de control y las denegaciones directas aplicables. Los grupos y permisos condicionales pueden cambiar el acceso efectivo. |
| `Description` | `description`. |
| `HostName` | El `dNSHostName` de un equipo. |
| `OperatingSystem`, `OperatingSystemVersion` | Los atributos `operatingSystem` y `operatingSystemVersion` de un equipo, tal como los escribió el equipo por última vez. |
| `Created` | `whenCreated`: cuándo se creó el objeto, en el controlador de dominio que lo creó (segundos enteros). |
| `Changed` | `whenChanged`: la última vez que este controlador de dominio escribió el objeto (segundos enteros). |
| `PasswordLastSet` | `pwdLastSet`. Vacío para 0: nunca se estableció o debe cambiarse en el siguiente inicio de sesión. |
| `LastLogon` | `lastLogon`: el último inicio de sesión que atendió este controlador de dominio. No se replica. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: un último inicio de sesión replicado, con hasta 14 días de retraso. |
| `BadPasswordTime` | `badPasswordTime`: la última contraseña incorrecta probada en este controlador de dominio. No se replica. |
| `AccountExpiration` | `accountExpires`, cuando es una fecha. Vacío para 0 y para «nunca» (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Cuándo se eliminó el objeto: la hora que figura en los metadatos de replicación de su atributo `isDeleted`, del controlador de dominio donde se eliminó (segundos enteros). |
| `LastKnownParent` | El contenedor de un objeto eliminado antes de su eliminación. |
| `MemberOf`, `MemberOfSID` | Los grupos de los que la entidad de seguridad es ahora miembro directo, por nombre y SID. Los nombres tienen la forma `DOMAIN\name` para las entidades de seguridad del dominio y `BUILTIN\name` para los grupos integrados; las identidades conocidas aparecen como las muestra Windows. |
| `MemberOfAddedTime` | Para cada grupo de `MemberOf`, cuándo se añadió la pertenencia por última vez (los metadatos de replicación del valor de `member`). Vacío para una pertenencia añadida antes de la replicación de valores vinculados. |
| `RemovedFrom`, `RemovedFromSID` | Los grupos de los que se quitó la entidad de seguridad y cuyos valores quitados todavía conserva la base de datos. Un valor desactivado (`link_deactivetime`), que no aparece en ninguna muestra pública, también se incluye aquí. |
| `RemovedFromAddedTime` | Para cada grupo de `RemovedFrom`, cuándo se añadió la pertenencia por primera vez. |
| `RemovedFromTime` | Para cada grupo de `RemovedFrom`, cuándo se quitó la pertenencia. Vacío para un valor desactivado. |
| `Members`, `MemberSID` | Los miembros directos actuales de un grupo, por nombre y SID. Un miembro de otro dominio o una identidad conocida se almacena como entidad de seguridad externa: Juntei le da el nombre de la cuenta con el mismo SID cuando la base de datos la contiene (en la copia parcial de un catálogo global), su nombre conocido o, si no, su SID. |
| `PartialReplica` | `true` para una entidad de seguridad de la copia parcial de solo lectura de otro dominio que tiene un catálogo global. |
| `SourceDC` | El controlador de dominio al que pertenece esta base de datos. |
| `SourceFile` | La base de datos, relativa al directorio de entrada. |
| `Problems` | Un valor que no se pudo leer, como un descriptor de seguridad de delegación o unos metadatos de replicación dañados. No lo suprima. |

JSON y JSONL conservan los mismos campos: `RID`, `UserAccountControl`, `AdminCount` y
`PrimaryGroupID` son números, `Deleted`, `Enabled` y `PartialReplica` son booleanos, las listas son matrices y
los valores vacíos son `null`.

## Secretos { #secrets }

Juntei deja fuera las columnas de estos atributos en todas las tablas que lee y las vacía en todas las filas,
antes de decodificar ningún valor: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` y las
contraseñas de LAPS (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` y
`msLAPS-EncryptedDSRMPasswordHistory`). Las pruebas comprueban que ninguno de sus valores llega a la salida CSV,
JSON o JSONL ni al resumen.

## Análisis automático { #automatic-parsing }

`auto-parse` ejecuta `parse-ese ntds` en cada equipo recopilado que contiene un `ntds.dit` y guarda los
registros como `LateralMovement/NTDS.csv` (o `.json`/`.jsonl`), junto a las tablas `GPO-<Table>` de
[`gpo-analysis`](../commands/gpo-analysis.md). Cuando el hive `SYSTEM` del equipo indica una base de datos en
otro volumen de la recopilación, se lee esa base de datos. Con imágenes VHDX y E01, la base de datos y sus
registros se extraen antes del análisis.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`super-timeline` genera estos eventos para cada entidad de seguridad, con su nombre de cuenta como usuario (en las
cuentas), su DN como ruta y su tipo, dominio, SID, indicadores y delegación en los detalles:

| Evento | Origen |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, solo cuando es una fecha |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` y `BadPasswordTime` permanecen en los registros, pero no generan eventos. Una fecha de caducidad es un
plazo configurado, no un evento que haya ocurrido.

## Estrategia de investigación { #investigation-strategy }

1. Ordene por `Created` y `DeletionTime` en torno al incidente: cuentas creadas y eliminadas por un intruso y
   cuentas de equipo inesperadas (de forma predeterminada, cualquier usuario del dominio puede añadir diez).
2. Lea las horas de pertenencia de los grupos privilegiados (Domain Admins, Enterprise Admins, Administrators,
   Backup Operators, DnsAdmins y similares), tanto `MemberOfAddedTime` como las columnas `RemovedFrom`: una
   pertenencia de corta duración solo deja un valor quitado.
3. Revise la delegación: `unconstrained` fuera de los controladores de dominio, `protocol_transition` y
   `AllowedToActOnBehalfOf` en equipos, que un intruso puede establecer para hacerse con un equipo.
4. Revise las cuentas de usuario con `ServicePrincipalNames` (objetivos de Kerberoasting), `dont_require_preauth`
   (AS-REP roasting), `password_not_required` y `dont_expire_password`.
5. Compare `LastLogon` entre las bases de datos de los controladores de dominio y confirme los inicios de sesión
   con sus registros de eventos Security (4624, 4768 y 4769).
6. Correlacione los cambios de cuentas con los eventos 4720, 4726, 4728, 4732, 4756 y 4738 de los controladores
   de dominio, y con [Directivas de grupo en Active Directory](group-policy-ad.md) para los cambios de directiva
   hechos al mismo tiempo.

## Versiones probadas { #tested-versions }

Las pruebas incluyen dos bases de datos públicas: el controlador de dominio Windows Server 2012 R2 del DFIR
Artifact Museum (sucio, con su registro de transacciones) y el controlador de dominio del laboratorio GOAD de las
pruebas de dissect.database (Windows Server 2019, un catálogo global con una copia parcial de un dominio
secundario, tres relaciones de confianza, objetos eliminados y una pertenencia a un grupo quitada). Todas las
columnas de todas las entidades de seguridad de ambas, y de las muestras `large` y `fve` de dissect.database
(41 439 entidades de seguridad más), coinciden con una lectura independiente hecha con dissect.database, y el
lector ESE de impacket coteja las filas de `link_table`. También se prueban una base de datos de AD LDS y copias
dañadas. Consulte [Validación de analizadores](../resources/validation.md#active-directory-accounts).

Ninguna base de datos pública contiene delegación restringida o basada en recursos, una cuenta de servicio
administrada de grupo ni una cuenta con fecha de caducidad. Las pruebas unitarias cubren estos casos con
valores sintéticos.

## Más información { #further-details }

- [Directivas de grupo en Active Directory](group-policy-ad.md): los GPO de la misma base de datos
- [Reproducción de registros de ESE](../commands/ese-recover.md): cómo se encuentran y reproducen los registros de transacciones
- [Cuentas locales SAM](sam.md): cuentas locales de servidores miembro y estaciones de trabajo
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
