# .NET CLR 사용 로그 { #net-clr-usage-logs }

## 로그에 기록되는 내용 { #what-the-log-records }

.NET Framework 4 런타임(CLR)은 실행하는 프로그램마다 작은 텍스트 로그를 보관합니다. Auto NGen, 즉
[네이티브 이미지 작업](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)이
프로그램이 사용하는 라이브러리의 네이티브 이미지를 컴파일할 수 있도록 하기 위해서입니다. 로그는 프로그램의 이미지
파일 이름을 따서 이름이 붙고, 그 프로그램을 실행한 계정의 프로필에 보관됩니다.

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

로그의 줄에는 바인딩 컨텍스트와, 프로그램이 전역 어셈블리 캐시(GAC)에서 로드한 어셈블리가 나열됩니다.

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`**은 바인딩 컨텍스트와, 다른 줄이 그 컨텍스트를 가리킬 때 쓰는 번호를 선언합니다. 데스크톱 프로그램의 로그는
  `fusion`/`GAC`(0)와 `WinRT`/`NotApp`(1)으로 시작합니다.
- **`3`**은 런타임이 네이티브 이미지에서 로드한 어셈블리이며, 그 이미지의 경로가 함께 기록됩니다.
- **`2`**는 네이티브 이미지 없이 로드된 어셈블리입니다. `WinRT` 컨텍스트에서는 Windows 런타임 메타데이터 파일의
  경로입니다.

로그 이름은 .NET 코드가 아니라 프로세스를 따릅니다. `powershell.exe`처럼 런타임을 호스팅하는 네이티브 프로그램은
자신의 이름으로 로그를 얻습니다. 프로그램 자체, `mscorlib`, 프로그램 폴더에서 또는 `Assembly.LoadFrom`으로 로드한
개인 DLL, 바이트에서 로드한 어셈블리, 문화권별 리소스 어셈블리는 나열되지 않습니다.

<span class="evidence-strength">가장 타당한 결론:</span> 이 이미지 파일 이름을 가진 .NET Framework 프로그램이 이
프로필의 계정으로 적어도 한 번 실행되었고, 그 런타임이 정상적으로 종료되었습니다. 각 줄은 파일을 마지막으로 기록한
실행에서 로드된 GAC 어셈블리를 나열합니다. 로그에는 경로, 명령줄, 해시, 시간이 없습니다.

## 런타임이 로그를 기록하고 삭제하는 시점 { #when-the-runtime-writes-and-deletes-a-log }

다음 규칙은 Windows 11(버전 26H2, ARM64)에서 런타임의 `clr.dll` 4.8.10011.0의 x64, x86, ARM64 빌드로 수행한
테스트와 해당 빌드의 코드에서 얻은 것입니다.

- **런타임이 정상적으로 종료될 때만 기록됩니다.** 로그는 `Main`이 반환되거나 프로그램이 `Environment.Exit`를
  호출할 때 한 번 기록됩니다. 처리되지 않은 예외나 `Environment.FailFast`로 끝나거나 강제 종료된 프로그램은 로그를
  기록하지 않으며, 실행 중인 프로그램의 로그는 그 프로그램이 종료될 때 비로소 나타납니다.
- **24시간에 최대 한 번입니다.** 런타임은 시작할 때와 기록하기 직전에 기존 로그의 마지막 쓰기 시간을 읽습니다.
  로그가 기록된 지 24시간이 지나지 않았으면 그 실행은 로그를 변경하지 않습니다.
- **파일 전체가 교체됩니다.** 나중의 실행은 이전 로그 위에 새 로그를 씁니다. 파일의 생성 시간은 그대로 유지되며,
  줄은 가장 최근 실행의 것만 남습니다.
- **32 KiB를 넘으면 기록되지 않습니다.** 줄은 32 KiB 버퍼에 보관됩니다. 줄이 버퍼에 다 들어가지 않는 실행은 로그를
  전혀 기록하지 않습니다. 테스트에서 GAC 어셈블리 440개를 로드한 프로그램은 28,985바이트의 로그를 기록했고,
  500개를 로드한 프로그램은 로그를 기록하지 않았습니다.
- **이 빌드에서는 레지스트리 값이 있을 때만 기록됩니다.** 테스트한 빌드는
  `HKLM\SOFTWARE\Microsoft\.NETFramework`(32비트 프로그램은
  `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework`)의 DWORD 값
  `AllowPotentiallyInsecureAutoNgenBehaviors`가 1일 때만 로그를 기록합니다. 이 값이 없으면 로그가 기록되지
  않았습니다. 2021년의 공개 연구는 기본 설정의 컴퓨터에 있는 로그를 설명하므로, 이전 빌드는 이 값 없이도 로그를
  기록했습니다. 업데이트 전에 기록된 로그는 삭제될 때까지 남아 있습니다. 런타임이 언제부터 이 값을 요구했는지는
  테스트하지 않았습니다.
- **기타 설정.** 런타임 설정 `NGenAssemblyUsageLog`(`HKLM\SOFTWARE\Microsoft\.NETFramework` 또는
  `HKCU\SOFTWARE\Microsoft\.NETFramework`의 문자열 값, 또는 환경 변수 `COMPlus_NGenAssemblyUsageLog`)는 프로필
  폴더를 대신합니다. `C:\Temp\ulog`로 설정하자 로그가 `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`에
  기록되었습니다. 공개 연구에 따르면 존재하지 않는 폴더를 지정하면 로그가 전혀 기록되지 않습니다. 런타임의 코드에
  따르면 `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0`의 정책 값 `OptimizeUsedBinaries`를 0으로
  설정하거나 런타임 설정 `UseLegacyJit`를 1로 설정해도 로그 기록이 꺼집니다(테스트하지 않음).
- **30일 후에 삭제됩니다.** `.NET Framework NGEN v4.0.30319` 예약된 작업이 실행하는 `NGenTask.exe`의 코드에
  따르면, 이 작업은 로그를 읽은 뒤 마지막 쓰기 시간이 30일보다 오래된 로그, 또는
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`의 정책 값 `MinDaysInDisuse`에
  지정된 일수보다 오래된 로그를 삭제합니다. 처리 대상은 작업을 실행하는 계정의 프로필이거나 컴퓨터의 모든
  프로필입니다. 이 동작은 테스트하지 않았습니다. 작업이 해당 프로필을 처리하지 않았다면 오래된 로그도 남아 있습니다.

