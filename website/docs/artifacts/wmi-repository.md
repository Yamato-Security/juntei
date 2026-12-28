# WMI Repository { #wmi-repository }

**Which event would trigger a stored command or script, and what would it run?**

Windows Management Instrumentation (WMI) lets an administrator arrange for an action when a condition occurs. For example, a service change might cause a message to be logged. Windows can keep the subscription after a restart. Check the condition, action and account together before deciding whether it is expected.

**An indexed subscription does not prove it was enabled or ever ran.**

## Collect a consistent copy { #collection }

Keep the data file, index and all available mappings from the same computer and snapshot together. One usable mapping is required. A backup from another time can point at different pages. Work on a copy without rebuilding the repository.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Parse with Juntei { #parsing }

Use `-d` for recursive discovery or `-f` for one data file. Specify `--computer` only if the input belongs to one known host. With `-t` and no `-o` the records go to stdout. The default with an output file is CSV. JSONL is convenient for scripts containing line breaks.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Follow a subscription { #subscriptions }

Start with `Binding` rows. Within the same host and source file, match `FilterRecordID` and `ConsumerRecordID` to `RecordID`. The filter defines what Windows would watch. The consumer defines the action. The watched namespace can differ from the namespace storing the subscription.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Field |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

A missing, remote, ambiguous or unsupported reference keeps its original text. A missing target can mean incomplete collection. Do not join records on a similar name or across separate copies.

An administrator group may be recorded instead of an individual creator. The creator, the account that would run an action and the logged-on user can all differ.

Compare the action with the expected software inventory. Look for registration in the WMI Activity log or Sysmon events 19–21. To establish execution, look separately for process creation, such as Security 4688 or Sysmon 1. Treat all script text as untrusted.

## Output fields { #fields }

| Field | How to read it |
| --- | --- |
| `RecordType`, `State` | Row kind and decoding state. A class describes a structure. An instance holds values. |
| `Comp`, `CompSource` | Host and the source of its name. Automatic parsing records the host discovery method. An unknown host stays blank. |
| `User`, `UserSource`, `CreatorSID` | The creator SID and its well-known label when available. An unresolved SID stays numeric. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Namespace, its lookup basis and the full child path for a namespace entry. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Namespace security descriptor owner and discretionary permissions in recorded order. Access masks are numeric WMI rights. The original bytes remain in the properties. |
| `Class`, `SuperClass`, `Name` | Class, parent class and the instance’s name when present. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | The event source, query dialect, condition and access restriction supplied by the filter. |
| `ExecutablePath`, `CommandLineTemplate` | The executable and command template as stored. Arguments may contain substitutions. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Script engine, referenced script file and inline content. A filename alone does not include that file’s contents. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Original filter and consumer paths and whether to preserve the security context. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Resolution of each endpoint and the matching local record ID when unique. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Header times in UTC. They are not creation times. See [Timeline behavior](#timeline-behavior). |
| `Properties` | Declared property types for classes or typed values for instances. CSV stores the same object as JSON in a cell. `CIMObjectOffset` points into a data region. Embedded objects are not recursively decoded. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Relative source path and the companion filenames in the same folder. The newest usable mapping generation is selected. |
| `IndexKey`, `IndexPage`, `RecordID` | Index path, logical index page and object identity (logical object page plus entry ID). Use the source file as part of the identity. |
| `LogicalPage`, `Offset`, `Size` | Logical object page, physical byte offset of the first fragment and indexed length in bytes. Later pages may be noncontiguous. |
| `Problems` | Read or decoding errors. Inspect these before treating a missing value as evidence of absence. |

## Timeline behavior { #timeline-behavior }

The header times are not the times an object was created or changed. In tests on Windows 11, each class and instance written while the WMI service was running received the time the service opened the repository, plus 100 nanoseconds per write. An object created days after the service started showed the start time. `InstanceTime2UTC` repeats `ClassTimeUTC` of the instance’s class.

`ClassTimeUTC` and `InstanceTime1UTC` show only that Windows last wrote the object at or after that time. `super-timeline` therefore leaves WMI rows off the timeline and counts them as untimed. To date a registration, use the WMI Activity log or Sysmon events 19–21.

## Coverage and limits { #limits }

Juntei keeps each object map with its own index map. If copies of the same generation disagree, it prefers a complete pair, then the pair with the most decoded records. It tries an older generation only if it cannot decode any object in the newer one. A mapping file that cannot be read also makes the inventory incomplete, because its generation is unknown and it may be the newest. Check `MappingFile` and `Problems` to see which copy was used and why.

Juntei checks timestamps, creator SIDs and namespace permissions when comparing copies. With the same record count and number of problems, it prefers the copy with more fully resolved bindings, then more resolved endpoints. If the scores still match, it uses the first filename in sort order and reports the tie.

`Indexed` means reachable through the selected index. `IndexWithWarnings` signals a repository problem. `Partial` retains usable fields. `Undecoded` identifies a problem with an input or object. These states do not distinguish currently active from deleted subscriptions.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) separately searches raw data for selected strings that may survive deletion. A repository rebuild or page reuse may remove old evidence. Neither approach enumerates live WMI providers.

The reader supports the Vista-era 2.2 layout with 64-character identifiers. It does not support the older XP layout. Limits on index traversal and decoded data grow with the size of the repository files, so a large server repository is read in full. Inheritance depth is also limited. Any limit that is reached is reported in the output.

Tested on Windows 7, Windows 10 22H2, Windows 11 and Windows Server 2016 and 2019.

## Further Details { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI Repository](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
