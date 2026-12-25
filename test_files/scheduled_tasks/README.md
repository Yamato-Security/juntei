# Scheduled task test files

Task Scheduler 2.0 task definitions in the layout Windows keeps them in
(`C/Windows/System32/Tasks/<folder>/<task name>`, no extension), and Task Scheduler 1.0 `.job`
files in theirs (`C/Windows/Tasks/<task name>.job`).

| Folder | Source | License | What it holds |
| --- | --- | --- | --- |
| `museum/Win10/` | [DFIRArtifactMuseum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), commit b26e860e0168a47870da9ce8e7681b87691c7ab7, `Windows/ScheduledTasks/Win10/APTSimulatorVM/`: Windows 10 after an APT Simulator run. 13 of its 202 task files, unmodified | MIT, `museum/LICENSE` | The `GameOver` task APT Simulator registers (mimikatz every five minutes), Google and OneDrive update tasks and built-in tasks chosen for their triggers and actions: WNF state, registration, boot, logon, event, idle and session state triggers, an end boundary with an offset, COM handlers with data, a group as the principal, working directories, a hidden task, a disabled task and maintenance settings |
| `museum/Server2022/` | The same repository, `Windows/ScheduledTasks/Server2022/APTSimulatorVM/`: Windows Server 2022. Both of its task files, unmodified | MIT, `museum/LICENSE` | `GameOver` and `falshupdate22` (a hidden PowerShell window every two minutes) |
| `synthetic/` | Written by `make_synthetic.py` (`python3 make_synthetic.py`; the same bytes on every run) | RPL-1.5, like Juntei | See below. Every name, account and address is invented (`host01`, `analyst`, `example.com`) |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso), commit 34d63daad1beee52006f93de75ff17934700e3af, `test_data/wintask.job`, unmodified and moved into a `Windows/Tasks` folder | Apache-2.0, `plaso/LICENSE` | A `.job` file written by Windows 7: the Google Update task, with a daily trigger that repeats every hour, a last run time and plaso's expected values in `tests/parsers/winjob.py` |
| `synthetic_jobs/` | Written by `make_synthetic_jobs.py` (`python3 make_synthetic_jobs.py`; the same bytes on every run), following [MS-TSCH] section 2.4 | RPL-1.5, like Juntei | See below. Every name and account is invented (`host01`, `analyst`) |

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

The synthetic files under `synthetic_jobs/C/Windows/Tasks/`:

| File | What it holds |
| --- | --- |
| `Everything.job` | Every field of the format once (Windows 7): retry and idle settings, a high priority, a maximum run time, exit code 1, every task flag but `DISABLED` and one undefined bit, a last run time, the application name, parameters, working directory, author and a comment with non-ASCII characters, user data, reserved data with a start error, nine triggers (every type, two `MONTHLYDOW` triggers with the first and the last week, an end date with `KILL_AT_DURATION_END`, a disabled trigger) and a job signature |
| `Running.job` | Windows 7: status `SCHED_S_TASK_RUNNING`, one running instance, no reserved data, a last run at 23:59:58.999 and a job signature |
| `NeverRan.job` | Windows Vista: status `SCHED_S_TASK_HAS_NOT_RUN`, no last run time, `DELETE_WHEN_DONE` and a trigger in 2030 |
| `Terminated.job` | Windows 10: status `SCHED_S_TASK_TERMINATED`, exit code `0xC000013A`, an idle priority and an encoded PowerShell command every 15 minutes |
| `Disabled.job` | Windows 8: the `DISABLED` flag, status `SCHED_S_TASK_DISABLED`, exit code `SCHED_E_ACCOUNT_INFORMATION_NOT_SET`, start error `SCHED_E_SERVICE_NOT_RUNNING` and a realtime priority |
| `At1.job` | Windows Vista: an `at` job with weekly and monthly triggers, a working directory and a last run at 02:00:00.010 |
| `At2.job` | Windows 8.1: an `at`-style task; `../System32/Tasks/At2` is its task XML, as Windows 8 and later keep both |
| `Unknown.job` | Values the specification does not have: product version `0x0B00`, file version 2, status `0x00041399`, priority 0, a weekday that is not the date's, trigger type 9 with a size of 32 and non-zero reserved fields, and week 6 |
| `BadOffsets.job` | An application name offset inside the fixed-length section and a trigger offset past the end of the file |
| `Shifted.job` | Four bytes between the running instance count and the strings, with an application name offset of 74 |
| `LongString.job` | A comment that claims 32,767 characters in a 226-byte file |
| `TriggerCount.job` | A trigger count of 500 with two triggers |
| `ManyTriggers.job` | 300 triggers (more than the 256 that are decoded) |
| `TruncatedHeader.job` | The first 40 bytes of `Everything.job` |
| `TruncatedTrigger.job` | `Everything.job` cut 20 bytes into its third trigger |
| `BadValues.job` | Priority `0x60`, month 13 in the last run time, an author without its NUL character, a comment with an unpaired surrogate, reserved data of 4 bytes, a trigger dated 29 February 2023 at 25:61 with `HAS_END_DATE` and no end date, and 10 bytes after the triggers that are not a signature |
| `Exported.job` | Task XML saved with a `.job` name |
| `Empty.job`, `Zeros.job` | An empty file and 256 NUL bytes |
| `SA.DAT`, `desktop.ini` | The Task Scheduler service's state file and the folder's shell settings, which are not task files |

