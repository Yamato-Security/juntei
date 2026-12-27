# AD CS Certification Authority Database

## What the database records

An Active Directory Certificate Services (AD CS) certification authority keeps every certificate
request it receives in an ESE database, named after the CA. Four of its tables say who asked for
which certificate and what became of the request:

- `Requests`: one row per request, with the account it is for (`$RequesterName`), the account
  that submitted it (`$CallerName`), when the CA received and resolved it, its disposition (issued,
  pending, denied, failed or revoked), the status code and message, and the revocation time and
  reason.
- `Certificates`: the issued certificate and the CA's copy of its fields (serial number, validity,
  subject, template, key length, SHA-1 hash).
- `RequestAttributes`: the name-value pairs that came with the request, such as the template, the
  requesting computer and a `SAN` attribute.
- `CertificateExtensions`: the extensions of the certificate, or of a request that was not issued,
  with who added each one (the request, the policy module, an administrator).

Juntei writes one record per request, joined with the other three tables. It decodes the issued
certificate for its serial number, validity, subject and issuer, its subject alternative names
(UPN, DNS name, e-mail address, URL and others), its enhanced key usages and application policies,
its template and the SID extension (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). It notes
where the request or its certificate names an identity other than the requester, and whether the
certificate allows client authentication. In an ESC1 investigation, for example, a user may have obtained a
certificate that names a domain administrator. Check how the domain controllers mapped certificates
to accounts and look for independent evidence of authentication.

<span class="evidence-strength">Best conclusion:</span> the CA received the request from the
requesting account at the recorded time and issued, denied or failed it as recorded; an issued
certificate names the recorded identities and allows the recorded purposes.

## Location and collection

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

