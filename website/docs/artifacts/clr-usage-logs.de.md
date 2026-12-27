# .NET-CLR-Nutzungsprotokolle { #net-clr-usage-logs }

## Was das Protokoll aufzeichnet { #what-the-log-records }

Die Laufzeitumgebung von .NET Framework 4 (die CLR) führt für jedes Programm, das sie ausführt, ein kleines
Textprotokoll, damit Auto NGen, die [Aufgabe für native Images](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
native Images der Bibliotheken kompilieren kann, die Programme verwenden. Das Protokoll ist nach der Image-Datei des
Programms benannt und liegt im Profil des Kontos, unter dem das Programm lief:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

Seine Zeilen listen die Bindungskontexte und die Assemblys aus dem globalen Assemblycache (GAC) auf, die das Programm
geladen hat:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** deklariert einen Bindungskontext und die Nummer, über die die anderen Zeilen auf ihn verweisen. Das
  Protokoll eines Desktopprogramms beginnt mit `fusion`/`GAC` (0) und `WinRT`/`NotApp` (1).
- **`3`** ist eine Assembly, die die Laufzeitumgebung aus ihrem nativen Image geladen hat, mit dem Pfad des Images.
- **`2`** ist eine Assembly, die ohne natives Image geladen wurde. Im Kontext `WinRT` ist es der Pfad einer
  Windows-Runtime-Metadatendatei.

Das Protokoll ist nach dem Prozess benannt, nicht nach dem .NET-Code: Ein natives Programm, das die
Laufzeitumgebung hostet, etwa `powershell.exe`, erhält ein Protokoll unter seinem eigenen Namen. Nicht aufgeführt
sind das Programm selbst, `mscorlib`, private DLLs, die aus dem Ordner des Programms oder mit `Assembly.LoadFrom`
geladen wurden, aus Bytes geladene Assemblys und kulturspezifische Ressourcenassemblys.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Ein .NET-Framework-Programm mit diesem
Image-Dateinamen lief unter dem Konto dieses Profils, und seine Laufzeitumgebung wurde mindestens einmal normal
beendet. Die Zeilen listen die GAC-Assemblys des Laufs auf, der die Datei zuletzt geschrieben hat. Das Protokoll
enthält keinen Pfad, keine Befehlszeile, keinen Hash und keine Zeit.

## Wann die Laufzeitumgebung ein Protokoll schreibt und löscht { #when-the-runtime-writes-and-deletes-a-log }

Diese Regeln stammen aus Tests unter Windows 11 (Version 26H2, ARM64) mit der `clr.dll` 4.8.10011.0 der
Laufzeitumgebung in ihren x64-, x86- und ARM64-Builds sowie aus dem Code dieses Builds.

- **Nur wenn die Laufzeitumgebung normal beendet wird.** Das Protokoll wird einmal geschrieben, wenn `Main`
  zurückkehrt oder das Programm `Environment.Exit` aufruft. Ein Programm, das mit einer unbehandelten Ausnahme oder
  mit `Environment.FailFast` endet oder zwangsweise beendet wird, schreibt kein Protokoll, und das Protokoll eines
  laufenden Programms erscheint erst, wenn es sich beendet.
- **Höchstens einmal alle 24 Stunden.** Beim Start und noch einmal vor dem Schreiben liest die Laufzeitumgebung die
  letzte Schreibzeit des vorhandenen Protokolls. Wurde das Protokoll vor weniger als 24 Stunden geschrieben, lässt
  der Lauf es unverändert.
- **Die ganze Datei wird ersetzt.** Ein späterer Lauf schreibt ein neues Protokoll über das alte. Die Datei behält
  ihre Erstellungszeit, und die Zeilen stammen nur vom letzten Lauf.
- **Nichts über 32 KiB.** Die Zeilen werden in einem Puffer von 32 KiB gehalten. Ein Lauf, dessen Zeilen nicht
  hineinpassen, schreibt überhaupt kein Protokoll. In den Tests schrieb ein Programm, das 440 GAC-Assemblys lud, ein
  Protokoll von 28.985 Bytes, und eines, das 500 lud, schrieb keines.
- **Auf diesem Build nur mit einem Registrierungswert.** Der getestete Build schreibt Protokolle nur, wenn der
  DWORD-Wert `AllowPotentiallyInsecureAutoNgenBehaviors` in `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` für 32-Bit-Programme) auf 1 steht. Ohne ihn wurde kein
  Protokoll geschrieben. Öffentliche Forschung aus dem Jahr 2021 beschreibt Protokolle auf Computern mit
  Standardeinstellungen, frühere Builds schrieben sie also ohne diesen Wert. Protokolle, die vor einem Update
  geschrieben wurden, bleiben erhalten, bis sie gelöscht werden. Seit wann die Laufzeitumgebung den Wert voraussetzt,
  wurde nicht getestet.