`synthetic_jobs/exports/renamed-job.bin` is `Running.job` under another name, for `-f`.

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

A second script reads the `.job` files with Python's `struct` module, written from [MS-TSCH]
section 2.4 alone, and takes the `SCHED_*` names from Microsoft's list of Task Scheduler error and
success constants. It does not share code with Juntei. It reads every field of the fixed-length
section, the last run time and whether its weekday matches, the running instance count, the five
strings, the user and reserved data, every value of every trigger (with the days, weeks and
months of each type) and the signature, from the application name offset and the trigger offset
when they are in the file, as Juntei does. Compared with `parse-file scheduled-tasks -t jsonl -f`
on the 18 files of `plaso/` and `synthetic_jobs/` with `.job` content (`renamed-job.bin`
included), it reads the same values in all 3,181 fields, and the CSV holds the same values as the
JSON (792 cells). On 3,000 copies of `Everything.job`, `Running.job` and `wintask.job` with random
bytes changed, inserted or cut off (written for the comparison, not kept), the two readings agree
on all 280,413 fields of the 2,952 copies that still hold a task. For `wintask.job` the
values also match plaso's expectations: last run 2013-08-24 12:42:00.112, a daily trigger from
2013-07-12 15:42 without an end date, the author `Brian` and no working directory.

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
9f7cee1b79a240e2f837e27b1bc50e9e3d9d7b99f1a866f9cfdd18f7927245ac  plaso/C/Windows/Tasks/wintask.job
907e6883e924cb3c6504913f159f5869fc86e32494bd044f009aafc8c5851bc8  synthetic_jobs/C/Windows/System32/Tasks/At2
bc3622b2ba637f9e2a126644166a0f6c4e52715d6cddc7aeb5a92148ce1d0794  synthetic_jobs/C/Windows/Tasks/At1.job
eee4008a086e1315f607262ce1c1ca5b3988ad4e22345a5fb22ad54130d356d3  synthetic_jobs/C/Windows/Tasks/At2.job
baa5a5a9b128b4da80b51bcd04a5a59747bf98353b82c858275a4c85c464ba71  synthetic_jobs/C/Windows/Tasks/BadOffsets.job
9777de1cb04ca6283a4b1e65f81caac741745d6640a46510e0c4d362334d0b1f  synthetic_jobs/C/Windows/Tasks/BadValues.job
650e8487930dc8070fddfc09339cae3ba1517e357518761b0d15282028b37eef  synthetic_jobs/C/Windows/Tasks/Disabled.job
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic_jobs/C/Windows/Tasks/Empty.job
a38188984fada5c6be0dc1af2891b5c0bf8c6d2c73e96284e344203dc6b88a13  synthetic_jobs/C/Windows/Tasks/Everything.job
4f67aac9066ec40542e7088490c65d2d7301432c20b8d2020d1d4f95408a38dc  synthetic_jobs/C/Windows/Tasks/Exported.job
95219b8daf64887ba289f4fb4d67abefb4b63e02ac41b90e488ee1f3dcb8414a  synthetic_jobs/C/Windows/Tasks/LongString.job
8c91d06c158f6ffe87e259e5ba356e65868150f92ed5f2e32746171c640cb083  synthetic_jobs/C/Windows/Tasks/ManyTriggers.job
0adc5d14b03b51a39a07cad45a009320b23ee5441b2b5cda49281abad782b65b  synthetic_jobs/C/Windows/Tasks/NeverRan.job
9454ce150a6f3f111414384cdb1b6d803f8a211ad2db78c09d57f74b6cb4c83c  synthetic_jobs/C/Windows/Tasks/Running.job
645a100a4ce8e4ca297523a9f67462f63436786a61626f56b84f8b28b0962d8b  synthetic_jobs/C/Windows/Tasks/SA.DAT
3fbfddff9149354c3a808eb2e0225014233786ff379a75af76340d2d1901186d  synthetic_jobs/C/Windows/Tasks/Shifted.job
c90ae329818e81aa28149fe93fcebeb9e00aafab7bf071f3c7ea4c5b444b48f6  synthetic_jobs/C/Windows/Tasks/Terminated.job
d4b47e0bb99d7749fda48b03c02bf2f37c9a488d667ad5ce508aec5c82463c12  synthetic_jobs/C/Windows/Tasks/TriggerCount.job
246adffd241ffc5057771ddfe6a237726427d88172428048640c3896edb96125  synthetic_jobs/C/Windows/Tasks/TruncatedHeader.job
078148deebd4e084d5b3f460c5ccf6199d336a9762503bb093ca24808e4b6044  synthetic_jobs/C/Windows/Tasks/TruncatedTrigger.job
fc3121283982672cfb1b34d466d1b7a177a3336c321d985f792bf8703dc9695a  synthetic_jobs/C/Windows/Tasks/Unknown.job
5341e6b2646979a70e57653007a1f310169421ec9bdd9f1a5648f75ade005af1  synthetic_jobs/C/Windows/Tasks/Zeros.job
8f56bd4becfbc71c5e68e7f57d9275a45ea192ba959e9917fa2bddc5b64523c8  synthetic_jobs/C/Windows/Tasks/desktop.ini
9454ce150a6f3f111414384cdb1b6d803f8a211ad2db78c09d57f74b6cb4c83c  synthetic_jobs/exports/renamed-job.bin
```
