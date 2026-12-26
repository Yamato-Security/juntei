# Banco de dados da autoridade de certificação do AD CS { #ad-cs-certification-authority-database }

## O que o banco de dados registra { #what-the-database-records }

Uma autoridade de certificação (AC) dos Serviços de Certificados do Active Directory (AD CS) guarda todas as
solicitações de certificado que recebe em um banco de dados ESE com o nome da AC. Quatro das suas tabelas dizem
quem pediu qual certificado e o que aconteceu com a solicitação:

- `Requests`: uma linha por solicitação, com a conta a que ela se destina (`$RequesterName`), a conta que a
  enviou (`$CallerName`), quando a AC a recebeu e a resolveu, sua disposição (emitida, pendente, negada, com
  falha ou revogada), o código e a mensagem de status, e o horário e o motivo da revogação.
- `Certificates`: o certificado emitido e a cópia que a AC guarda dos seus campos (número de série, validade,
  entidade, modelo, comprimento da chave, hash SHA-1).
- `RequestAttributes`: os pares nome-valor que vieram com a solicitação, como o modelo, o computador
  solicitante e um atributo `SAN`.
- `CertificateExtensions`: as extensões do certificado, ou de uma solicitação que não foi emitida, com quem
  adicionou cada uma (a solicitação, o módulo de política, um administrador).