- **Weitere Einstellungen.** Die Laufzeiteinstellung `NGenAssemblyUsageLog` (ein Zeichenfolgenwert in
  `HKLM\SOFTWARE\Microsoft\.NETFramework` oder `HKCU\SOFTWARE\Microsoft\.NETFramework` oder die Umgebungsvariable
  `COMPlus_NGenAssemblyUsageLog`) ersetzt den Profilordner: Mit `C:\Temp\ulog` wurde das Protokoll nach
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs` geschrieben. Laut öffentlicher Forschung wird bei einem nicht
  vorhandenen Ordner gar kein Protokoll geschrieben. Laut dem Code der Laufzeitumgebung schalten auch der
  Richtlinienwert `OptimizeUsedBinaries` mit 0 in `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` und die
  Laufzeiteinstellung `UseLegacyJit` mit 1 die Protokollierung ab (nicht getestet).
- **Löschung nach 30 Tagen.** Laut dem Code von `NGenTask.exe`, das die geplanten Aufgaben
  `.NET Framework NGEN v4.0.30319` ausführen, liest die Aufgabe die Protokolle und löscht dann diejenigen, deren
  letzte Schreibzeit mehr als 30 Tage zurückliegt oder älter ist als die Anzahl von Tagen im Richtlinienwert
  `MinDaysInDisuse` unter `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. Sie verarbeitet
  entweder das Profil des Kontos, unter dem sie läuft, oder alle Profile auf dem Computer. Dies wurde nicht getestet.
  Ein älteres Protokoll bleibt erhalten, wenn die Aufgabe sein Profil nicht verarbeitet hat.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

Die Laufzeitumgebung schreibt unterhalb des Ordners `LOCALAPPDATA` des Prozesses, das Profil ist also das Konto,
unter dem das Programm lief. Der Ordner nennt die Laufzeitumgebung: `CLR_v4.0` für x64, `CLR_v4.0_32` für x86 und
`CLR_v4.0_ARM64` für ARM64. Unter ARM64-Windows lief ein AnyCPU- oder x64-Programm emuliert in der
x64-Laufzeitumgebung und schrieb nach `CLR_v4.0`, während das native ARM64-Windows PowerShell nach
`CLR_v4.0_ARM64` schrieb. Ein 32-Bit-Programm, das als SYSTEM läuft, schreibt in die `SysWOW64`-Kopie des
Systemprofils, weil Windows seine Dateizugriffe umleitet. Paketierte Apps legen ihre Protokolle unterhalb des Ordners
`AC` ihres Pakets ab (nicht getestet).

Sichern Sie die Ordner `AppData\Local\Microsoft\CLR_*` jedes Profils, einschließlich der System- und Dienstprofile.
Bei Verzeichniseingabe und mit `auto-parse` wird jede `.log`-Datei in einem `UsageLogs`-Ordner eines
`CLR_*`-Ordners gelesen, gleich in welchem Profil oder Ordner sie liegt. `ngen.log` neben `UsageLogs` ist das eigene
Protokoll der NGen-Aufgabe und wird nicht gelesen.

## Die Zeiten lesen { #reading-the-times }

Das Protokoll enthält keine Zeiten, und Juntei übernimmt keine aus dem Dateisystem. Lesen Sie die Zeiten der
Protokolldatei aus `$MFT` (`parse-ntfs mft`) und dem USN-Journal (`parse-ntfs usn-journal`):

- **Erstellungszeit:** die erste protokollierte normale Beendigung für diesen Programmnamen in diesem Ordner. Wurde
  das Protokoll gelöscht und neu geschrieben, etwa nachdem die NGen-Aufgabe es gelöscht hatte, ist es der erste Lauf
  danach.
- **Letzte Änderungszeit:** der Lauf, der die aktuellen Zeilen geschrieben hat, mindestens 24 Stunden nach dem
  Schreibvorgang davor.
- **Läufe dazwischen:** Läufe innerhalb von 24 Stunden nach einem Schreibvorgang, abnormal beendete Läufe und Läufe,
  die zu viele Assemblys geladen haben, hinterlassen keine Spur in der Datei. Liegen Erstellungs- und Änderungszeit
  weniger als eine Sekunde auseinander, hat nur ein protokollierter Lauf die Datei geschrieben.
- **Die Zeit ist das Ende des Laufs.** Die Laufzeitumgebung schreibt das Protokoll, wenn das Programm beendet wird.
  Das Programm wurde also früher gestartet, Sekunden oder auch Tage zuvor.
