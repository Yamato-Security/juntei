# DPAPI 자격 증명 및 키 { #dpapi-credentials-and-keys }

## DPAPI가 보호하는 것 { #what-dpapi-protects }

DPAPI(Data Protection API)는 Windows와 많은 프로그램이 디스크에 비밀 정보를 보관하는 방식입니다. 자격 증명 관리자와 볼트에 저장된 암호, Wi-Fi 키, 예약된 작업의 암호, 그리고 Chromium 계열 브라우저가 저장된 암호와 쿠키를 암호화하는 데 쓰는 키가 여기에 해당합니다. 각 비밀 정보는 마스터 키로 암호화된 DPAPI "블롭(blob)"이며, 각 마스터 키는 그 소유자만 가진 정보로 암호화되어 저장됩니다. 사용자라면 사용자의 암호이고, 컴퓨터 자체의 비밀 정보라면 LSA 비밀 정보인 `DPAPI_SYSTEM`입니다.

`juntei parse-dpapi`는 이러한 파일을 함께 읽습니다. 블롭은 그것이 지정하는 마스터 키 없이는 거의 의미가 없기 때문입니다.

- **키가 전혀 없으면** 평문으로 저장된 내용을 보고합니다. 각 마스터 키의 버전, 알고리즘, 반복 횟수, 섹션과 우선 키인지 여부(및 그 만료 시점), 각 CREDHIST 항목의 알고리즘, 각 볼트 자격 증명의 스키마, 표시 이름, 마지막 쓰기 시간, 각 Wi-Fi 프로필의 네트워크 이름과 보안 방식, 각 브라우저의 키 유형, 그리고 모든 보호된 항목에 대해 어떤 마스터 키가 필요하며 그것이 누구의 키인지가 해당합니다.
- **암호, NT 해시, 도메인 백업 키, 마스터 키 또는 `DPAPI_SYSTEM`이 있으면** 마스터 키를 열고, CREDHIST 체인을 따라가 이전 암호로 만들어진 키까지 열며, 보호된 항목을 읽습니다. 각 자격 증명의 대상, 사용자 이름, 유형, 지속성, 마지막 쓰기 시간, 그리고 각 볼트 자격 증명의 대상과 사용자 이름이 해당합니다.
- **비밀 정보 자체**(암호, Wi-Fi 키, 브라우저 키, 마스터 키)는 `--reveal`을 지정한 경우에만 기록됩니다. 그렇지 않으면 출력에는 각 비밀 정보의 길이만 표시됩니다. [비밀 정보와 `--reveal`](#reveal)을 참조하십시오.

<span class="evidence-strength">가장 타당한 결론:</span> 이 계정이 이 대상의 자격 증명을 이 사용자 이름으로 저장했으며, 마지막으로 기록된 시간은 이 시간입니다. 또는 컴퓨터가 이 Wi-Fi 네트워크의 키를 저장했습니다. 저장된 자격 증명은 누군가가 그 프로필에서 그것을 저장했다는 사실을 보여 줄 뿐, 그것이 사용되었는지, 언제 사용되었는지는 보여 주지 않습니다.

## 파일과 각 파일이 증명하는 내용 { #files-and-what-each-proves }

| 레코드 | 파일 | 증명하는 내용 |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | 계정에 DPAPI 키가 있었다는 것, 그리고 어떤 키가 언제까지 우선 키였는지입니다. 키의 알고리즘으로 키를 만든 Windows 세대를 알 수 있습니다(Windows 7부터는 SHA-512와 AES-256, 그 이전에는 SHA-1 HMAC와 3DES). `DomainKey` 섹션이 있으면 도메인 계정입니다. `Preferred`의 만료 시점에서 90일을 빼면 현재 키가 만들어진 대략적인 시점입니다. |
| `MasterKey` | `Preferred` | 어떤 마스터 키가 현재 키이며 Windows가 언제 새 키를 만들지입니다. 만료 시점은 해당 키의 행에 보고됩니다. `-f`를 지정하면 이 파일이 지정하는 키를 같은 폴더에서 읽습니다. |
| `CredHist` | `Protect\CREDHIST` | 계정의 암호가 변경되었다는 것입니다. 이전 암호마다 항목이 하나씩 있습니다. 항목을 열면 그 이전 암호의 해시를 얻을 수 있으며, 이 해시로 아직 그 암호로 암호화되어 있는 마스터 키를 열 수 있습니다. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | 자격 증명 관리자 항목입니다. 저장된 원격 데스크톱, 네트워크 공유 및 기타 Windows 자격 증명(`cmdkey`, "내 자격 증명 기억")이며, SYSTEM의 프로필에서는 다른 계정으로 실행되도록 설정된 예약된 작업의 암호입니다. 키가 없으면 마스터 키와 설명만 읽을 수 있습니다. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | 볼트(`Web Credentials` 또는 `Windows Credentials`)와, 볼트의 두 키를 여는 마스터 키입니다. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | 볼트 항목입니다. Internet Explorer와 레거시 Edge의 웹 암호, 그리고 앱이 Windows `PasswordVault`로 저장한 암호입니다. 스키마, 표시 이름, 마지막 쓰기 시간은 평문이며, 대상, 사용자 이름, 비밀 정보를 읽으려면 볼트의 키가 필요합니다. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | 컴퓨터가 이 무선 네트워크를 알고 있었다는 것, 그리고 그 이름, 인증 방식, 암호화 방식입니다. 키는 SYSTEM의 컴퓨터 키로 보호됩니다. |
| `BrowserKey` | `User Data\Local State` | Chromium 계열 브라우저(Chrome, Edge, Brave, Opera, Vivaldi 등)에 이 사용자의 프로필이 있었다는 것, 그리고 브라우저가 저장된 암호와 쿠키를 암호화하는 데 쓰는 키입니다(`encrypted_key`, 그리고 Chrome 127부터는 앱 바인딩 키인 `app_bound_encrypted_key`). |

`parse-dpapi`는 브라우저의 키만 읽습니다. `Login Data`나 `Cookies`는 복호화하지 않으며, 그 파일의 암호화되지 않은 필드는 [웹 브라우저](browser.md) 페이지에서 설명하는 파서가 읽습니다.

## 위치와 수집 { #location-and-collection }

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

사용자의 `Protect` 폴더 전체를 자격 증명 및 볼트와 함께 수집하십시오. 블롭은 마스터 키 없이는 열 수 없으며, 이전 암호로 만들어진 마스터 키를 열려면 `CREDHIST`가 필요합니다. `Protect` 폴더는 숨김 폴더이며, 컴퓨터 키는 SYSTEM만 읽을 수 있습니다. 디렉터리 입력은 이러한 파일을 Windows가 보관하는 위치를 기준으로 깊이에 관계없이 찾으므로, 수집 데이터나 마운트한 이미지의 폴더를 그대로 지정할 수 있습니다. `DPAPI_SYSTEM`은 같은 폴더에 있는 `SYSTEM` 하이브와 `SECURITY` 하이브에서, 또는 찾은 `SYSTEM` 하이브와 `SECURITY` 하이브가 각각 하나뿐이면 그 두 하이브에서 읽으며, 이때 하이브의 트랜잭션 로그를 재생합니다. `-f`는 이름에 관계없이 파일 하나를 읽으며 이름이나 내용으로 그 종류를 인식합니다. `--master-keys <DIR>`는 다른 곳에서 수집한 마스터 키 폴더를 추가합니다.

## 키 자료 { #key-material }

각 키 자료로 열 수 있는 항목은 다음과 같습니다.

| 키 자료 | 여는 항목 |
|---|---|
| `--password [USER=]PASSWORD` | 해당 사용자의 마스터 키입니다. 로컬 계정은 암호의 SHA-1로, 도메인 계정은 NT 해시로, 그리고 Windows 10 버전 1607부터는 NT 해시에서 파생한 PBKDF2 키로 마스터 키를 보호합니다. Juntei는 세 가지 형식을 모두 시도합니다. |
| `--ntlm-hash [USER=]HASH` | 도메인 계정의 마스터 키를 두 가지 NT 해시 형식으로 엽니다. 로컬 계정의 키는 암호 자체가 필요하므로 열지 못합니다. |
| `--pvk FILE` | 암호에 관계없이 모든 도메인 사용자의 마스터 키를 마스터 키의 `DomainKey` 섹션을 통해 엽니다. 이 파일은 도메인의 DPAPI 백업 키를 암호화되지 않은 `.pvk` 파일(RSA 개인 키)로 저장한 것으로, 일반적인 도구가 내보내는 형식입니다. |
| `--dpapi-system HEX` | SYSTEM의 컴퓨터 키와 사용자 키, 그리고 LOCAL SERVICE와 NETWORK SERVICE의 키입니다. Wi-Fi 키, SYSTEM의 자격 증명(예약된 작업의 암호), 앱 바인딩 브라우저 키의 SYSTEM 계층이 여기에 해당합니다. 이 키는 SYSTEM의 `Protect` 폴더(`Windows\System32\Microsoft\Protect\S-1-5-18`와 그 `User` 폴더)와 LOCAL SERVICE 및 NETWORK SERVICE 프로필에 있는 마스터 키 가운데 수집 데이터의 `Users` 폴더 밖에 있는 것, 그리고 `-f`로 지정한 마스터 키 가운데 SID를 알 수 없거나 서비스의 SID인 것에만 시도합니다. 컴퓨터 키, 사용자 키 순서로 지정합니다(둘을 합쳐 16진수로 40바이트이며, `0x`, `:`, 공백은 무시됩니다. 버전이 포함된 44바이트 비밀 정보도 사용할 수 있습니다). 이 옵션을 지정하지 않으면 `-d`가 찾은 `SYSTEM`과 `SECURITY` 하이브에서 현재 값과 이전 값을 읽습니다. |
| `--master-key GUID:HEX` | 해당 마스터 키로 보호된 항목입니다. 64바이트 키 또는 그 20바이트 SHA-1로 지정하며, 예를 들어 메모리 이미지에서 얻은 키를 사용할 수 있습니다. 각 항목의 서명을 그 키로 검증하므로, 잘못된 키를 지정하면 `Wrong password or key`가 됩니다. 마스터 키 자체의 행에는 `GivenKey`라고 표시되며 키를 다시 기록하지 않습니다. |
| `CREDHIST`(`-d`로 찾음) | 현재 암호나 해시로 열면 가장 최근 항목에서 직전 암호의 해시를 얻고, 그 해시로 다음 항목을 여는 식으로 이어집니다. 그러면 이 암호들 중 하나로 아직 암호화되어 있는 마스터 키도 열립니다(`KeySource` `CredHist`). |

암호나 해시는 `USER=`로 사용자에 연결합니다. `USER`는 `--password analyst=...`처럼 프로필 폴더 이름이거나, `--ntlm-hash S-1-5-21-...-1105=...`처럼 SID입니다. `USER=`가 없는 값은 모든 사용자에 대해 시도합니다. Windows 사용자 이름에는 `=`를 쓸 수 없으므로 첫 번째 `=`에서 사용자 부분이 끝납니다. `=`가 들어 있는 암호를 모든 사용자에 대해 시도하려면 `*=PASSWORD`로 지정하십시오. 각 옵션은 여러 번 지정할 수 있습니다. `Protect\<SID>` 폴더 밖에 있는 마스터 키는 SID를 지정한 값으로만 시도합니다. SID가 키의 일부이기 때문입니다.

Windows는 90일마다 새 마스터 키를 만들고 이전 키도 보관하므로, 오래된 블롭도 계속 열 수 있습니다. 사용자가 암호를 변경하면 Windows는 기존 마스터 키를 새 암호로 다시 암호화하고 이전 암호를 CREDHIST에 추가합니다. 섀도 복사본이나 이전 수집 데이터에 있는 파일처럼 변경 전의 마스터 키 파일은 여전히 이전 암호로 암호화되어 있으며, CREDHIST로 열 수 있습니다. 관리자가 암호를 재설정하면 Windows는 이전 암호를 모르기 때문에 이전 암호가 CREDHIST에 추가되지 않습니다. 이전 암호로 암호화된 키는 이전 암호 자체나 도메인 백업 키로만 열 수 있습니다.

## 비밀 정보와 `--reveal` { #reveal }

`-o`에는 증거 폴더 외부에 있는 접근이 제한된 폴더를 지정하세요. 보고서 출력 경로로 심볼릭 링크를 사용할 수 없습니다. `-C`를 지정해도 새 파일을 성공적으로 기록한 후에만 기존 보고서를 교체합니다. Linux와 macOS에서는 기본적으로 소유자만 접근할 수 있습니다. Windows에서는 대상 폴더의 권한을 확인하세요. 표준 출력을 리디렉션하면 셸이 파일 생성을 제어합니다.

`--reveal`을 지정하지 않으면 출력의 열은 같지만 `Secret`과 `SecretFormat`은 비어 있고, `SecretLength`에 비밀 정보의 길이(바이트)가 기록됩니다. 해시를 비롯해 비밀 정보에서 파생된 어떤 값도 기록되지 않습니다. `--reveal`을 지정하면 Juntei는 출력에 복호화된 암호와 키가 들어 있다는 한 줄짜리 경고를 stderr에 출력하며, `Secret`에는 다음이 기록됩니다.

- 자격 증명 또는 볼트 자격 증명의 비밀 정보: 제어 문자가 없는 유효한 텍스트이면 텍스트로, 그렇지 않으면 16진수로(`Hex`) 기록됩니다. 도메인 암호(`CredentialType`이 `Domain password` 또는 `Domain visible password`)와 볼트 자격 증명은 UTF-16LE로 읽습니다(`SecretFormat` `UTF-16LE`). 그 밖의 자격 증명에는 저장한 프로그램이 기록한 내용이 그대로 들어 있습니다. Windows 자체 도구는 UTF-16LE로 기록하고, Git 자격 증명 도우미 같은 다른 프로그램은 UTF-8로 기록하는 경우가 많습니다. Juntei는 유효한 UTF-8 텍스트이면 UTF-8로, 그렇지 않으면 UTF-16LE로 표시합니다. 어떤 바이트는 양쪽 방식 모두 텍스트로 읽히며(UTF-16LE 텍스트 `東山`은 UTF-8 텍스트 `qgq\`와 같은 바이트입니다), 이 경우 `Problems`에 그 비밀 정보가 UTF-16LE 텍스트로도 읽힌다고 기록됩니다.
- Wi-Fi 키: 프로필에 기록된 그대로입니다(암호 문구는 텍스트로, 원시 키는 16진수로).
- 16진수로 기록되는 것: 마스터 키(64바이트), 볼트 정책의 두 키를 차례로 이어 붙인 값, 브라우저 키(32바이트), 그리고 CREDHIST 항목에 있는 이전 암호의 SHA-1과 NT 해시를 차례로 이어 붙인 값(36바이트).

명령줄에서 지정한 암호, 해시, 키는 출력, 로그, `Problems`, 오류 메시지 어디에도 기록되지 않습니다. 옵션의 값이 잘못된 형식이면 값이 아니라 옵션 이름을 알려 줍니다. 그래도 셸 기록과 분석용 컴퓨터의 프로세스 로그에는 남을 수 있습니다. 비밀 정보가 드러난 출력은 그 출처인 증거만큼 신중하게 보관하십시오. `auto-parse`는 비밀 정보를 절대 노출하지 않으며 암호도 받지 않습니다.

## 법적·윤리적 사용 { #legal-and-ethical-use }

자격 증명을 복호화하려면 증거를 보유하고 있더라도 영장, 소유자의 동의, 소속 조직의 정책 등 법적 권한이 필요할 수 있습니다. 사용이 허가된 암호, 해시, 키만 사용하고, 조사에 필요한 것만 열며, 드러난 내용은 증거로 취급하십시오. 명시적으로 허가받지 않았다면 복구한 자격 증명으로 시스템이나 서비스에 로그온하지 마십시오.

## 분석 시 주의 사항 { #analyst-cautions }

- **시간은 파일 내용에서만 가져옵니다.** 마스터 키와 CREDHIST 항목에는 시간이 없으며, 자격 증명 관리자 파일의 마지막 쓰기 시간은 암호화된 부분 안에 있으므로 파일을 열었을 때만 표시됩니다. 볼트 자격 증명의 마지막 쓰기 시간은 평문입니다. 파일 시스템 시간은 사용하지 않습니다.
- **자격 증명은 로그온이 아닙니다.** 저장된 자격 증명은 그 프로필이 자격 증명을 저장했다는 것을 증명할 뿐입니다. 사용되었다고 판단하기 전에 양쪽의 로그온 이벤트, RDP 로그, SMB 로그를 확인하십시오.
- **`Wrong password or key`의 원인은 여러 가지입니다.** 잘못된 암호, 다른 계정의 암호, NT 해시를 지정한 로컬 계정, 이전 암호로 만들어졌는데 CREDHIST가 없는 키, 또는 다른 컴퓨터의 마스터 키일 수 있습니다. `Master key missing`은 항목이 지정한 마스터 키를 찾지 못했다는 뜻입니다. 소유자의 `Protect` 폴더를 수집하거나 `--master-keys`로 지정하십시오.
- **사용자**는 같은 프로필 안의 프로필 폴더와 `Protect\<SID>` 폴더에서 정합니다(`UserSource`). 마스터 키를 찾은 항목은 프로필에서 사용자를 알 수 없거나 프로필이 다른 사용자를 가리키면 그 키의 소유자를 사용자로 합니다(`Master key`). SYSTEM의 키로 여는 Wi-Fi 키나, 두 SID의 키가 들어 있는 프로필 폴더의 항목이 이에 해당합니다. CREDHIST 항목에는 그 항목이 속한 SID가 기록되어 있습니다.
- **앱 바인딩 브라우저 키.** Chrome 127 이상은 키를 세 겹으로 암호화합니다. 먼저 플래그로 표시되는 Chrome 권한 상승 서비스의 단계, 그다음 사용자의 DPAPI 키, 마지막으로 SYSTEM의 사용자 키입니다. Juntei는 이를 반대 순서로 엽니다. 플래그 `1`(AES-256-GCM)과 `2`(ChaCha20-Poly1305)는 엽니다. 플래그 `3`은 Windows CNG 키 저장소의 키로 키를 암호화하는데, Juntei는 이 저장소를 읽지 않으므로 `Not supported`로 보고하고 플래그를 `Flags`에 기록합니다. 플래그 단계 없이 저장된 키(32바이트)는 그대로 읽습니다.
- **손상**은 보고될 뿐 실행을 중단시키지 않습니다. 중간에 잘렸거나 손상된 파일은 읽을 수 있었던 내용을 유지하며, `Problems`에 무엇이 잘못되었는지 기록됩니다. CREDHIST 항목이 손상되면 체인이 그 항목에서 멈추므로 그보다 오래된 암호에는 도달할 수 없습니다. 마스터 키와 CREDHIST 항목 가운데 PBKDF2 반복 횟수가 100,000회를 넘는 것(Windows 10과 11은 8,000회로 기록합니다)은 시도하지 않으며, 한 번의 실행에서 PBKDF2 반복 횟수가 모두 100,000,000회(약 1분)에 이르면 키 시도를 중단합니다. 심어 둔 파일 때문에 실행이 멈추지 않도록 하기 위해서이며, 두 경우 모두 `Not tried`로 보고됩니다. 실행이 이 한도에 도달하면 각 암호나 해시를 해당 사용자에게만 지정하거나(`USER=`) 파싱할 파일 수를 줄이십시오.

## Juntei로 파싱하기 { #parse-with-juntei }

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

`-o`와 `-t`를 모두 지정하지 않으면 요약만 표시합니다. 요약에는 찾은 파일, 마스터 키, 하이브에서 얻은 `DPAPI_SYSTEM` 값의 개수, 그리고 유형별 레코드 수와 그중 복호화된 수가 표시됩니다. `-t csv`, `-t json` 또는 `-t jsonl`을 지정하고 `-o`를 생략하면 레코드를 stdout으로 출력합니다. 기존 출력을 덮어쓰려면 `-C`를 추가하십시오. 파일을 하나도 찾지 못하면 Juntei는 `No DPAPI files (...) were found in <DIR>`를 출력합니다. 16 MiB(`Local State`는 64 MiB)보다 큰 파일은 보고만 하고 읽지 않습니다.

## 출력 필드 { #output-fields }

| 필드 | 해석 |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` 또는 `BrowserKey`입니다. |
| `Decrypted` | 보호된 부분을 열었으면(또는 Wi-Fi 키가 평문이면) `Yes`, 그렇지 않으면 `No`입니다. |
| `KeySource` | 무엇으로 열었는지입니다. `Password`, `NTLMHash`, `CredHist`(CREDHIST에서 얻은 이전 암호), `DomainBackupKey`, `DPAPISystem`, `GivenKey` 또는 `Unprotected`(평문 Wi-Fi 키)입니다. 앱 바인딩 브라우저 키는 계층마다 소스를 나열합니다. |
| `Reason` | 열지 못한 이유입니다. `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` 또는 `No secret stored`입니다. |
| `MasterKeyGUID` | 마스터 키의 GUID, 또는 항목에 필요한 마스터 키입니다(앱 바인딩 키는 두 개: SYSTEM의 키, 그다음 사용자의 키). |
| `User`, `UserSID`, `UserSource` | 소유자와 그 근거입니다. `Profile folder`, `Protect folder`, `System profile`, `Master key` 또는 `CREDHIST entry`입니다. |
| `LastWritten` | 자격 증명(연 경우) 또는 볼트 자격 증명의 마지막 쓰기 시간(UTC)입니다. |
| `PreferredExpiryTime`, `Preferred` | 마스터 키의 경우, `Preferred` 파일이 그 키에 부여한 만료 시점(UTC)과 그 파일이 그 키를 지정하는지 여부입니다. |
| `Version`, `Flags` | 마스터 키 또는 CREDHIST 항목의 버전과 마스터 키의 플래그, 자격 증명의 플래그, 앱 바인딩 키의 플래그입니다. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | 마스터 키 또는 CREDHIST 항목의 보호 방식입니다. 예: `SHA-512`, `AES-256`, `8000`. |
| `Sections` | 마스터 키 파일의 섹션입니다. `MasterKey`, `BackupKey`, `CredHist`, `DomainKey`가 있습니다. |
| `CredHistGUID`, `DomainKeyGUID` | 마스터 키 또는 항목이 연결된 CREDHIST 항목, 그리고 도메인 백업 키의 GUID입니다. |
| `Description` | 블롭의 설명입니다. 예: `Local Credential Data`, `Enterprise Credential Data`, `Google Chrome`. |
| `Name` | 볼트의 이름, 볼트 자격 증명의 표시 이름 또는 Wi-Fi 프로필의 이름입니다. |
| `Target`, `TargetAlias`, `Identity` | 자격 증명의 용도(예: `Domain:target=TERMSRV/rdp.example.test` 또는 `LegacyGeneric:target=...`), 그 별칭, 그리고 함께 저장된 사용자 이름입니다. 볼트 자격 증명의 경우 리소스와 사용자 이름입니다. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` 등과, `Session`, `Local machine` 또는 `Enterprise`(프로필과 함께 로밍됨)입니다. |
| `Comment`, `CredentialAttributes` | 자격 증명의 주석과 특성의 이름입니다. 특성 값에는 비밀 정보가 들어 있을 수 있으므로 기록하지 않습니다. |
| `Schema` | 볼트 자격 증명의 스키마 이름입니다. `.vsch` 파일 또는 Windows의 알려진 스키마에서 가져오며, 찾지 못하면 GUID입니다. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Wi-Fi 네트워크의 이름과 보안 방식, 그리고 키의 유형(`passPhrase` 또는 `networkKey`)입니다. 브라우저 키의 경우 `encrypted_key` 또는 `app_bound_encrypted_key`입니다. |
| `Browser`, `ProfilePath` | `Local State` 경로로 판단한 브라우저와 그 `User Data` 폴더입니다. |
| `Secret`, `SecretLength`, `SecretFormat` | [비밀 정보와 `--reveal`](#reveal)을 참조하십시오. |
| `SourceFile` | 파일로, 입력 디렉터리 기준의 상대 경로입니다. |
| `Problems` | 중간에 잘렸거나 손상된 파일, 서명이 마스터 키와 일치하지 않는 블롭, 알 수 없는 레이아웃 등에 관한 메모입니다. 숨기지 마십시오. |

JSON과 JSONL에는 같은 필드가 들어 있습니다. 숫자는 숫자로 유지되고, `Problems`는 목록이며, 빈 값은 `null`입니다.

## 자동 분석 { #automatic-parsing }

`auto-parse`는 수집된 각 컴퓨터에서 `parse-dpapi -d`를 실행하고, 레코드를 `Accounts/DPAPI.csv`(또는 `.json`/`.jsonl`)로 저장하며 `DPAPI-logs.txt`도 함께 저장합니다. 암호를 전달하지 않으며 비밀 정보는 절대 노출하지 않습니다. 레코드에는 위의 메타데이터와 컴퓨터 자체의 `DPAPI_SYSTEM`으로 열 수 있는 내용(Wi-Fi 프로필, SYSTEM의 자격 증명, 컴퓨터 키)이 들어 있으며, 비밀 정보는 길이만 기록됩니다. 나머지는 키 자료를 지정하여 `parse-dpapi`를 직접 실행하십시오. VHDX와 E01 이미지에서는 DPAPI 파일, 볼트 스키마, `SYSTEM`과 `SECURITY` 하이브를 스테이징합니다.

## 타임라인 동작 { #timeline-behavior }

`super-timeline`은 세 종류의 이벤트를 만들며, 세부 정보에는 사용자, 마스터 키, 키 소스, 그리고 자격 증명의 대상, 사용자 이름, 유형, 주석이 들어갑니다. `--reveal`로 만든 출력에서도 비밀 정보를 담은 이벤트는 없습니다.

| 이벤트 | 출처 | 경로 |
|---|---|---|
| `Credential Manager credential last written` | 연 자격 증명의 `LastWritten` | 대상, 없으면 파일 |
| `Vault credential last written` | `LastWritten` | 대상, 없으면 파일 |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | 마스터 키의 GUID |

만료 시점은 실제로 일어난 일이 아니라 기한이지만, 현재 키가 만들어진 시기를 알려 줍니다. Windows는 키를 만들고 90일 뒤를 만료 시점으로 설정하므로, 만료 시점보다 약 90일 전에 해당 프로필에서 DPAPI가 사용되고 있었음을 알 수 있습니다.

## 조사 전략 { #investigation-strategy }

1. 먼저 키 없이 `parse-dpapi`를 실행하거나 `Accounts/DPAPI.csv`를 읽으십시오. 비밀 정보에 손대지 않고도 어떤 프로필에 자격 증명과 볼트가 있는지, 컴퓨터가 어떤 Wi-Fi 네트워크를 알고 있었는지, 컴퓨터 자체의 키로 무엇을 열 수 있는지 알 수 있습니다.
2. 열린 SYSTEM 자격 증명을 읽으십시오. `Domain:batch=TaskScheduler:Task:{GUID}` 대상은 암호와 함께 저장된 예약된 작업이며, 사용자 이름은 그 작업이 실행되는 계정을 보여 줍니다. [예약된 작업 파일](scheduled-tasks.md) 및 [작업 스케줄러 캐시](taskcache.md)와 비교하십시오.
3. 허가를 받았고 키 자료가 있으면 사용자의 자격 증명을 여십시오. `TERMSRV/<host>` 대상은 저장된 원격 데스크톱 로그온이고, `Domain:target=<host>`는 네트워크 공유와 기타 Windows 로그온입니다. [원격 액세스 (사용자 측)](remote-access.md), [RDP 비트맵 캐시](rdp-cache.md) 및 원격 컴퓨터의 로그온 이벤트와 비교하십시오.
4. `LastWritten`과 우선 키의 만료 시점으로 자격 증명이 저장된 시기를 타임라인에 배치하고, CREDHIST 항목으로 암호 변경 횟수를 세십시오.

## 테스트한 버전 { #tested-versions }

테스트에는 Juntei 자체의 생성기가 작성한 합성 수집 데이터(`test_files/dpapi/`)를 사용합니다. 여기에는 암호가 세 개인 로컬 계정, Vista 방식의 HMAC-SHA-1 및 3DES 마스터 키, CREDHIST 체인, 자격 증명 관리자 파일 8개, 웹 자격 증명과 앱 자격 증명이 하나씩 있는 볼트, 앱 바인딩 플래그 1, 2, 3을 사용한 Chrome, Edge, Brave, Chromium의 키, 도메인 백업 키가 있는 도메인 계정 두 개, `DPAPI_SYSTEM`이 들어 있는 SYSTEM 및 SECURITY 하이브, 컴퓨터 키와 SYSTEM 사용자 키, 예약된 작업 자격 증명, Wi-Fi 프로필, 손상된 파일 16개가 들어 있습니다. 실제 암호 변경은 Windows 11 버전 26H2(빌드 26300)가 임시 로컬 계정을 위해 작성한 파일로 다룹니다. 변경 전후의 마스터 키, CREDHIST, 자격 증명 6개, 자격 증명이 두 개 있는 볼트, Edge 159와 Brave 1.101(Chromium 159)의 키가 포함됩니다. impacket의 `dpapi` 모듈과 `secretsdump`는 이 모든 비밀 정보를 똑같이 엽니다. [파서 검증](../resources/validation.md#dpapi)을 참조하십시오. 랩 컴퓨터의 Edge와 Brave는 앱 바인딩 키를 기록하지 않았으므로, 플래그 단계는 테스트용으로 만든 내용으로 테스트했습니다. 합성 파일에서, 그리고 랩 컴퓨터에서는 Windows가 기록한 두 겹의 DPAPI 계층 안에서 테스트했습니다. Chrome 자체가 기록한 키는 구할 수 없었습니다.

## 추가 정보 { #further-details }

- [LSA 비밀 정보](lsa-secrets.md): 컴퓨터가 `DPAPI_SYSTEM`을 보유하고 있는지와 그것이 설정된 시점
- [SAM 로컬 계정](sam.md) 및 [Active Directory 계정](ntds.md): SID에 해당하는 계정
- [웹 브라우저](browser.md): 브라우저의 기록, 다운로드, 쿠키
- [네트워크](networks.md): 컴퓨터가 Wi-Fi 네트워크에 연결한 시점
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: 데이터 보호 API 문제 해결 방법](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW 구조체](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket의 DPAPI 모듈](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
