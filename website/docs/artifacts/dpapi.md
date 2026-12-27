# DPAPI Credentials and Keys

## What DPAPI protects

The Data Protection API (DPAPI) is how Windows and many programs keep secrets on disk: saved
passwords in Credential Manager and the vault, Wi-Fi keys, scheduled task passwords and the key a
Chromium browser encrypts its saved passwords and cookies with. Each secret is a DPAPI "blob"
encrypted with a master key, and each master key is stored encrypted with something only its
owner has: the user's password, or for the computer's own secrets, the `DPAPI_SYSTEM` LSA secret.

`juntei parse-dpapi` reads these files together, because a blob means little without the master
key it names:

- **Without any key**, it reports what is stored in clear: each master key's version, algorithms,
  rounds and sections and whether it is the preferred key (with its expiry), each CREDHIST entry's
  algorithms, each vault credential's schema, friendly name and last write time, each Wi-Fi
  profile's network name and security, each browser's key type and, for every protected item,
  which master key it needs and whose it is.
- **With a password, NT hash, domain backup key, master key or `DPAPI_SYSTEM`**, it opens the
  master keys, follows the CREDHIST chain to keys made under older passwords and reads the
  protected items: each credential's target, user name, type, persistence and last write time,
  each vault credential's target and user name.
- **The secrets themselves** (passwords, Wi-Fi keys, browser keys, master keys) are written only
  with `--reveal`. Otherwise the output shows each secret's length. See
  [Secrets and `--reveal`](#reveal).

<span class="evidence-strength">Best conclusion:</span> this account saved a credential for this
target with this user name, last written at this time; or the computer stored a key for this
Wi-Fi network. A saved credential shows that someone saved it in that profile, not that it was
used, nor when it was used.

## Files and what each proves

| Record | File | What it proves |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | The account had DPAPI keys, and which key was preferred until when. The key's algorithms show the Windows generation that made it (SHA-512 and AES-256 since Windows 7; an SHA-1 HMAC and 3DES before). A `DomainKey` section shows a domain account; `Preferred` expiry minus 90 days is about when the current key was made. |
| `MasterKey` | `Preferred` | Which master key is current and when Windows will make a new one. Its expiry is reported on that key's row. With `-f`, the key it names is read from the same folder. |
| `CredHist` | `Protect\CREDHIST` | The account's password was changed: one entry per earlier password. Opened, each entry gives the hashes of that earlier password, which open master keys still encrypted with it. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | A Credential Manager entry: saved Remote Desktop, network share and other Windows credentials (`cmdkey`, "Remember my credentials"), and on SYSTEM's profile, the passwords of scheduled tasks set to run as another account. Without keys, only its master key and description are readable. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | The vault (`Web Credentials` or `Windows Credentials`) and the master key that opens its two keys. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | A vault entry: Internet Explorer and legacy Edge web passwords and passwords that apps saved with the Windows `PasswordVault`. Its schema, friendly name and last write time are in clear; target, user name and secret need the vault's keys. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | The computer knew this wireless network: its name, authentication and encryption. Its key is protected with SYSTEM's machine key. |
| `BrowserKey` | `User Data\Local State` | The Chromium browser (Chrome, Edge, Brave, Opera, Vivaldi and others) had a profile for this user, and the key it encrypts saved passwords and cookies with (`encrypted_key`, and from Chrome 127 the app-bound `app_bound_encrypted_key`). |

`parse-dpapi` reads the browsers' keys only. It doesn't decrypt `Login Data` or `Cookies`; the
[Web Browsers](browser.md) page reads their unencrypted fields.

## Location and collection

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

Collect a user's whole `Protect` folder with the credentials and vaults: a blob can't be opened
without its master key, and a master key made under an older password needs `CREDHIST`. The
`Protect` folders are hidden and the machine keys are readable only by SYSTEM. Directory input finds
these files by where Windows keeps them, at any depth, so the folders of a collection or mounted
image can be given as they are. `DPAPI_SYSTEM` is read from a `SYSTEM` and a `SECURITY` hive in the
same folder, or from the only `SYSTEM` and the only `SECURITY` hive found, with their transaction
logs replayed. `-f` reads one file of any name, recognized by its name or content, and
`--master-keys <DIR>` adds a folder of master keys collected elsewhere.

## Key material

Which key opens what:

| Key material | Opens |
|---|---|
| `--password [USER=]PASSWORD` | That user's master keys. Local accounts protect them with the SHA-1 of the password; domain accounts with the NT hash, and from Windows 10 version 1607 with a PBKDF2 key derived from it. Juntei tries all three forms. |
| `--ntlm-hash [USER=]HASH` | A domain account's master keys, in both NT hash forms. It doesn't open a local account's keys, which need the password itself. |
| `--pvk FILE` | Every domain user's master keys, whatever their passwords, through the master key's `DomainKey` section. The file is the domain's DPAPI backup key as an unencrypted `.pvk` file (an RSA private key), the format common tools export it in. |
| `--dpapi-system HEX` | SYSTEM's machine and user keys and the keys of LOCAL SERVICE and NETWORK SERVICE: Wi-Fi keys, SYSTEM's credentials (scheduled task passwords) and the SYSTEM layer of app-bound browser keys. It is tried only on master keys in SYSTEM's `Protect` folder (`Windows\System32\Microsoft\Protect\S-1-5-18` and its `User` folder) and in the LOCAL SERVICE and NETWORK SERVICE profiles, outside any `Users` folder of the collection, and on a master key given with `-f` whose SID is unknown or a service's. Give the machine key then the user key (40 bytes together, in hexadecimal; `0x`, `:` and spaces are ignored, and the 44-byte secret with its version also works). Without this option, it is read from the `SYSTEM` and `SECURITY` hives that `-d` finds, current and old value. |
| `--master-key GUID:HEX` | Items protected with that master key, given as the 64-byte key or its 20-byte SHA-1, for example from a memory image. Each item is checked against the key's signature, so a wrong key gives `Wrong password or key`. The master key's own row says `GivenKey` and doesn't repeat the key. |
| `CREDHIST` (found with `-d`) | Opened with the current password or hash, its newest entry gives the previous password's hashes, those open the next entry, and so on. Master keys still encrypted with any of those passwords then open too (`KeySource` `CredHist`). |

A password or hash is tied to a user with `USER=`, where `USER` is a profile folder name, such as
`--password analyst=...`, or a SID, such as `--ntlm-hash S-1-5-21-...-1105=...`. A value without
`USER=` is tried for every user. Windows user names can't hold `=`, so the first `=` ends the user;
give a password that holds `=` as `*=PASSWORD` to try it for every user. Each option can be
repeated. A master key outside a `Protect\<SID>` folder is tried only with values given for a SID,
because the SID is part of the key.

Windows makes a new master key every 90 days and keeps the old ones, so old blobs still open. When a
user changes their password, Windows encrypts the existing master keys again with the new one and
adds the old password to CREDHIST. A master key file from before the change, such as one in a shadow
copy or an earlier collection, is still under the old password, and CREDHIST opens it. When an
administrator resets a password, the old one is not added to CREDHIST, because Windows doesn't know
it: keys under it open only with the old password itself or the domain backup key.

## Secrets and `--reveal` { #reveal }

Choose a restricted folder outside the evidence tree for `-o`. Juntei rejects symbolic links as report destinations. With `-C`, it replaces the previous report only after the new file has been written successfully. On Linux and macOS, only the owner has access by default. On Windows, check the folder permissions. If you redirect standard output, the shell controls file creation.

Without `--reveal`, the output has the same columns, but `Secret` and `SecretFormat` are empty and
`SecretLength` gives the secret's length in bytes. No hash or other value derived from a secret is
written. With `--reveal`, Juntei prints a one-line warning on stderr that the output holds decrypted
passwords and keys, and `Secret` holds:

- a credential's or vault credential's secret, as text when it is valid text without control
  characters, otherwise in hexadecimal (`Hex`). Domain passwords (`CredentialType`
  `Domain password` and `Domain visible password`) and vault credentials are read as UTF-16LE
  (`SecretFormat` `UTF-16LE`). Other credentials hold whatever the program that saved them wrote:
  UTF-16LE from Windows' own tools, often UTF-8 from others, such as Git credential helpers. Juntei
  shows them as UTF-8 when they are valid UTF-8 text, otherwise as UTF-16LE. Some bytes read as text
  both ways (the UTF-16LE text `東山` is the UTF-8 text `qgq\`), and `Problems` then says that the
  secret also reads as UTF-16LE text;
- a Wi-Fi key as written in the profile (a passphrase as text, a raw key in hexadecimal);
- in hexadecimal: master keys (64 bytes), the vault policy's two keys one after the other, browser
  keys (32 bytes) and a CREDHIST entry's SHA-1 then NT hash of the earlier password (36 bytes).

Passwords, hashes and keys given on the command line are never written to the output, the log,
`Problems` or error messages. An option with a malformed value names the option, not the value.
They can still stay in the shell's history and in the process logs of the analysis computer.
Keep a revealed output as carefully as the evidence it came from. `auto-parse` never reveals and
takes no passwords.

## Legal and ethical use

Decrypting a credential may need legal authority, such as a warrant, the owner's consent or your
organization's policy, even when you hold the evidence. Use only passwords, hashes and keys you
are authorized to use, open only what the investigation needs, and treat what you reveal as
evidence. Don't use a recovered credential to log on to a system or service unless that is
explicitly authorized.

## Analyst cautions

- **Times come only from the files' contents.** Master keys and CREDHIST entries hold no time, and a
  Credential Manager file's last write time is inside the encrypted part, so it shows only when
  the file is opened. A vault credential's last write time is in clear. File system times are
  never used.
- **A credential is not a logon.** A saved credential proves the profile saved it. Check logon
  events, RDP and SMB logs on both sides before saying it was used.
- **`Wrong password or key` covers several causes:** the wrong password, a password for another
  account, a local account given an NT hash, a key made under an older password without its
  CREDHIST or a master key from another computer. `Master key missing` means the item names a
  master key that was not found: collect the owner's `Protect` folder or give it with
  `--master-keys`.
- **The user** comes from the profile folder and the `Protect\<SID>` folder in the same profile
  (`UserSource`). An item whose master key was found takes that key's owner (`Master key`) when the
  profile gives none or another one: Wi-Fi keys, which SYSTEM's keys open, or items in a profile
  folder that holds keys for two SIDs. A CREDHIST entry names the SID it belongs to.
- **App-bound browser keys.** Chrome 127 and later encrypt the key in three layers: a step of
  Chrome's elevation service, marked by a flag, then the user's DPAPI key, then SYSTEM's user key.
  Juntei opens them in the opposite order. Flags `1` (AES-256-GCM) and `2` (ChaCha20-Poly1305) are
  opened; flag `3` encrypts the key with a key from Windows' CNG key storage, which Juntei doesn't
  read, and is reported as `Not supported` with the flag in `Flags`. A key stored without the flag
  step (32 bytes) is read as it is.
- **Damage** is reported, not fatal: a cut-short or damaged file keeps what could be read and
  `Problems` says what was wrong. A damaged CREDHIST entry stops the chain at that entry, so older
  passwords can't be reached. Master keys and CREDHIST entries with more than 100,000 PBKDF2 rounds (Windows 10 and 11 write
  8,000) are not tried, and a run stops trying keys after 100,000,000 PBKDF2 rounds (about a
  minute), so that planted files can't stall it: both are reported as `Not tried`. If a run reaches
  that limit, give each password or hash for its user only (`USER=`) or parse fewer files.

## Parse with Juntei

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

Without `-o` or `-t`, only a summary is displayed: the files found, the master keys, how many
`DPAPI_SYSTEM` values the hives gave and the records of each type with how many were decrypted.
With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to stdout. Add `-C` to overwrite an
existing output. When no file is found, Juntei prints `No DPAPI files (...) were found in <DIR>`.
Files larger than 16 MiB (64 MiB for `Local State`) are reported and not read.

## Output fields

| Field | Interpretation |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` or `BrowserKey`. |
| `Decrypted` | `Yes` when the protected part was opened (or the Wi-Fi key is in clear), else `No`. |
| `KeySource` | What opened it: `Password`, `NTLMHash`, `CredHist` (an earlier password from CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` or `Unprotected` (a Wi-Fi key in clear). An app-bound browser key lists the source of each layer. |
| `Reason` | Why it was not opened: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` or `No secret stored`. |
| `MasterKeyGUID` | The master key's GUID, or the master key an item needs (two for an app-bound key: SYSTEM's, then the user's). |
| `User`, `UserSID`, `UserSource` | The owner, and what says so: `Profile folder`, `Protect folder`, `System profile`, `Master key` or `CREDHIST entry`. |
| `LastWritten` | A credential's (once opened) or vault credential's last write time, UTC. |
| `PreferredExpiryTime`, `Preferred` | For a master key: the expiry the `Preferred` file gives it (UTC), and whether that file names it. |
| `Version`, `Flags` | The master key's or CREDHIST entry's version and the master key's flags; a credential's flags; an app-bound key's flag. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | How the master key or CREDHIST entry is protected, such as `SHA-512`, `AES-256` and `8000`. |
| `Sections` | The master key file's sections: `MasterKey`, `BackupKey`, `CredHist` and `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | The CREDHIST entry the master key or entry links to, and the domain backup key's GUID. |
| `Description` | The blob's description, such as `Local Credential Data`, `Enterprise Credential Data` or `Google Chrome`. |
| `Name` | The vault's name, the vault credential's friendly name or the Wi-Fi profile's name. |
| `Target`, `TargetAlias`, `Identity` | What a credential is for (such as `Domain:target=TERMSRV/rdp.example.test` or `LegacyGeneric:target=...`), its alias and the user name saved with it. For vault credentials, the resource and user name. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` and so on; `Session`, `Local machine` or `Enterprise` (roams with the profile). |
| `Comment`, `CredentialAttributes` | A credential's comment and the names of its attributes. Attribute values are not written, as they can hold secrets. |
| `Schema` | A vault credential's schema name from its `.vsch` file or Windows' known schemas, else its GUID. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | A Wi-Fi network's name and security, and the key's type (`passPhrase` or `networkKey`); for a browser key, `encrypted_key` or `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | The browser, from the `Local State` path, and its `User Data` folder. |
| `Secret`, `SecretLength`, `SecretFormat` | See [Secrets and `--reveal`](#reveal). |
| `SourceFile` | The file, relative to the input directory. |
| `Problems` | A file that is cut short or damaged, a blob whose signature doesn't match its master key, an unknown layout and similar notes. Do not suppress. |

JSON and JSONL keep the same fields: numbers are numbers, `Problems` is a list and empty values are
`null`.

## Automatic parsing

`auto-parse` runs `parse-dpapi -d` on each collected computer and saves the records as
`Accounts/DPAPI.csv` (or `.json`/`.jsonl`), with `DPAPI-logs.txt`. It gives no passwords and never
reveals: the records hold the metadata above and what the computer's own `DPAPI_SYSTEM` opens
(Wi-Fi profiles, SYSTEM's credentials and machine keys), with secret lengths only. Run
`parse-dpapi` yourself with key material for the rest. VHDX and E01 images stage the DPAPI files,
vault schemas and the `SYSTEM` and `SECURITY` hives.

## Timeline behavior

`super-timeline` makes three kinds of event, with the user, the master key, the key source and the
credential's target, user name, type and comment in the details. No event holds a secret, even from
an output made with `--reveal`.

| Event | From | Path |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` of an opened credential | The target, else the file |
| `Vault credential last written` | `LastWritten` | The target, else the file |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | The master key's GUID |

The expiry is a deadline, not something that happened, but it dates the current key: Windows set it
90 days after making the key, so it shows that DPAPI was in use in that profile about 90 days before
the expiry.

## Investigation strategy

1. Run `parse-dpapi` without keys first, or read `Accounts/DPAPI.csv`: it shows which profiles hold
   credentials and vaults, which Wi-Fi networks the computer knew and what the computer's own keys
   open, without touching a secret.
2. Read the opened SYSTEM credentials: `Domain:batch=TaskScheduler:Task:{GUID}` targets are
   scheduled tasks stored with a password, and the user name shows the account they run as.
   Compare them with [Scheduled Task Files](scheduled-tasks.md) and [TaskCache](taskcache.md).
3. With authorization and key material, open the users' credentials. `TERMSRV/<host>` targets are
   saved Remote Desktop logons, `Domain:target=<host>` network shares and other Windows logons:
   compare them with [Remote Access (User Side)](remote-access.md), [RDP Bitmap Cache](rdp-cache.md)
   and the remote computers' logon events.
4. Use `LastWritten` and the preferred key's expiry to place the saving of credentials in the
   timeline, and CREDHIST entries to count password changes.

## Tested versions

The tests use a synthetic collection that Juntei's own generator writes (`test_files/dpapi/`): a
local account with three passwords, a Vista-style HMAC-SHA-1 and 3DES master key, a CREDHIST chain,
eight Credential Manager files, a vault with a web credential and an app credential, Chrome, Edge,
Brave and Chromium keys with app-bound flags 1, 2 and 3, two domain accounts with a domain backup
key, SYSTEM and SECURITY hives with `DPAPI_SYSTEM`, machine and SYSTEM user keys, a scheduled task
credential, Wi-Fi profiles and 16 damaged files. Files Windows 11 version 26H2 (build 26300) wrote
for a temporary local account cover a real password change: master keys before and after, CREDHIST,
six credentials, a vault with two credentials and the keys of Edge 159 and Brave 1.101 (Chromium
159). Impacket's `dpapi` module and `secretsdump` open every one of these secrets the same; see
[Validation](../resources/validation.md#dpapi). Edge and Brave on the lab computer did not write
app-bound keys, so the flag steps were tested on contents made for the tests: in the synthetic
files, and on the lab computer inside two DPAPI layers that Windows wrote. No key that Chrome itself
wrote was available.

## Further Details

- [LSA Secrets](lsa-secrets.md): whether the computer holds `DPAPI_SYSTEM` and when it was set
- [SAM Local Accounts](sam.md) and [Active Directory Accounts](ntds.md): the accounts behind the SIDs
- [Web Browsers](browser.md): the browsers' history, downloads and cookies
- [Networks](networks.md): when the computer connected to a Wi-Fi network
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: How to troubleshoot the Data Protection API](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW structure](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket's DPAPI module](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