- **USN-Journal-Datensätze** der Datei zeigen, wann sie erstellt und neu geschrieben wurde, solange das Journal sie
  noch enthält, auch Schreibvorgänge, die ihre aktuellen Zeiten nicht mehr zeigen.

Die Zugriffszeit ist keine Ausführungszeit.

## Hinweise für die Analyse { #analyst-cautions }

- **Der Name ist nur ein Image-Dateiname.** Eine umbenannte Kopie erhält ein Protokoll unter ihrem neuen Namen, und
  gleichnamige Programme aus verschiedenen Ordnern teilen sich ein Protokoll. Das Protokoll enthält keinen Pfad und
  keinen Hash.
- **Das Profil ist das Konto, nicht die Person.** Dienste und geplante Aufgaben, die als SYSTEM, LocalService oder
  NetworkService laufen, schreiben in die Profile dieser Konten. Ein unter einem anderen Benutzer gestartetes Programm
  schreibt in das Profil dieses Benutzers.
- **Ein fehlendes Protokoll beweist wenig.** Das Programm verwendet vielleicht nicht .NET Framework, wurde
  zwangsweise beendet oder ist abgestürzt, lief innerhalb von 24 Stunden nach einem früheren protokollierten Lauf, hat
  zu viele Assemblys geladen oder lief auf einem Build, der Protokolle nur mit
  `AllowPotentiallyInsecureAutoNgenBehaviors` schreibt. Die NGen-Aufgabe, ein Benutzer oder ein Bereinigungstool kann
  das Protokoll gelöscht haben, und die oben genannten Einstellungen der Laufzeitumgebung können die Protokollierung
  abschalten.
- **Die Zeilen stammen vom letzten protokollierten Lauf.** Frühere Läufe haben möglicherweise andere Assemblys
  geladen.
- **Auch Windows-eigene Programme schreiben Protokolle.** Protokolle von .NET-Programmen und -Hosts, die mit Windows
  ausgeliefert werden, etwa `powershell.exe.log`, sind häufig.
- **Die Protokolle können verändert werden.** Jedes ist eine Textdatei im eigenen Profil des Kontos.

## Mit Juntei parsen { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV ist das Standarddateiformat. Mit `-t csv`, `-t json` oder `-t jsonl` ohne `-o` werden Datensätze auf stdout
ausgegeben. Ohne beide Optionen erscheint nur eine Zusammenfassung: die Protokolle, Assembly-Zeilen, Laufzeitordner,
Benutzer und Programme. Mit `-C` überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird niemals über eine der
Eingabedateien geschrieben, auch nicht mit `-C`.

Juntei schreibt einen Datensatz pro Protokoll, in Pfadreihenfolge. Ein Protokoll ist ein Datensatz des Laufs, der es
zuletzt geschrieben hat: Der Dateiname liefert das Programm, die Ordner liefern den Benutzer und die
Laufzeitumgebung. Seine Zeilen werden zu Listen. Ein Datensatz pro Zeile würde Programm und Benutzer in jeder
Ausgabezeile wiederholen und ein Programm, das viele Assemblys lädt, wie viele Ereignisse aussehen lassen.