The registry values `DBDirectory` and `DBLogDirectory` under
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` can move the database and its logs
to another folder. The Certificate Services service keeps the database open while it runs: collect
the whole `CertLog` folder with a forensic collector or from a volume shadow copy, or use a backup
made with `certutil -backupDB`, which holds the database and its logs.

!!! warning "Dirty databases"
    A database copied from a running CA is usually dirty: the newest requests and changes can still
    be only in its transaction logs. Juntei replays matching logs in memory, leaving the evidence
    unchanged. The log and manifest identify which files it used. `--no-log-replay` reads the database as collected. See
    [ESE Log Replay](../commands/ese-recover.md).

With `-d`, Juntei checks `.edb` files under `CertLog` and recognizes other CA databases by the `Requests` table. For a relocated CA, supply the whole host including the captured `SYSTEM` hive. `auto-parse` resolves `DBDirectory`, `DBLogDirectory` and `DBSystemDirectory` for the database, logs and checkpoint across that host’s collected drives. A scan limited to one drive stays on it. For unregistered image backups, Juntei probes the first 4 MiB of the ESE file. Use `-f` for a known database it misses.

## Analyst cautions

- **A note is a lead, not a verdict.** Web server certificates name host names, enrollment agents
  request certificates for other users, and a renamed account keeps its certificates. Read the
  template, the caller and the request attributes before deciding.
- **Requester and caller.** `Requester` is the account the certificate is for; `Caller` submitted
  the request. They differ when an enrollment agent enrolls on behalf of another user (ESC3 abuses
  this).
- Compare the CA’s `UPN` column (`$UPN`) with the certificate’s SAN. If someone changed the account’s sign-in name before enrollment, the CA and the certificate may both show that name. For a client authentication certificate, Juntei notes a matching SAN that differs from an earlier issued request for the same account. It also notes one that differs from the requester’s account name and has no domain part or names a computer account, the built-in Administrator or another account that requested certificates from the CA. A UPN that only differs from the account name, such as an e-mail style UPN, gets no note. Check `userPrincipalName` changes in domain controller event [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136). The database alone cannot establish ESC9 or ESC10.
- **SIDs are compared within the database.** A SID is matched to an account only through that
  account's own certificates in the same database. Without them, only a domain's built-in
  Administrator account (RID 500) is recognized.
- **A denied or failed request shows what was asked.** Its names and purposes come from its rows in
  `CertificateExtensions` (`ExtensionSource` is `CertificateExtensions`), not from a certificate.
- **The CA's clock.** `SubmittedTime`, `ResolvedTime` and `RevokedTime` are the CA's times in UTC.
  `NotBefore` is usually 10 minutes before the submission, to allow for clock differences.
  `RevocationEffectiveTime` is chosen by the administrator who revoked the certificate and can be
  set in the past.
- Publication does not prove that a domain controller checked the list or that a logon succeeded.
- **Gaps are not proof of deletion.** Administrators can delete rows (`certutil -deleterow`), but ESE
  can also skip a `RequestID` after the CA restarts: Juntei's synthetic test database, written with
  Windows' own ESE, has such a gap.

## Parse with Juntei

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV is the default file format. With `-t json` or `-t jsonl` and no `-o`, records go to stdout.
Otherwise, without `-o`, only a summary is displayed: the requests by disposition, the certificates
decoded, the requests with identity notes and those whose certificate allows client authentication
for another identity. Add `-C` to overwrite an existing output. The output is never written over
one of the input files, even with `-C`.

Requests are ordered by database path and `RequestID`. Certificates without a request are kept. Check `Problems` and the log for missing rows and decoding errors.

## Output fields

| Field | Interpretation |
|---|---|
| `SubmittedTime` | When the CA received the request (`SubmittedWhen`, UTC). |
| `ResolvedTime` | When the CA issued, denied or failed it (`ResolvedWhen`, UTC); for a request issued from the pending queue, when it was issued. |
| `RevokedTime` | When the revocation was recorded (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | From when the revocation applies (`RevokedEffectiveWhen`, UTC), as the administrator set it. |
| `RequestID` | The request's number in the database. |
| `Disposition`, `DispositionValue` | What became of the request, and the stored number (see [Dispositions](#dispositions)). |
| `Requester` | The account the request is for (`DOMAIN\user`; computer accounts end with `$`). |
| `Caller` | The account that submitted the request. |
| `RequestMachine` | The requesting computer's DNS name from the `rmd` attribute, or its name from `ccm`. |
| `Template` | The template's name: the `CertificateTemplate` attribute, the certificate's template name extension, or the CA's `$CertificateTemplate` when it is a name. |
| `TemplateOID` | The template's object identifier, for version 2 and later templates. |
| `SubjectDN` | The certificate's subject as the CA recorded it, or as the certificate holds it. |
| `RequestSubjectDN` | The subject the request asked for. |
| `UPN` | The CA's `$UPN` (see the cautions above). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | The subject alternative names of these kinds. |
| `SanSID` | The SIDs in SAN URLs of the strong mapping form `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | The other subject alternative names: `GUID={…}` (a computer's directory object GUID), `IP=`, `DirName=`, `RID=`, and `<OID>=#<hex>` for other names. |
| `ExtensionSID` | The SID in the SID extension, which Windows uses for strong certificate mapping. |
| `ExtensionSource` | Where the names, purposes and SID were read: `Certificate`, or `CertificateExtensions` for a request without a certificate. |
| `RequestedSAN` | The `SAN` request attribute, as the requester sent it (`upn=…&dns=…`). The CA uses it only when `EDITF_ATTRIBUTESUBJECTALTNAME2` is set (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | The purposes in the two extensions, by name (object identifiers without a name stay as they are). |
| `ClientAuthentication` | The purposes that let the certificate authenticate a client: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` or `Any Purpose`, or `No EKU (any purpose)` for a certificate with neither extension. Empty when no certificate was decoded. |
| `IdentityNotes` | Where the request or its certificate names another identity (see [Identity notes](#identity-notes)). |
| `SerialNumber` | The certificate's serial number, lowercase hexadecimal. |
| `NotBefore`, `NotAfter` | The certificate's validity (UTC, whole seconds). |
| `CertificateHash` | The SHA-1 hash (thumbprint) of the certificate. |
| `KeyAlgorithm`, `KeyLength` | The public key's algorithm and length in bits. |
| `IssuerDN` | The certificate's issuer. |
| `RequestType`, `RequestTypeValue` | The request format and how it came (`PKCS10, Full Response`), and the stored number. |
| `RequestFlags`, `RequestFlagsValue` | The request flags by name (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` and others), and the stored number. |
| `StatusCode`, `Status` | The result as an HRESULT, and its name (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | The CA's message, such as `Denied by Policy Module` with the reason, or `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Why the certificate was revoked (`Key compromise`, `Superseded`, `Certificate hold` and others), and the stored number. Empty unless the certificate was revoked. |
| `RequestAttributes` | Every request attribute as `name=value`. |
| `Extensions` | Every row of `CertificateExtensions` for the request: object identifier, name, who added it, and whether it is critical or disabled. |
| `SourceFile` | The database, relative to the input directory. |
| `Problems` | What could not be read, and columns of the CA that do not match the certificate. Do not suppress. |

JSON and JSONL keep the same fields in the same order: numbers stay numbers, lists are arrays and
empty values are `null`. In CSV, list items are separated by `|`.

## Dispositions

| Value | `Disposition` | Meaning |
|---:|---|---|
| 8 | `Active` | Being processed |
| 9 | `Pending` | Waiting for a certificate manager to issue or deny it |
| 12 | `Foreign certificate` | A certificate imported from another CA |
| 15 | `CA certificate` | The CA's own certificate |
| 16 | `CA certificate chain` | A certificate of the CA's chain |
| 17 | `KRA certificate` | A key recovery agent certificate |
| 20 | `Issued` | Issued |
| 21 | `Revoked` | Issued, then revoked |
| 30 | `Failed` | The CA could not process it, for example a request that names no template |
| 31 | `Denied` | Denied by the policy module or a certificate manager |

## Identity notes

Each note says what was found, in this order:

| Note | When |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | One of the six notes below it, up to the RID 500 note, is present and the certificate allows client authentication (the purposes are listed). |
| `SAN UPN … does not match the requester …` | The UPN's user part is not the requesting account's name, and the UPN is not the CA's `$UPN`. |
| `SAN DNS name … does not match the requesting computer …` | A computer requested a certificate for a host name that is not its own (parent domains of its own name are not noted). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | A user requested a client authentication certificate that names a host. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | The SID in the SID extension or a SAN URL belongs to another account, by that account's own certificate in the database. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | The requester's own certificates carry another SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | The SID ends in `-500`, the requester is not an account named `Administrator`, and no certificate in the database says whose it is. |
| `SAN URL SID … differs from the SID extension …` | The certificate names two different SIDs. |
| `The SAN request attribute asked for … (…)` | The `SAN` attribute asked for a UPN, DNS name or SID URL that is not the requester's, and whether the issued certificate holds it. |
| `Submitted by … on behalf of …` | The caller is not the requester. |
| `SAN UPN … matches the CA record …` | The SAN matches the CA’s recorded UPN, but it differs from an earlier request for the same account or from the account name in a suspicious way (see the cautions above). Check for a UPN change before enrollment. |

## Certificate revocation lists (CRLs) { #crls }

Add `--crl-output` alongside `-o` to save the `CRLs` table in the same format, one row per list including empty lists. `auto-parse` writes `Accounts/CertLog-CRLs.csv` or its JSON equivalent. `super-timeline` shows the initial publication and a distinct last attempt. It excludes scheduled updates and estimated propagation times.

| Field | Interpretation |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Issuer and CA key, row, partition, list number, type and minimum base number. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Recorded validity, effective time and estimated propagation. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | Initial publication, last attempt and scheduled next publication. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Attempts, flags, raw value, status and details. Zero status means the CA reported success. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Recorded entry count, listed serials and the subset removed from the list. |
| `SHA256`, `SourceFile`, `Problems` | Hash of the encoded list, source database and read errors. |

Compare the serial with the base list and its applicable deltas. A removal (reason 8) can lift a hold. The output lists the first 65,536 serials per CRL and reports truncation. Juntei does not verify the signature. The reader limits long values to 16 MiB per row. If a list exceeds that limit, check the reported problems before drawing conclusions from missing serials.

## Timeline behavior

`auto-parse` saves the records as `Accounts/CertLog.csv` (or `.json`/`.jsonl`) and adds them to the
combined `-j` timeline; `-Z` converts every time field, `NotBefore` and `NotAfter` included.
`super-timeline` makes up to three events per request, with the requester as the user and the first
SAN UPN, else the first SAN DNS name, else the subject as the path:

| Field | Event |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed`, or `AD CS certificate request resolved` for the other dispositions |
| `RevokedTime` | `AD CS certificate revoked` |

The validity, the effective revocation time and the identity notes stay in the details.

## Investigation strategy

1. Start with the summary's count of client authentication certificates for another identity, and
   read those records' `IdentityNotes`, `Template` and `RequestAttributes`.
2. For a suspicious certificate, search the domain controllers' Security logs for Kerberos
   authentication with it (event 4768 with certificate fields) and Schannel logons, and look for
   the serial number and thumbprint in other evidence.
3. Check which templates were used with a `SAN` attribute or an enrollee-supplied subject, and which
   accounts requested them; compare with the templates' settings in Active Directory.
4. Compare `Caller` and `Requester` for enrollment agent activity, and `DispositionMessage` for
   requests a certificate manager resubmitted.
5. Check whether suspicious certificates were revoked (`RevokedTime`) and whether a CRL listing them
   was published since.

## Tested versions

The tests use a public database of a Windows Server 2019 CA from fox-it/dissect.database's tests,
with three ESC1 requests, and a synthetic database written with Windows 11's own ESE in the same
layout, left dirty with its transaction logs. Every field of every request was compared with a
reading by dissect.database and Python's `cryptography` package; see
[Parser Validation](../resources/validation.md#ad-cs-certification-authority-database).

## Further Details

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, certificate-based authentication changes on Windows domain controllers](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [User Access Logging (UAL)](ual.md): clients of the CA's role, by day
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