O Juntei grava um registro por solicitação, unido às outras três tabelas. Ele decodifica o certificado emitido
para obter o número de série, a validade, a entidade e o emissor, os nomes alternativos da entidade (UPN, nome
DNS, endereço de e-mail, URL e outros), os usos avançados de chave e as políticas de aplicativo, o modelo e a
extensão de SID (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Ele anota quando a solicitação ou o seu
certificado indica uma identidade diferente da do solicitante, e se o certificado permite autenticação de
cliente. É assim que aparece um abuso de modelo de certificado como o ESC1: um usuário pede um certificado em
nome de um administrador do domínio e, com ele, consegue fazer logon como esse administrador.

<span class="evidence-strength">Melhor conclusão:</span> a AC recebeu a solicitação da conta solicitante no
horário registrado e a emitiu, negou ou não conseguiu processá-la, conforme registrado; um certificado emitido
indica as identidades registradas e permite as finalidades registradas.

## Localização e coleta { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Os valores do Registro `DBDirectory` e `DBLogDirectory` em
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` podem mover o banco de dados e seus logs para
outra pasta. O serviço da AC mantém o banco de dados aberto enquanto está em execução: colete a pasta `CertLog`
inteira com um coletor forense ou a partir de uma cópia de sombra de volume, ou use um backup feito com
`certutil -backupDB`, que contém o banco de dados e seus logs.

!!! warning "Bancos de dados sujos"
    Um banco de dados copiado de uma AC em execução costuma estar sujo (dirty): as solicitações e alterações
    mais recentes ainda podem estar apenas nos seus logs de transação. O Juntei reproduz em memória os logs que
    estão ao lado do banco de dados, sem alterar nenhum arquivo, e informa isso. `--no-log-replay` lê o banco de
    dados como foi coletado. Consulte [Reprodução de logs do ESE](../commands/ese-recover.md).

Com `-d`, o Juntei lê todos os arquivos `.edb` de uma pasta chamada `CertLog` e todos os outros arquivos `.edb`
cujo catálogo tem a tabela `Requests` da AC (um banco de dados movido ou um backup). O `auto-parse` e o staging
de imagens de disco procuram apenas em pastas `CertLog`, e os logs precisam estar ao lado do banco de dados.

## Cuidados para o analista { #analyst-cautions }

- **Uma observação é uma pista, não um veredito.** Certificados de servidores web indicam nomes de host, agentes
  de registro solicitam certificados para outros usuários, e uma conta renomeada mantém seus certificados. Leia o
  modelo, o remetente e os atributos da solicitação antes de decidir.
- **Solicitante e remetente.** `Requester` é a conta a que o certificado se destina; `Caller` enviou a
  solicitação. Eles diferem quando um agente de registro faz o registro em nome de outro usuário (o ESC3 abusa
  disso).
- **`UPN` é o registro da AC, não o do certificado.** Nos bancos de dados testados, `$UPN` contém o UPN do
  solicitante no Active Directory quando o modelo monta a entidade a partir do Active Directory, e fica vazio
  quando a entidade é fornecida na solicitação. A MS-CSRA da Microsoft o descreve como o UPN do nome alternativo
  da entidade. O Juntei considera um UPN de SAN igual a ele como sendo do próprio solicitante; por isso, uma conta
  cujo UPN foi alterado no Active Directory antes do registro (ESC9 e ESC10) não recebe observação.
- **Os SIDs são comparados dentro do banco de dados.** Um SID só é associado a uma conta pelos certificados da
  própria conta no mesmo banco de dados. Sem eles, apenas a conta Administrator interna de um domínio (RID 500) é
  reconhecida.
- **Uma solicitação negada ou com falha mostra o que foi pedido.** Seus nomes e finalidades vêm das suas linhas
  em `CertificateExtensions` (`ExtensionSource` é `CertificateExtensions`), não de um certificado.
- **O relógio da AC.** `SubmittedTime`, `ResolvedTime` e `RevokedTime` são horários da AC em UTC.
  `NotBefore` costuma ficar 10 minutos antes do envio, para compensar diferenças entre relógios.
  `RevocationEffectiveTime` é escolhido pelo administrador que revogou o certificado e pode estar no passado.
- **Revogado não quer dizer inutilizável.** Um certificado revogado continua funcionando até que os
  controladores de domínio vejam uma CRL que o liste.
- **Lacunas não provam exclusão.** Administradores podem excluir linhas (`certutil -deleterow`), mas o ESE
  também pode pular um `RequestID` depois que a AC é reiniciada: o banco de dados de teste sintético do Juntei,
  gravado pelo próprio ESE do Windows, tem uma lacuna assim.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV é o formato de arquivo padrão. Com `-t json` ou `-t jsonl` e sem `-o`, os registros vão para stdout. Nos
demais casos sem `-o`, apenas um resumo é exibido: as solicitações por disposição, os certificados
decodificados, as solicitações com observações de identidade e aquelas cujo certificado permite autenticação de
cliente para outra identidade. Adicione `-C` para sobrescrever uma saída existente. A saída nunca é gravada sobre
um dos arquivos de entrada, mesmo com `-C`.

Os registros saem banco de dados por banco de dados, na ordem dos caminhos, e por `RequestID`. Uma linha de
certificado sem linha de solicitação vira um registro próprio, com uma observação em `Problems`. Danos não
interrompem a execução: uma página que não pode ser lida, uma tabela ausente ou um certificado que não pode ser
decodificado mantém tudo o que pôde ser lido, e `Problems` ou as mensagens informam o que estava errado. A tabela
`CRLs` não é lida.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `SubmittedTime` | Quando a AC recebeu a solicitação (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Quando a AC a emitiu, a negou ou registrou a falha (`ResolvedWhen`, UTC); para uma solicitação emitida a partir da fila de pendentes, quando ela foi emitida. |
| `RevokedTime` | Quando a revogação foi registrada (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | A partir de quando a revogação vale (`RevokedEffectiveWhen`, UTC), conforme definido pelo administrador. |
| `RequestID` | O número da solicitação no banco de dados. |
| `Disposition`, `DispositionValue` | O que aconteceu com a solicitação e o número armazenado (consulte [Disposições](#dispositions)). |
| `Requester` | A conta a que a solicitação se destina (`DOMAIN\user`; contas de computador terminam com `$`). |
| `Caller` | A conta que enviou a solicitação. |
| `RequestMachine` | O nome DNS do computador solicitante, do atributo `rmd`, ou o nome dele, de `ccm`. |
| `Template` | O nome do modelo: o atributo `CertificateTemplate`, a extensão de nome de modelo do certificado ou o `$CertificateTemplate` da AC, quando ele é um nome. |
| `TemplateOID` | O identificador de objeto do modelo, para modelos da versão 2 em diante. |
| `SubjectDN` | A entidade do certificado como a AC a registrou, ou como o certificado a contém. |
| `RequestSubjectDN` | A entidade que a solicitação pediu. |
| `UPN` | O `$UPN` da AC (consulte os cuidados acima). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Os nomes alternativos da entidade desses tipos. |
| `SanSID` | Os SIDs em URLs de SAN na forma de mapeamento forte `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | Os outros nomes alternativos da entidade: `GUID={…}` (o GUID do objeto de diretório de um computador), `IP=`, `DirName=`, `RID=` e `<OID>=#<hex>` para outros nomes. |
| `ExtensionSID` | O SID na extensão de SID, que o Windows usa para o mapeamento forte de certificados. |
| `ExtensionSource` | De onde os nomes, as finalidades e o SID foram lidos: `Certificate`, ou `CertificateExtensions` para uma solicitação sem certificado. |
| `RequestedSAN` | O atributo de solicitação `SAN`, como o solicitante o enviou (`upn=…&dns=…`). A AC só o usa quando `EDITF_ATTRIBUTESUBJECTALTNAME2` está definido (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | As finalidades das duas extensões, por nome (identificadores de objeto sem nome ficam como estão). |
| `ClientAuthentication` | As finalidades que permitem que o certificado autentique um cliente: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` ou `Any Purpose`, ou `No EKU (any purpose)` para um certificado sem nenhuma das duas extensões. Vazio quando nenhum certificado foi decodificado. |
| `IdentityNotes` | Onde a solicitação ou o seu certificado indica outra identidade (consulte [Observações de identidade](#identity-notes)). |
| `SerialNumber` | O número de série do certificado, em hexadecimal minúsculo. |
| `NotBefore`, `NotAfter` | A validade do certificado (UTC, segundos inteiros). |
| `CertificateHash` | O hash SHA-1 (impressão digital) do certificado. |
| `KeyAlgorithm`, `KeyLength` | O algoritmo da chave pública e o seu comprimento em bits. |
| `IssuerDN` | O emissor do certificado. |
| `RequestType`, `RequestTypeValue` | O formato da solicitação e como ela chegou (`PKCS10, Full Response`), e o número armazenado. |
| `RequestFlags`, `RequestFlagsValue` | As flags da solicitação por nome (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` e outras), e o número armazenado. |
| `StatusCode`, `Status` | O resultado como HRESULT e o seu nome (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | A mensagem da AC, como `Denied by Policy Module` com o motivo, ou `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Por que o certificado foi revogado (`Key compromise`, `Superseded`, `Certificate hold` e outros), e o número armazenado. Vazio, a menos que o certificado tenha sido revogado. |
| `RequestAttributes` | Todos os atributos da solicitação como `name=value`. |
| `Extensions` | Todas as linhas de `CertificateExtensions` da solicitação: identificador de objeto, nome, quem a adicionou e se é crítica ou está desativada. |
| `SourceFile` | O banco de dados, relativo ao diretório de entrada. |
| `Problems` | O que não pôde ser lido, e colunas da AC que não conferem com o certificado. Não suprima. |

JSON e JSONL mantêm os mesmos campos na mesma ordem: números continuam números, listas são arrays e valores
vazios são `null`. Em CSV, os itens de uma lista são separados por `|`.

## Disposições { #dispositions }

| Valor | `Disposition` | Significado |
|---:|---|---|
| 8 | `Active` | Em processamento |
| 9 | `Pending` | Aguardando que um gerenciador de certificados a emita ou negue |
| 12 | `Foreign certificate` | Um certificado importado de outra AC |
| 15 | `CA certificate` | O próprio certificado da AC |
| 16 | `CA certificate chain` | Um certificado da cadeia da AC |
| 17 | `KRA certificate` | Um certificado de agente de recuperação de chave |
| 20 | `Issued` | Emitida |
| 21 | `Revoked` | Emitida e depois revogada |
| 30 | `Failed` | A AC não conseguiu processá-la, por exemplo uma solicitação que não indica nenhum modelo |
| 31 | `Denied` | Negada pelo módulo de política ou por um gerenciador de certificados |

## Observações de identidade { #identity-notes }

Cada observação diz o que foi encontrado, nesta ordem:

| Observação | Quando |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Uma das seis observações abaixo dela, até a observação do RID 500, está presente e o certificado permite autenticação de cliente (as finalidades são listadas). |
| `SAN UPN … does not match the requester …` | A parte de usuário do UPN não é o nome da conta solicitante, e o UPN não é o `$UPN` da AC. |
| `SAN DNS name … does not match the requesting computer …` | Um computador solicitou um certificado para um nome de host que não é o seu (os domínios pais do seu próprio nome não geram observação). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Um usuário solicitou um certificado de autenticação de cliente que indica um host. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | O SID na extensão de SID ou em uma URL de SAN pertence a outra conta, segundo o próprio certificado dessa conta no banco de dados. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Os próprios certificados do solicitante contêm outro SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | O SID termina em `-500`, o solicitante não é uma conta chamada `Administrator` e nenhum certificado no banco de dados diz de quem ele é. |
| `SAN URL SID … differs from the SID extension …` | O certificado indica dois SIDs diferentes. |
| `The SAN request attribute asked for … (…)` | O atributo `SAN` pediu um UPN, um nome DNS ou uma URL de SID que não é do solicitante; a observação diz também se o certificado emitido o contém. |
| `Submitted by … on behalf of …` | O remetente não é o solicitante. |

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `Accounts/CertLog.csv` (ou `.json`/`.jsonl`) e os adiciona à linha do
tempo combinada `-j`; `-Z` converte todos os campos de horário, inclusive `NotBefore` e `NotAfter`. O
`super-timeline` gera até três eventos por solicitação, com o solicitante como usuário e, como caminho, o
primeiro UPN de SAN, na falta dele o primeiro nome DNS de SAN, ou então a entidade:

| Campo | Evento |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` ou, para as outras disposições, `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

A validade, o horário efetivo da revogação e as observações de identidade ficam nos detalhes.

## Estratégia de investigação { #investigation-strategy }

1. Comece pela contagem, no resumo, de certificados de autenticação de cliente para outra identidade, e leia
   `IdentityNotes`, `Template` e `RequestAttributes` desses registros.
2. Para um certificado suspeito, procure nos logs Security dos controladores de domínio autenticações Kerberos
   feitas com ele (evento 4768 com campos de certificado) e logons via Schannel, e procure o número de série e a
   impressão digital em outras evidências.
3. Verifique quais modelos foram usados com um atributo `SAN` ou com a entidade fornecida na solicitação, e
   quais contas os solicitaram; compare com as configurações dos modelos no Active Directory.
4. Compare `Caller` e `Requester` para encontrar atividade de agentes de registro, e `DispositionMessage` para
   encontrar solicitações que um gerenciador de certificados reenviou.
5. Verifique se os certificados suspeitos foram revogados (`RevokedTime`) e se, desde então, foi publicada uma
   CRL que os liste.

## Versões testadas { #tested-versions }

Os testes usam um banco de dados público de uma AC do Windows Server 2019, dos testes do
fox-it/dissect.database, com três solicitações ESC1, e um banco de dados sintético gravado pelo próprio ESE do
Windows 11 no mesmo layout, deixado sujo com seus logs de transação. Todos os campos de todas as solicitações
foram comparados com uma leitura feita pelo dissect.database e pelo pacote `cryptography` do Python; consulte
[Validação dos analisadores](../resources/validation.md#ad-cs-certification-authority-database).

## Mais detalhes { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, certificate-based authentication changes on Windows domain controllers](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Registro de acesso do usuário (UAL)](ual.md): os clientes da função da AC, por dia