Mit `-f` wird jede Datei als Nutzungsprotokoll gelesen. Der Benutzer wird aus den Ordnern oberhalb der Datei in ihrem
absoluten Pfad gelesen, sodass ein mit `-f` angegebenes Protokoll seinen Benutzer behält. Beschädigungen brechen den
Lauf nicht ab: Bei einer leeren Datei, einer Datei aus NUL-Bytes, einer abgeschnittenen letzten Zeile,
NUL-Auffüllung, UTF-16-Text oder einer Byte Order Mark (die die Laufzeitumgebung nicht schreibt), LF-Zeilenumbrüchen,
Bytes, die kein UTF-8 sind, unbekannten Zeilentypen, fehlerhaften Zeilen und Verweisen auf nicht deklarierte
Kontexte bleibt erhalten, was gelesen werden konnte, und `Problems` nennt, was nicht stimmte. Eine Datei wird bis zu
1 MiB gelesen.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `ExecutableName` | Der Dateiname des Protokolls ohne `.log`: der Image-Dateiname des Programms, etwa `powershell.exe`. |
| `User` | Das Konto, in dessen Profil das Protokoll liegt: der Ordnername unterhalb von `Users` oder `ServiceProfiles` oder `SYSTEM` für das Systemprofil (`SYSTEM (SysWOW64)` für dessen 32-Bit-Kopie). Leer, wenn das Protokoll nicht unterhalb von `AppData\Local` eines Profils liegt. |
| `UserSource` | `ProfilePath`, wenn `User` aus den Ordnern gelesen wurde, sonst leer. |
| `Package` | Der Paketordner des Protokolls einer paketierten App (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` oder `ARM64`: die Laufzeitumgebung, die in den Ordner schreibt. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` oder ein anderer `CLR_`-Ordnername. |
| `AssemblyCount` | Die Anzahl der Assembly-Zeilen (`2` und `3`). |
| `NativeImageCount` | Die Anzahl der aus nativen Images geladenen Assemblys (`3`-Zeilen). |
| `AssemblyNames` | Die einfachen Namen der Assemblys (oder der Name einer Metadatendatei), in der Reihenfolge des Protokolls. |
| `Assemblies` | Die Anzeigenamen der Assemblys (oder die Pfade von Metadatendateien), wie geschrieben. |
| `NativeImages` | Die Pfade der nativen Images aus den `3`-Zeilen. |
| `Contexts` | Die Bindungskontexte: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | Das Protokoll, relativ zum Eingabeverzeichnis. |
| `Problems` | Eine leere oder beschädigte Datei, eine andere Codierung, eine fehlerhafte Zeile, ein nicht deklarierter Kontext oder native Images einer anderen Architektur als der des Ordners. Nicht unterdrücken. |

Die CSV-Ausgabe verbindet die Listen mit `; `. In JSON und JSONL sind `AssemblyNames`, `NativeImages` und
`Problems` Listen von Zeichenfolgen, `Assemblies` ist eine Liste von Objekten mit `Line`, `Assembly`, `Name`,
`Version`, `Culture`, `PublicKeyToken`, `NativeImage` und `Context` (die Nummer des Kontexts), und `Contexts` ist
eine Liste von Objekten mit `Line`, `ID`, `Binder` und `Scope`. Leere Werte sind `null`.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `ProcessExecution/CLRUsageLogs.csv` (bzw. `.json`/`.jsonl`) und fügt sie
der kombinierten Zeitleiste `-j` hinzu. `super-timeline` erzeugt aus ihnen keine Ereignisse, weil die Protokolle
keine Zeiten enthalten; die Datensätze bleiben in den geparsten Eingabedaten erhalten. Um ein Protokoll in eine
Zeitleiste aufzunehmen, verwenden Sie die `$MFT`- und USN-Journal-Datensätze seiner Datei.

## Untersuchungsstrategie { #investigation-strategy }

1. Listen Sie die Programme nach Benutzer auf, und suchen Sie nach Namen, die keine Windows-eigenen .NET-Programme
   sind oder die unter einem unerwarteten Konto liefen.
2. Lesen Sie die Assembly-Namen: Sie zeigen, welche .NET-Bibliotheken ein Programm verwendet hat, etwa
   `System.Management.Automation` (die PowerShell-Engine), `System.DirectoryServices` oder `System.Net.Http`.
3. Ermitteln Sie mit `parse-ntfs mft` und `parse-ntfs usn-journal` die Erstellungs- und Änderungszeit jedes
   Protokolls und seine USN-Journal-Datensätze.
4. Vergleichen Sie die Namen mit [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) und
   Prozesserstellungsereignissen (Security 4688 oder Sysmon 1), um den Pfad des Programms und weitere
   Ausführungszeiten zu finden.

## Getestete Versionen { #tested-versions }

Die Tests verwenden Protokolle, die die Laufzeitumgebung auf einer Labor-VM mit Windows 11 Version 26H2 (Build 26300,
ARM64) und `clr.dll` 4.8.10011.0 geschrieben hat, für kleine Testprogramme mit erfundenen Namen und für Windows
PowerShell. Die Programme liefen aus einer WinRM-Sitzung, aus der Sitzung des angemeldeten Benutzers, von einer
Netzwerkfreigabe und aus `%TEMP%`, als SYSTEM, LocalService und NetworkService sowie in den x64-, x86- und
ARM64-Laufzeitumgebungen. Sie wurden normal und abnormal beendet, liefen innerhalb von und nach 24 Stunden erneut und
luden zwischen 3 und mehr als 500 GAC-Assemblys. Synthetische Protokolle decken beschädigte und konvertierte Dateien
sowie den Ordner einer paketierten App ab. Ein separater Python-Leser liefert in jedem Feld jedes Protokolls denselben
Wert. Siehe [Validierung](../resources/validation.md#net-clr-usage-logs).

## Weitere Informationen { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) und [BAM](bam.md): weitere Spuren von Programmausführungen
- [Master File Table ($MFT)](mft.md) und [USN-Journal](usn-journal.md): die Zeiten der Protokolldateien
- [Microsoft: Ngen.exe und die Aufgabe für native Images](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