## 위치와 수집 { #location-and-collection }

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

런타임은 프로세스의 `LOCALAPPDATA` 폴더 아래에 기록하므로, 프로필은 프로그램을 실행한 계정을 나타냅니다. 폴더
이름은 런타임을 나타냅니다. x64는 `CLR_v4.0`, x86은 `CLR_v4.0_32`, ARM64는 `CLR_v4.0_ARM64`입니다. ARM64
Windows에서 AnyCPU 또는 x64 프로그램은 에뮬레이션되는 x64 런타임에서 실행되어 `CLR_v4.0`에 기록했고, 네이티브
ARM64 Windows PowerShell은 `CLR_v4.0_ARM64`에 기록했습니다. SYSTEM으로 실행되는 32비트 프로그램은 Windows가 파일
액세스를 리디렉션하기 때문에 시스템 프로필의 `SysWOW64` 사본에 기록합니다. 패키지 앱은 해당 패키지의 `AC` 폴더
아래에 로그를 보관합니다(테스트하지 않음).

시스템 프로필과 서비스 프로필을 포함해 모든 프로필의 `AppData\Local\Microsoft\CLR_*` 폴더를 수집하십시오.
디렉터리 입력과 `auto-parse`는 `CLR_*` 폴더의 `UsageLogs` 폴더에 있는 모든 `.log` 파일을, 어느 프로필이나
폴더에 있든 읽습니다. `UsageLogs` 옆에 있는 `ngen.log`는 NGen 작업 자체의 로그이므로 읽지 않습니다.

## 시간 해석 { #reading-the-times }

로그에는 시간이 없으며, Juntei는 파일 시스템에서도 시간을 가져오지 않습니다. 로그 파일의 시간은
`$MFT`(`parse-ntfs mft`)와 USN 저널(`parse-ntfs usn-journal`)에서 읽으십시오.

- **생성 시간:** 이 폴더에서 이 프로그램 이름으로 기록된 첫 정상 종료입니다. 예를 들어 NGen 작업이 로그를 삭제한
  뒤처럼 로그가 삭제되었다가 다시 기록되었다면, 그 이후의 첫 실행입니다.
- **마지막 수정 시간:** 현재 줄을 기록한 실행이며, 그 이전 기록으로부터 적어도 24시간 뒤입니다.
- **그 사이의 실행:** 기록 후 24시간 이내의 실행, 비정상적으로 끝난 실행, 어셈블리를 너무 많이 로드한 실행은
  파일에 흔적을 남기지 않습니다. 생성 시간과 수정 시간이 1초 이내로 차이 나면 파일을 기록한 실행은 한 번뿐입니다.
- **시간은 실행이 끝난 시점입니다.** 런타임은 프로그램이 종료될 때 로그를 기록하므로, 프로그램은 그보다 몇 초에서
  며칠 전에 시작되었습니다.
