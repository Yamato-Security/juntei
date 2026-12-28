# Repositorio WMI { #wmi-repository }

**¿Qué evento activaría un comando o script guardado y qué se ejecutaría?**

Windows Management Instrumentation (WMI) permite al administrador definir una acción para cuando se cumpla una condición. Por ejemplo, un cambio de estado de un servicio puede generar un mensaje de registro. La suscripción puede persistir tras reiniciar. Compruebe juntos la condición, la acción y la cuenta para decidir si la configuración es normal.

**Una suscripción en el índice no prueba que estuviera activa o que se ejecutara.**

## Obtener una copia coherente { #collection }

Reúna el archivo de datos, el índice y los archivos de asignación de la misma instantánea del mismo equipo. Se necesita al menos una asignación legible. Una copia de otra fecha puede apuntar a páginas distintas. Analice una copia sin reconstruir el repositorio.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Analizar con Juntei { #parsing }

Use `-d` para buscar de forma recursiva o `-f` para un archivo. Indique `--computer` solo si los datos son de un único equipo conocido. Con `-t` sin `-o` se escribe en la salida estándar. El formato de archivo predeterminado es CSV. JSONL facilita el análisis de scripts con saltos de línea.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Seguir una suscripción { #subscriptions }

Empiece por las filas `Binding`. En el mismo equipo y archivo de origen, relacione `FilterRecordID` y `ConsumerRecordID` con sus respectivos `RecordID`. El filtro define qué se vigila y el consumidor indica la acción. El espacio de nombres vigilado puede diferir del que guarda la suscripción.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Campo |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Si falta una referencia o es remota, ambigua o incompatible, se conserva el texto original. La ausencia de un destino puede deberse a una adquisición incompleta. No vincule nombres similares ni registros de distintas copias.

El creador registrado puede ser un grupo de administradores. El creador, la cuenta de ejecución y el usuario con sesión iniciada pueden diferir.

Compare la acción con el inventario de software esperado. Busque el registro de la suscripción en WMI Activity o los eventos 19–21 de Sysmon. Confirme la ejecución por separado con eventos de creación de procesos como Security 4688 o Sysmon 1. Trate el texto de los scripts como contenido no confiable.

## Campos de salida { #fields }

| Campo | Interpretación |
| --- | --- |
| `RecordType`, `State` | Tipo de fila y estado de decodificación. La clase define la estructura y la instancia contiene valores. |
| `Comp`, `CompSource` | Equipo y origen de su nombre. El análisis automático indica cómo lo identificó. El campo queda vacío si se desconoce. |
| `User`, `UserSource`, `CreatorSID` | SID del creador y nombre conocido si existe. El SID sin resolver permanece en formato numérico. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Espacio de nombres, método de identificación y ruta completa del espacio secundario. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Propietario del descriptor de seguridad y permisos discrecionales en el orden registrado. Las máscaras expresan derechos WMI numéricos. Las propiedades conservan los bytes originales. |
| `Class`, `SuperClass`, `Name` | Clase, clase primaria y nombre de la instancia si lo hay. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Origen de eventos, lenguaje de consulta, condición y restricción de acceso del filtro. |
| `ExecutablePath`, `CommandLineTemplate` | Ejecutable y plantilla de comando guardados. Los argumentos pueden incluir sustituciones. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Motor de scripts, archivo de referencia y contenido en línea. El nombre de archivo por sí solo no aporta su contenido. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Rutas originales del filtro y del consumidor e indicación de si se mantiene el contexto de seguridad. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Estado de cada referencia e identificador local si hay una única coincidencia. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Horas de encabezado en UTC. No son horas de creación. Consulte [Comportamiento en la cronología](#timeline-behavior). |
| `Properties` | Tipos de propiedades declaradas o valores tipados de la instancia. CSV guarda el mismo objeto como JSON en una celda. `CIMObjectOffset` apunta a un desplazamiento en la región de datos. No se decodifican objetos anidados de forma recursiva. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Ruta relativa del origen y nombres de archivos asociados de la misma carpeta. Se elige la generación legible más reciente. |
| `IndexKey`, `IndexPage`, `RecordID` | Ruta del índice, página lógica del índice e identidad del objeto (página lógica e ID de entrada). Incluya el archivo de origen en la identificación. |
| `LogicalPage`, `Offset`, `Size` | Página lógica del objeto, desplazamiento físico del primer fragmento y longitud indexada en bytes. Las páginas siguientes pueden estar separadas. |
| `Problems` | Errores de lectura o decodificación. Revise estos errores antes de concluir que falta un valor. |

## Comportamiento en la cronología { #timeline-behavior }

Las horas de encabezado no indican cuándo se creó o modificó un objeto. En pruebas con Windows 11, cada clase e instancia escrita mientras el servicio WMI estaba en ejecución recibió la hora en que el servicio abrió el repositorio, más 100 nanosegundos por escritura. Un objeto creado días después del inicio del servicio mostraba la hora de inicio. `InstanceTime2UTC` repite el `ClassTimeUTC` de la clase de la instancia.

`ClassTimeUTC` e `InstanceTime1UTC` solo indican que Windows escribió el objeto por última vez en esa hora o después. Por eso `super-timeline` no coloca las filas de WMI en la cronología y las cuenta como registros sin fecha. Para fechar la creación de una suscripción, use WMI Activity o los eventos 19–21 de Sysmon.

## Alcance y límites { #limits }

Juntei usa juntos los mapas de objetos y de índice de un mismo archivo. Cuando difieren las copias de una misma generación, da prioridad a un par completo y después al que permita decodificar más registros. Solo prueba una generación anterior si no logra decodificar ningún objeto en la más reciente. Un archivo de mapa que no se puede leer también deja el inventario incompleto, porque se desconoce su generación y podría ser la más reciente. Consulte `MappingFile` y `Problems` para saber qué copia se usó y por qué.

Juntei comprueba las marcas de tiempo, los SID de los creadores y los permisos de los espacios de nombres. Si coinciden el número de registros y el de problemas, elige la copia con más vínculos resueltos por completo y, en segundo lugar, con más extremos resueltos. Si persiste el empate, elige el primer archivo por orden de nombre e informa del empate.

`Indexed` indica acceso desde el índice elegido. `IndexWithWarnings` indica un problema del repositorio. `Partial` conserva los campos legibles. `Undecoded` señala un problema con la entrada o el objeto. Estos estados no distinguen las suscripciones activas de las eliminadas.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) busca por separado cadenas que pueden persistir en los datos tras un borrado. Reconstruir el repositorio o reutilizar páginas puede eliminar rastros. Ninguno de los métodos enumera proveedores WMI en vivo.

Se admite el formato 2.2 de la época de Vista con identificadores de 64 caracteres. El formato antiguo de XP no es compatible. Los límites de recorrido del índice y de datos decodificados crecen con el tamaño de los archivos del repositorio, por lo que un repositorio de servidor grande se lee completo. La profundidad de herencia también está limitada. La salida informa de cualquier límite alcanzado.

Probado con datos de Windows 7, Windows 10 22H2, Windows 11 y Windows Server 2016 y 2019.

## Más información { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [Repositorio WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
