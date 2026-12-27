# Datenbank der AD CS-Zertifizierungsstelle { #ad-cs-certification-authority-database }

## Was die Datenbank aufzeichnet { #what-the-database-records }

Eine Zertifizierungsstelle der Active Directory-Zertifikatdienste (AD CS) speichert jede Zertifikatanforderung, die
sie erhält, in einer ESE-Datenbank, die nach der Zertifizierungsstelle benannt ist. Vier ihrer Tabellen zeigen, wer
welches Zertifikat angefordert hat und was aus der Anforderung wurde:

- `Requests`: eine Zeile pro Anforderung, mit dem Konto, für das sie bestimmt ist (`$RequesterName`), dem Konto, das
  sie eingereicht hat (`$CallerName`), den Zeitpunkten, zu denen die Zertifizierungsstelle sie erhalten und
  abgeschlossen hat, ihrem Ergebnis (ausgestellt, ausstehend, abgelehnt, fehlgeschlagen oder gesperrt), dem
  Statuscode und der Statusmeldung sowie Zeitpunkt und Grund der Sperrung.
- `Certificates`: das ausgestellte Zertifikat und die Kopie seiner Felder, die die Zertifizierungsstelle aufbewahrt
  (Seriennummer, Gültigkeit, Antragsteller, Vorlage, Schlüssellänge, SHA-1-Hash).
- `RequestAttributes`: die Name-Wert-Paare, die mit der Anforderung kamen, etwa die Vorlage, der anfordernde Computer
  und ein `SAN`-Attribut.
- `CertificateExtensions`: die Erweiterungen des Zertifikats oder einer nicht ausgestellten Anforderung, jeweils mit
  der Angabe, wer sie hinzugefügt hat (die Anforderung, das Richtlinienmodul, ein Administrator).