- 파일의 **USN 저널 레코드**는 저널에 남아 있는 동안 파일이 생성되고 다시 기록된 시간을 보여 주며, 현재 시간에는
  더 이상 나타나지 않는 기록도 포함합니다.

액세스 시간은 실행 시간이 아닙니다.

## 분석 시 주의 사항 { #analyst-cautions }

- **이름은 이미지 파일 이름일 뿐입니다.** 이름을 바꾼 사본은 새 이름으로 로그를 얻고, 서로 다른 폴더에 있는 같은
  이름의 프로그램은 로그 하나를 공유합니다. 로그에는 경로나 해시가 없습니다.
- **프로필은 사람이 아니라 계정을 나타냅니다.** SYSTEM, LocalService, NetworkService로 실행되는 서비스와 예약된
  작업은 해당 계정의 프로필에 기록합니다. 다른 사용자로 시작된 프로그램은 그 사용자의 프로필에 기록합니다.
- **로그가 없다는 것은 거의 아무것도 증명하지 않습니다.** 프로그램이 .NET Framework를 사용하지 않았거나, 강제
  종료되었거나 충돌했거나, 앞서 기록된 실행 후 24시간 이내에 실행되었거나, 어셈블리를 너무 많이 로드했거나,
  `AllowPotentiallyInsecureAutoNgenBehaviors`가 있을 때만 로그를 기록하는 빌드에서 실행되었을 수 있습니다. NGen
  작업, 사용자 또는 정리 도구가 로그를 삭제했을 수도 있으며, 위의 런타임 설정으로 로그 기록이 꺼질 수도 있습니다.
- **줄은 마지막으로 기록된 실행의 것입니다.** 이전 실행에서는 다른 어셈블리를 로드했을 수 있습니다.
- **Windows 자체 프로그램도 로그를 기록합니다.** `powershell.exe.log`처럼 Windows에 포함된 .NET 프로그램과
  호스트의 로그는 흔합니다.
- **로그는 변경될 수 있습니다.** 각 로그는 해당 계정 자신의 프로필에 있는 텍스트 파일입니다.

## Juntei로 파싱하기 { #parse-with-juntei }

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

기본 파일 형식은 CSV입니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를
stdout으로 출력합니다. 두 옵션 모두 없으면 요약만 표시합니다. 요약에는 로그, 어셈블리 줄, 런타임 폴더, 사용자,
프로그램이 표시됩니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. `-C`를 지정하더라도 출력이 입력 파일 위에
덮어쓰이는 일은 없습니다.

Juntei는 로그마다 레코드를 하나씩 경로 순서대로 기록합니다. 로그 하나는 그것을 마지막으로 기록한 실행에 대한
레코드 하나입니다. 파일 이름에서 프로그램을, 폴더에서 사용자와 런타임을 얻습니다. 로그의 줄은 목록이 됩니다.
줄마다 레코드를 하나씩 만들면 모든 행에 프로그램과 사용자가 반복되고, 어셈블리를 많이 로드하는 프로그램이 많은
이벤트처럼 보이게 됩니다.

