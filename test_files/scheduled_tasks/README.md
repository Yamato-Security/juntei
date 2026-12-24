# Scheduled task test files

Task Scheduler 2.0 task definitions in the layout Windows keeps them in
(`C/Windows/System32/Tasks/<folder>/<task name>`, no extension).

| Folder | Source | License | What it holds |
| --- | --- | --- | --- |
| `museum/Win10/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), commit b26e860e0168a47870da9ce8e7681b87691c7ab7, `Windows/ScheduledTasks/Win10/APTSimulatorVM/`: Windows 10 after an APT Simulator run. 13 of its 202 task files, unmodified | MIT, `museum/LICENSE` | The `GameOver` task APT Simulator registers (mimikatz every five minutes), Google and OneDrive update tasks and built-in tasks chosen for their triggers and actions: WNF state, registration, boot, logon, event, idle and session state triggers, an end boundary with an offset, COM handlers with data, a group as the principal, working directories, a hidden task, a disabled task and maintenance settings |
| `museum/Server2022/` | The same repository, `Windows/ScheduledTasks/Server2022/APTSimulatorVM/`: Windows Server 2022. Both of its task files, unmodified | MIT, `museum/LICENSE` | `GameOver` and `falshupdate22` (a hidden PowerShell window every two minutes) |
| `synthetic/` | Written by `make_synthetic.py` (`python3 make_synthetic.py`; the same bytes on every run) | RPL-1.5, like Juntei | See below. Every name, account and address is invented (`host01`, `analyst`, `example.com`) |

The synthetic files under `synthetic/C/Windows/System32/Tasks/`:

| File | What it holds |
| --- | --- |
| `Everything` | Every element of the schema once, in UTF-16LE with a byte order mark: all registration details, every trigger type (four calendar schedules, a WNF state trigger and an event trigger with value queries and a suppressed query), repetition, delays, a time limit, boundaries in local time, UTC and with offsets, one principal with required privileges, every setting (with `MaintenanceSettings` and `Volatile`), the task's `Data` and all four action types (a COM handler whose data is XML, and an e-mail with header fields and an attachment) |
| `Updater` | A hidden task registered with a password that runs an encoded PowerShell command every five minutes; its registration date has an offset |
| `Folder/Contexts` | Two principals; the actions' `Context` chooses the second. Two actions |
| `Folder/Renamed Export` | A `schtasks /query /xml` export in UTF-8 without a byte order mark, copied in under another name (its URI is not its path), disabled, with `INTERACTIVE` (`S-1-5-4`) as its group and no registration date |
| `Unknown` | Elements, attributes and namespaces the schema does not have, a repeated element, an unknown trigger and action type, an action without a command and one without a class ID, a date and a boundary that are not dates, `Enabled` set to `maybe` and a `Context` that names no principal |
| `NoActions` | An empty `Actions` element; a registration date in UTC with a fraction |
| `BigEndian` | `Updater` in UTF-16 big endian with a byte order mark |
| `Padded` | `Folder/Contexts` in UTF-16LE without a byte order mark, followed by 64 NUL bytes |
| `Truncated` | `Updater` cut inside its first action's arguments |
| `Malformed` | `Updater` with a mismatched end tag in its trigger |
| `Entities` | A document type declaration with an external entity, and an entity no declaration defines; neither may be expanded |
| `NotATask` | An event query list: XML, but not a task |
| `Empty` | An empty file |

`synthetic/exports/Updater.xml` is `Updater` outside a Tasks folder, for `-f`.

## Independent reading

A Python script written for this comparison reads every file with `xml.etree.ElementTree`
(`python3 -I`) and finds, for each task, the registration details, the `Enabled` and `Hidden`
settings with the schema's defaults, every setting, every trigger's values with the time zone
basis of its boundaries, the principal the actions' `Context` names and each action's values. It
does not share code with Juntei. Compared with `parse-file scheduled-tasks -t jsonl` it reads
the same values in all 204 task files of the museum's two machines (5,976 fields), and the
CSV holds the same values as the JSON (7,956 cells). In the synthetic files the only differences
are in `Unknown`: the script keeps the elements the schema does not have where it finds them,
and Juntei moves them to `UnknownXML`. ElementTree refuses `Empty`, `Entities`, `Malformed` and
`Truncated` (not well-formed), so the tests check those.

SHA-256:

```
cf0f60cfcaae9204cd34cc4c7b9a8c560f4109f66467f93551b71192174a2546  museum/Server2022/C/Windows/System32/Tasks/falshupdate22
a6c0a4c52656810ddf0456d659c694a824f6a1aba8e58571514abdcfd99b6962  museum/Server2022/C/Windows/System32/Tasks/GameOver
fbab477fa514aff5c16b7e5bdc4346827594e7b65bd5b283dfca96b1b30d15f6  museum/Win10/C/Windows/System32/Tasks/GameOver
b796f7e77e86b4627d8f99565f3104928c850f3d1364e35164696cc9146eef60  museum/Win10/C/Windows/System32/Tasks/GoogleUpdateTaskMachineCore{CF8953F0-7413-4BC6-94A3-B0282ACC3AE4}
94c8734a04adf82eb97e317e1dbddb701fbf5c67c47dcd85f4fb7246d0ab84ab  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/CertificateServicesClient/SystemTask
3e138da5499c1a44c3c3f4f428a7bd1c4d31925b32ff26179ed82b619ec8cccf  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/CertificateServicesClient/UserTask
a8d7d45acaa97697d925bc8eea021706e9c597e37477d89f66a35d1f20a703d5  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/Defrag/ScheduledDefrag
d93bfabc7029718b562c5a6db093e710ded1267c79af2863b081b72e3a552b82  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/Device Information/Device
a223d066146a54f12bdceeadbac44b2bf37f98769b09522738a06439f07c3288  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/Maintenance/WinSAT
c899a87185397331ea961b6035e551409c1d11bf5322d27ac2fbc668cd615163  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/NetTrace/GatherNetworkInfo
de13139b283f93ce086186001d3e95e80d8d0f43ab6c385e86fef47b80c0dda3  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/PushToInstall/LoginCheck
511b65bab143f04d2c3515b0e0c0e3d223738445c9907864ef965c987fe4afa1  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/RemoteAssistance/RemoteAssistanceTask
1125c2f93e33e9399bb8bd85d2f5dab05ce163651fdd4ec53397444e43b41f42  museum/Win10/C/Windows/System32/Tasks/Microsoft/Windows/WindowsColorSystem/Calibration Loader
24267c0c2de0c270f500652168dd72fd35b8eb041dff7a3b2f1c70c47f93c749  museum/Win10/C/Windows/System32/Tasks/Microsoft/XblGameSave/XblGameSaveTask
8f15c905244c64a2cc04e36b1a2b01dc78e6f9ecaf0c9ff3230fc09e754b2869  museum/Win10/C/Windows/System32/Tasks/OneDrive Standalone Update Task-S-1-5-21-2212929841-2730996645-2649195864-1000
9701ee8747d8ec9887f2152af30d063f6bfc6ddba05d60a97754e0f8c731ff5e  synthetic/C/Windows/System32/Tasks/BigEndian
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/C/Windows/System32/Tasks/Empty
98a5ac82ab8190e3e16841e76632733ba83bb1c622c7bd288c4cc28e32724ae5  synthetic/C/Windows/System32/Tasks/Entities
ac09129b5936ec847350898b98eb3480ea8f982f76f003cf1f5c46fe27e38f85  synthetic/C/Windows/System32/Tasks/Everything
c9a0630cfcd06505fffb47c6af24f00f1d3a223d70b1bc08ad8fad12ea3bd66d  synthetic/C/Windows/System32/Tasks/Folder/Contexts
3d224080427a81d4aa48e44a44b4814fa1577764b530ca0b055b53a751018c6b  synthetic/C/Windows/System32/Tasks/Folder/Renamed Export
518c600298644696155780417a37b143a23d2fb093a3bd0963aa8493015e8efc  synthetic/C/Windows/System32/Tasks/Malformed
4e58b3f12c32ead00870622d68715b0c8bd89cbb84e32aca181a1d7bc7fd8001  synthetic/C/Windows/System32/Tasks/NoActions
00694da5b4af2c7e0275a53344721cb7c34ebc798828c4065335e6ba16644bcb  synthetic/C/Windows/System32/Tasks/NotATask
c55cb457d6d785ecf59007f48c1cec5f475fa57b22e68a88b0f9e199e2872828  synthetic/C/Windows/System32/Tasks/Padded
10d7a657b79f1f5d0f6cede54fa07c94737a9fb71c92d7d449dea809b49649b4  synthetic/C/Windows/System32/Tasks/Truncated
2557dfa4876d8fd3c90f71ac8e8e9598f32425b8f9716a2315a5bf2ae55d7562  synthetic/C/Windows/System32/Tasks/Unknown
79699ab6dc2953d5c8e1ecd2c92f5521078cd32b16d9471410c31b8fd0a75d07  synthetic/C/Windows/System32/Tasks/Updater
79699ab6dc2953d5c8e1ecd2c92f5521078cd32b16d9471410c31b8fd0a75d07  synthetic/exports/Updater.xml
```