Juntei schreibt einen Datensatz pro Anforderung, verknüpft mit den drei anderen Tabellen. Es dekodiert das
ausgestellte Zertifikat: Seriennummer, Gültigkeit, Antragsteller (Subject) und Aussteller, die alternativen
Antragstellernamen (UPN, DNS-Name, E-Mail-Adresse, URL und weitere), die erweiterten Schlüsselverwendungen und
Anwendungsrichtlinien, die Vorlage und die SID-Erweiterung (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Es
weist darauf hin, wenn die Anforderung oder ihr Zertifikat eine andere Identität als den Anforderer nennt, und gibt an,
ob das Zertifikat die Clientauthentifizierung erlaubt. Bei ESC1 kann ein Benutzer beispielsweise ein Zertifikat mit dem Namen eines Domänenadministrators erhalten haben. Prüfen Sie die Zertifikatzuordnung auf dem Domänencontroller und suchen Sie nach eigenständigen Anmeldebelegen.

<span class="evidence-strength">Bestmögliche Schlussfolgerung:</span> Die Zertifizierungsstelle hat die Anforderung
zum aufgezeichneten Zeitpunkt vom anfordernden Konto erhalten und sie wie aufgezeichnet mit einem Zertifikat
beantwortet, abgelehnt oder nicht verarbeiten können; ein ausgestelltes Zertifikat nennt die aufgezeichneten
Identitäten und erlaubt die aufgezeichneten Verwendungszwecke.

## Speicherort und Sicherung { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Die Registrierungswerte `DBDirectory` und `DBLogDirectory` unter
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` können die Datenbank und ihre Protokolle in einen
anderen Ordner verlegen. Der Zertifikatdienst hält die Datenbank geöffnet, solange er läuft: Sichern Sie den gesamten
Ordner `CertLog` mit einem forensischen Sicherungswerkzeug oder aus einer Volumeschattenkopie, oder verwenden Sie eine
mit `certutil -backupDB` erstellte Sicherung, die die Datenbank und ihre Protokolle enthält.

!!! warning "„Dirty“-Datenbanken"
    Eine von einer laufenden Zertifizierungsstelle kopierte Datenbank ist meist „dirty“: Die neuesten Anforderungen
    und Änderungen können noch nur in ihren Transaktionsprotokollen stehen. Juntei spielt die Protokolle neben der
    Datenbank im Arbeitsspeicher ein, ohne eine Datei zu verändern, und weist darauf hin. `--no-log-replay` liest die
    Datenbank so, wie sie gesichert wurde. Siehe [ESE-Log-Wiedergabe](../commands/ese-recover.md).

`-d` prüft `.edb`-Dateien in `CertLog` und erkennt weitere CA-Datenbanken an der Tabelle `Requests`. Bei einer verschobenen Datenbank geben Sie den gesamten Rechner einschließlich der gesicherten Struktur `SYSTEM` an. `auto-parse` sucht über `DBDirectory`, `DBLogDirectory` und `DBSystemDirectory` nach Datenbank, Protokollen und Prüfpunkt auf den erfassten Laufwerken dieses Rechners. Ein einzelnes gewähltes Laufwerk begrenzt die Suche. Bei nicht registrierten Sicherungen in Abbildern werden die ersten 4 MiB der ESE-Datei geprüft. Übersehene Dateien lassen sich mit `-f` angeben.

## Hinweise für die Analyse { #analyst-cautions }

- **Ein Hinweis ist ein Anhaltspunkt, kein Urteil.** Webserverzertifikate nennen Hostnamen, Registrierungs-Agents
  fordern Zertifikate für andere Benutzer an, und ein umbenanntes Konto behält seine Zertifikate. Lesen Sie die
  Vorlage, den Aufrufer und die Anforderungsattribute, bevor Sie urteilen.
- **Anforderer und Aufrufer.** `Requester` ist das Konto, für das das Zertifikat bestimmt ist; `Caller` hat die
  Anforderung eingereicht. Beide unterscheiden sich, wenn ein Registrierungs-Agent ein Zertifikat im Namen eines
  anderen Benutzers anfordert (ESC3 missbraucht das).
- Vergleichen Sie die CA-Spalte `UPN` (`$UPN`) mit dem SAN des Zertifikats. Die CA kann einen vor der Registrierung geänderten Namen erfassen. Auch bei Übereinstimmung gibt es bei Clientauthentifizierung einen Hinweis, wenn eine frühere Ausstellung für dieses Konto abweicht. Ebenso, wenn der UPN vom Kontonamen abweicht und keinen Domänenteil hat oder ein Computerkonto, den integrierten Administrator oder ein anderes Konto nennt, das bei dieser CA Zertifikate beantragt hat. Ein UPN, der nur vom Kontonamen abweicht, etwa im E-Mail-Format, erhält keinen Hinweis. Prüfen Sie Änderungen von `userPrincipalName` im Ereignis [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) auf dem Domänencontroller. Die Datenbank allein belegt weder ESC9 noch ESC10.
- **SIDs werden innerhalb der Datenbank verglichen.** Eine SID wird einem Konto nur über dessen eigene Zertifikate in
  derselben Datenbank zugeordnet. Ohne diese wird nur das integrierte Administratorkonto einer Domäne (RID 500)
  erkannt.
- **Eine abgelehnte oder fehlgeschlagene Anforderung zeigt, was angefordert wurde.** Ihre Namen und
  Verwendungszwecke stammen aus ihren Zeilen in `CertificateExtensions` (`ExtensionSource` ist
  `CertificateExtensions`), nicht aus einem Zertifikat.
- **Die Uhr der Zertifizierungsstelle.** `SubmittedTime`, `ResolvedTime` und `RevokedTime` sind die Zeiten der
  Zertifizierungsstelle in UTC. `NotBefore` liegt meist 10 Minuten vor der Einreichung, um Abweichungen zwischen den
  Uhren auszugleichen. `RevocationEffectiveTime` wählt der Administrator, der das Zertifikat gesperrt hat; der Wert
  kann in der Vergangenheit liegen.
- Die Veröffentlichung belegt weder eine Prüfung durch einen Domänencontroller noch eine erfolgreiche Anmeldung.
- **Lücken beweisen keine Löschung.** Administratoren können Zeilen löschen (`certutil -deleterow`), aber ESE kann
  nach einem Neustart der Zertifizierungsstelle auch eine `RequestID` überspringen: Die synthetische Testdatenbank von
  Juntei, geschrieben mit der ESE von Windows selbst, hat eine solche Lücke.

## Mit Juntei parsen { #parse-with-juntei }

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

CSV ist das Standarddateiformat. Mit `-t json` oder `-t jsonl` ohne `-o` werden die Datensätze auf stdout ausgegeben.
Andernfalls erscheint ohne `-o` nur eine Zusammenfassung: die Anforderungen nach Ergebnis, die dekodierten
Zertifikate, die Anforderungen mit Identitätshinweisen und diejenigen, deren Zertifikat die Clientauthentifizierung für
eine andere Identität erlaubt. Mit `-C` überschreiben Sie eine vorhandene Ausgabe. Die Ausgabe wird niemals über eine
der Eingabedateien geschrieben, auch nicht mit `-C`.

Anträge sind nach Datenbankpfad und `RequestID` geordnet. Zertifikate ohne Antrag bleiben erhalten. `Problems` und das Protokoll weisen auf Lücken und Dekodierfehler hin.

## Ausgabefelder { #output-fields }

| Feld | Interpretation |
|---|---|
| `SubmittedTime` | Wann die Zertifizierungsstelle die Anforderung erhalten hat (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Wann sie das Zertifikat ausgestellt, die Anforderung abgelehnt oder als fehlgeschlagen abgeschlossen hat (`ResolvedWhen`, UTC); bei einer Anforderung, die aus der Warteschlange der ausstehenden Anforderungen ausgestellt wurde, der Zeitpunkt der Ausstellung. |
| `RevokedTime` | Wann die Sperrung erfasst wurde (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | Ab wann die Sperrung gilt (`RevokedEffectiveWhen`, UTC), wie vom Administrator festgelegt. |
| `RequestID` | Die Nummer der Anforderung in der Datenbank. |
| `Disposition`, `DispositionValue` | Was aus der Anforderung wurde, und der gespeicherte Zahlenwert (siehe [Dispositionen](#dispositions)). |
| `Requester` | Das Konto, für das die Anforderung bestimmt ist (`DOMAIN\user`; Computerkonten enden auf `$`). |
| `Caller` | Das Konto, das die Anforderung eingereicht hat. |
| `RequestMachine` | Der DNS-Name des anfordernden Computers aus dem Attribut `rmd` oder sein Name aus `ccm`. |
| `Template` | Der Name der Vorlage: das Attribut `CertificateTemplate`, die Erweiterung mit dem Vorlagennamen im Zertifikat oder `$CertificateTemplate` der Zertifizierungsstelle, wenn dies ein Name ist. |
| `TemplateOID` | Der Objektbezeichner der Vorlage, bei Vorlagen ab Version 2. |
| `SubjectDN` | Der Antragsteller des Zertifikats, wie die Zertifizierungsstelle ihn aufgezeichnet hat oder wie er im Zertifikat steht. |
| `RequestSubjectDN` | Der Antragsteller, den die Anforderung verlangt hat. |
| `UPN` | `$UPN` der Zertifizierungsstelle (siehe die Hinweise oben). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Die alternativen Antragstellernamen dieser Arten. |
| `SanSID` | Die SIDs in SAN-URLs der Form `tag:microsoft.com,2022-09-14:sid:<SID>` für die starke Zertifikatzuordnung. |
| `SanOther` | Die übrigen alternativen Antragstellernamen: `GUID={…}` (die GUID des Verzeichnisobjekts eines Computers), `IP=`, `DirName=`, `RID=` und `<OID>=#<hex>` für andere Namen. |
| `ExtensionSID` | Die SID in der SID-Erweiterung, die Windows für die starke Zertifikatzuordnung verwendet. |
| `ExtensionSource` | Woraus die Namen, Verwendungszwecke und die SID gelesen wurden: `Certificate` oder `CertificateExtensions` bei einer Anforderung ohne Zertifikat. |
| `RequestedSAN` | Das Anforderungsattribut `SAN`, wie der Anforderer es gesendet hat (`upn=…&dns=…`). Die Zertifizierungsstelle verwendet es nur, wenn `EDITF_ATTRIBUTESUBJECTALTNAME2` gesetzt ist (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | Die Verwendungszwecke in den beiden Erweiterungen, mit Namen (Objektbezeichner ohne Namen bleiben unverändert). |
| `ClientAuthentication` | Die Verwendungszwecke, mit denen sich das Zertifikat zur Clientauthentifizierung eignet: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` oder `Any Purpose`, oder `No EKU (any purpose)` bei einem Zertifikat, das keine der beiden Erweiterungen hat. Leer, wenn kein Zertifikat dekodiert wurde. |
| `IdentityNotes` | Wo die Anforderung oder ihr Zertifikat eine andere Identität nennt (siehe [Identitätshinweise](#identity-notes)). |
| `SerialNumber` | Die Seriennummer des Zertifikats, hexadezimal in Kleinbuchstaben. |
| `NotBefore`, `NotAfter` | Die Gültigkeit des Zertifikats (UTC, ganze Sekunden). |
| `CertificateHash` | Der SHA-1-Hash (Fingerabdruck) des Zertifikats. |
| `KeyAlgorithm`, `KeyLength` | Algorithmus und Länge des öffentlichen Schlüssels in Bit. |
| `IssuerDN` | Der Aussteller des Zertifikats. |
| `RequestType`, `RequestTypeValue` | Das Format der Anforderung und wie sie einging (`PKCS10, Full Response`), sowie der gespeicherte Zahlenwert. |
| `RequestFlags`, `RequestFlagsValue` | Die Flags der Anforderung mit Namen (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` und weitere) sowie der gespeicherte Zahlenwert. |
| `StatusCode`, `Status` | Das Ergebnis als HRESULT und sein Name (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | Die Meldung der Zertifizierungsstelle, etwa `Denied by Policy Module` mit dem Grund oder `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Warum das Zertifikat gesperrt wurde (`Key compromise`, `Superseded`, `Certificate hold` und weitere), sowie der gespeicherte Zahlenwert. Leer, sofern das Zertifikat nicht gesperrt wurde. |
| `RequestAttributes` | Jedes Anforderungsattribut als `name=value`. |
| `Extensions` | Jede Zeile von `CertificateExtensions` zur Anforderung: Objektbezeichner, Name, wer sie hinzugefügt hat und ob sie kritisch oder deaktiviert ist. |
| `SourceFile` | Die Datenbank, relativ zum Eingabeverzeichnis. |
| `Problems` | Was nicht gelesen werden konnte, und Spalten der Zertifizierungsstelle, die nicht zum Zertifikat passen. Nicht unterdrücken. |

JSON und JSONL behalten dieselben Felder in derselben Reihenfolge: Zahlen bleiben Zahlen, Listen sind Arrays, und
leere Werte sind `null`. In CSV werden Listenelemente durch `|` getrennt.

## Dispositionen { #dispositions }

| Wert | `Disposition` | Bedeutung |
|---:|---|---|
| 8 | `Active` | Wird bearbeitet |
| 9 | `Pending` | Wartet darauf, dass ein Zertifikat-Manager sie genehmigt oder ablehnt |
| 12 | `Foreign certificate` | Ein Zertifikat, das aus einer anderen Zertifizierungsstelle importiert wurde |
| 15 | `CA certificate` | Das eigene Zertifikat der Zertifizierungsstelle |
| 16 | `CA certificate chain` | Ein Zertifikat aus der Kette der Zertifizierungsstelle |
| 17 | `KRA certificate` | Ein Zertifikat eines Schlüsselwiederherstellungs-Agents |
| 20 | `Issued` | Ausgestellt |
| 21 | `Revoked` | Ausgestellt, dann gesperrt |
| 30 | `Failed` | Die Zertifizierungsstelle konnte sie nicht verarbeiten, zum Beispiel bei einer Anforderung, die keine Vorlage nennt |
| 31 | `Denied` | Vom Richtlinienmodul oder einem Zertifikat-Manager abgelehnt |

## Identitätshinweise { #identity-notes }

Jeder Hinweis nennt, was gefunden wurde, in dieser Reihenfolge:

| Hinweis | Wann |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Einer der sechs Hinweise darunter, bis einschließlich des Hinweises zu RID 500, liegt vor, und das Zertifikat erlaubt die Clientauthentifizierung (die Verwendungszwecke werden aufgeführt). |
| `SAN UPN … does not match the requester …` | Der Benutzerteil des UPN ist nicht der Name des anfordernden Kontos, und der UPN ist nicht `$UPN` der Zertifizierungsstelle. |
| `SAN DNS name … does not match the requesting computer …` | Ein Computer hat ein Zertifikat für einen Hostnamen angefordert, der nicht sein eigener ist (übergeordnete Domänen seines eigenen Namens werden nicht vermerkt). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Ein Benutzer hat ein Zertifikat zur Clientauthentifizierung angefordert, das einen Host nennt. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | Die SID in der SID-Erweiterung oder einer SAN-URL gehört einem anderen Konto, belegt durch dessen eigenes Zertifikat in der Datenbank. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Die eigenen Zertifikate des Anforderers enthalten eine andere SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | Die SID endet auf `-500`, der Anforderer ist kein Konto namens `Administrator`, und kein Zertifikat in der Datenbank zeigt, wem sie gehört. |
| `SAN URL SID … differs from the SID extension …` | Das Zertifikat nennt zwei verschiedene SIDs. |
| `The SAN request attribute asked for … (…)` | Das Attribut `SAN` verlangte einen UPN, einen DNS-Namen oder eine SID-URL, die nicht dem Anforderer gehören; dazu, ob das ausgestellte Zertifikat sie enthält. |
| `Submitted by … on behalf of …` | Der Aufrufer ist nicht der Anforderer. |
| `SAN UPN … matches the CA record …` | SAN und gespeicherter UPN stimmen überein, weichen aber von einem früheren Antrag desselben Kontos oder auf verdächtige Weise vom Kontonamen ab (siehe Hinweise oben). Prüfen Sie UPN-Änderungen vor der Registrierung. |

## Zertifikatsperrlisten (CRLs) { #crls }

Mit `--crl-output` zusätzlich zu `-o` speichern Sie die Tabelle `CRLs` im gleichen Format mit einer Zeile pro Liste, auch für leere Listen. `auto-parse` schreibt `Accounts/CertLog-CRLs.csv` oder die entsprechende JSON-Datei. `super-timeline` zeigt die erste Veröffentlichung und einen zeitlich abweichenden letzten Versuch. Planzeiten entfallen.

| Feld | Interpretation |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | Aussteller und CA-Schlüssel, Zeile, Partition, Listennummer, Typ und Mindestbasisnummer. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | Gültigkeit, Wirksamkeit und geschätzter Abschluss der Verteilung. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | Erste Veröffentlichung, letzter Versuch und nächster Termin. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | Versuche, Flags, Rohwert, Status und Details. Null bedeutet, dass die CA Erfolg meldete. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | Gespeicherte Anzahl, Seriennummern und daraus entfernte Nummern. |
| `SHA256`, `SourceFile`, `Problems` | Hash der kodierten Liste, Quelldatenbank und Lesefehler. |

Vergleichen Sie die Seriennummer mit der Basisliste und den zugehörigen Deltas. Eine Entfernung (Grund 8) kann eine vorläufige Sperre aufheben. Pro Liste erscheinen maximal die ersten 65.536 Seriennummern mit einem Hinweis bei Kürzung. Juntei prüft die Signatur nicht. Pro Zeile werden bis zu 16 MiB an langen Werten gelesen. Prüfen Sie Lesefehler, wenn Seriennummern in großen Listen fehlen.

## Verhalten in der Zeitleiste { #timeline-behavior }

`auto-parse` speichert die Datensätze als `Accounts/CertLog.csv` (bzw. `.json`/`.jsonl`) und fügt sie der kombinierten
Zeitleiste `-j` hinzu; `-Z` konvertiert jedes Zeitfeld, einschließlich `NotBefore` und `NotAfter`.
`super-timeline` erzeugt bis zu drei Ereignisse pro Anforderung, mit dem Anforderer als Benutzer und als Pfad dem
ersten SAN-UPN, andernfalls dem ersten SAN-DNS-Namen, andernfalls dem Antragsteller:

| Feld | Ereignis |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` oder `AD CS certificate request resolved` für die übrigen Dispositionen |
| `RevokedTime` | `AD CS certificate revoked` |

Die Gültigkeit, der Zeitpunkt, ab dem die Sperrung gilt, und die Identitätshinweise bleiben in den Details.

## Untersuchungsstrategie { #investigation-strategy }

1. Beginnen Sie mit der Zahl der Zertifikate zur Clientauthentifizierung für eine andere Identität in der
   Zusammenfassung, und lesen Sie in diesen Datensätzen `IdentityNotes`, `Template` und `RequestAttributes`.
2. Suchen Sie bei einem verdächtigen Zertifikat in den Security-Protokollen der Domänencontroller nach
   Kerberos-Authentifizierungen damit (Ereignis 4768 mit Zertifikatfeldern) und nach Schannel-Anmeldungen, und suchen
   Sie die Seriennummer und den Fingerabdruck in anderen Beweisquellen.
3. Prüfen Sie, welche Vorlagen mit einem `SAN`-Attribut oder einem in der Anforderung angegebenen Antragsteller
   verwendet wurden und welche Konten sie angefordert haben; vergleichen Sie dies mit den Einstellungen der Vorlagen in
   Active Directory.
4. Vergleichen Sie `Caller` und `Requester`, um Aktivitäten von Registrierungs-Agents zu erkennen, und lesen Sie
   `DispositionMessage`, um Anforderungen zu finden, die ein Zertifikat-Manager erneut übermittelt hat.
5. Prüfen Sie, ob verdächtige Zertifikate gesperrt wurden (`RevokedTime`) und ob seitdem eine CRL veröffentlicht
   wurde, die sie aufführt.

## Getestete Versionen { #tested-versions }

Die Tests verwenden eine öffentliche Datenbank einer Zertifizierungsstelle unter Windows Server 2019 aus den Tests von
fox-it/dissect.database, mit drei ESC1-Anforderungen, und eine synthetische Datenbank, die mit der ESE von Windows 11
selbst im selben Layout geschrieben und mit ihren Transaktionsprotokollen „dirty“ belassen wurde. Jedes Feld jeder
Anforderung wurde mit einer Auswertung durch dissect.database und das Python-Paket `cryptography` verglichen; siehe
[Parservalidierung](../resources/validation.md#ad-cs-certification-authority-database).

## Weitere Informationen { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, Änderungen an der zertifikatbasierten Authentifizierung auf Windows-Domänencontrollern](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Benutzerzugriffsprotokollierung (UAL)](ual.md): Clients der Rolle der Zertifizierungsstelle, nach Tagen
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