`-f`를 사용하면 어떤 파일이든 사용 로그로 읽습니다. 사용자는 파일의 절대 경로에서 그 위에 있는 폴더로부터 읽으므로,
`-f`로 지정한 로그도 사용자를 유지합니다. 손상이 있어도 실행은 중단되지 않습니다. 빈 파일, NUL 바이트로만 된 파일,
잘린 마지막 줄, NUL 패딩, UTF-16 텍스트나 바이트 순서 표시(런타임은 둘 다 기록하지 않음), LF 줄 바꿈, UTF-8이
아닌 바이트, 알 수 없는 줄 유형, 형식이 잘못된 줄, 선언되지 않은 컨텍스트에 대한 참조가 있어도 읽을 수 있는 내용은
유지되며, `Problems`에 무엇이 잘못되었는지 표시됩니다. 파일은 1 MiB까지 읽습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `ExecutableName` | 로그의 파일 이름에서 `.log`를 뺀 것으로, `powershell.exe` 같은 프로그램의 이미지 파일 이름입니다. |
| `User` | 로그가 있는 프로필의 계정입니다. `Users` 또는 `ServiceProfiles` 아래의 폴더 이름이며, 시스템 프로필은 `SYSTEM`(그 32비트 사본은 `SYSTEM (SysWOW64)`)입니다. 로그가 프로필의 `AppData\Local` 아래에 없으면 비어 있습니다. |
| `UserSource` | `User`를 폴더에서 읽었으면 `ProfilePath`이고, 그렇지 않으면 비어 있습니다. |
| `Package` | 패키지 앱 로그의 패키지 폴더(`Packages\<package>\AC`)입니다. |
| `Architecture` | `x64`, `x86` 또는 `ARM64`이며, 해당 폴더에 기록하는 런타임입니다. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` 또는 다른 `CLR_` 폴더 이름입니다. |
| `AssemblyCount` | 어셈블리 줄(`2`와 `3`)의 수입니다. |
| `NativeImageCount` | 네이티브 이미지에서 로드된 어셈블리(`3` 줄)의 수입니다. |
| `AssemblyNames` | 어셈블리의 단순 이름(또는 메타데이터 파일의 이름)을 로그의 순서대로 나열한 것입니다. |
| `Assemblies` | 기록된 그대로의 어셈블리 표시 이름(또는 메타데이터 파일 경로)입니다. |
| `NativeImages` | `3` 줄의 네이티브 이미지 경로입니다. |
| `Contexts` | 바인딩 컨텍스트입니다: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | 입력 디렉터리 기준의 상대 경로로 나타낸 로그입니다. |
| `Problems` | 비어 있거나 손상된 파일, 다른 인코딩, 형식이 잘못된 줄, 선언되지 않은 컨텍스트, 또는 폴더와 다른 아키텍처의 네이티브 이미지입니다. 숨기지 마십시오. |

CSV는 목록을 `; `로 연결합니다. JSON과 JSONL에서 `AssemblyNames`, `NativeImages`, `Problems`는 문자열 목록이고,
`Assemblies`는 `Line`, `Assembly`, `Name`, `Version`, `Culture`, `PublicKeyToken`, `NativeImage`,
`Context`(컨텍스트 번호)를 가진 개체 목록이며, `Contexts`는 `Line`, `ID`, `Binder`, `Scope`를 가진 개체
목록입니다. 빈 값은 `null`입니다.

## 타임라인 동작 { #timeline-behavior }

`auto-parse`는 레코드를 `ProcessExecution/CLRUsageLogs.csv`(또는 `.json`/`.jsonl`)로 저장하고 결합된 `-j`
타임라인에 추가합니다. 로그에는 시간이 없으므로 `super-timeline`은 이 레코드로 이벤트를 만들지 않으며, 레코드는
파싱된 입력에 그대로 남습니다. 로그를 타임라인에 넣으려면 그 파일의 `$MFT` 및 USN 저널 레코드를 사용하십시오.

## 조사 전략 { #investigation-strategy }

1. 사용자별로 프로그램을 나열하고, Windows 자체의 .NET 프로그램이 아닌 이름이나 예상하지 못한 계정으로 실행된
   이름을 찾으십시오.
2. 어셈블리 이름을 읽으십시오. 어셈블리 이름은 `System.Management.Automation`(PowerShell 엔진),
   `System.DirectoryServices`, `System.Net.Http`처럼 프로그램이 사용한 .NET 라이브러리를 보여 줍니다.
3. `parse-ntfs mft`와 `parse-ntfs usn-journal`로 각 로그의 생성 시간과 수정 시간, USN 저널 레코드를 찾으십시오.
4. 이름을 [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) 및 프로세스 생성 이벤트(Security 4688
   또는 Sysmon 1)와 비교하여 프로그램의 경로와 다른 실행 시간을 찾으십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 Windows 11 버전 26H2(빌드 26300, ARM64) 실습용 VM에서 `clr.dll` 4.8.10011.0 런타임이 기록한 로그를
사용합니다. 대상은 가상의 이름을 붙인 작은 테스트 프로그램과 Windows PowerShell입니다. 프로그램은 WinRM 세션,
로그온한 사용자의 세션, 네트워크 공유, `%TEMP%`에서 실행했고, SYSTEM, LocalService, NetworkService로, 그리고
x64, x86, ARM64 런타임에서 실행했습니다. 정상 종료와 비정상 종료를 모두 포함하며, 24시간 이내와 24시간 이후에
다시 실행했고, GAC 어셈블리를 3개에서 500개 넘게까지 로드했습니다. 합성 로그는 손상된 파일과 변환된 파일, 패키지
앱의 폴더를 다룹니다. 별도로 작성한 Python 판독기는 모든 로그의 모든 필드에서 같은 값을 얻습니다.
[파서 검증](../resources/validation.md#net-clr-usage-logs)을 참조하십시오.

## 추가 정보 { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md): 프로그램 실행의 다른 흔적
- [마스터 파일 테이블 ($MFT)](mft.md) 및 [USN 저널](usn-journal.md): 로그 파일의 시간
- [Microsoft: Ngen.exe 및 네이티브 이미지 작업](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
