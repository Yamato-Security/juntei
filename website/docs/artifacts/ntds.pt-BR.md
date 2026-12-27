# Contas do Active Directory { #active-directory-accounts }

## O que o banco de dados registra { #what-the-database-records }

Um controlador de domínio mantém a sua cópia do Active Directory no `ntds.dit`, um banco de dados ESE. Cada
objeto do domínio é uma linha da sua `datatable`: usuários, computadores, grupos, contas de serviço
gerenciadas, contas de confiança e entidades de segurança externas, que representam contas de outros domínios
e identidades bem conhecidas. Um catálogo global também guarda uma cópia parcial somente leitura dos outros
domínios da floresta. As associações a grupos são linhas da `link_table`, uma para cada valor do atributo
`member` de cada grupo.

O `parse-ese ntds` lista todas as entidades de segurança do banco de dados, inclusive as excluídas, com:

- a identidade: nome da conta, UPN, SID, RID, nome distinto e GUID do objeto
- o estado da conta: os flags de `userAccountControl` por nome, `adminCount`, grupo primário, escopo e tipo
  do grupo, SPNs e delegação
- a descrição, o nome de host e o sistema operacional
- os horários: criação, alteração, definição da senha, os dois tipos de último logon, última senha incorreta,
  expiração e exclusão
- as associações diretas a grupos, por nome e SID, com o horário em que cada uma foi adicionada, e as
  associações já removidas, com o horário da remoção

Ele responde a perguntas como: quais contas foram criadas ou excluídas perto de uma intrusão, quais contas
podem delegar, quais estão marcadas como protegidas por `adminCount`, quais contas fizeram logon neste
controlador de domínio e quando, e quem foi adicionado a um grupo privilegiado e quando.

Hashes de senha, históricos de senhas, chaves do Kerberos, senhas de relações de confiança e outros segredos
nunca são lidos. Consulte [Segredos](#secrets).

## Localização e coleta { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

A pasta do banco de dados pode ser outra: o hive `SYSTEM` do controlador de domínio a indica em
`Services\NTDS\Parameters`, junto com as pastas dos logs de transação e do checkpoint, que podem estar em
outro volume. Colete a pasta inteira, com os logs. O banco de dados fica aberto enquanto o controlador de
domínio está em execução, então uma cópia tirada de uma cópia de sombra de volume costuma estar suja: as suas
alterações mais recentes ficam apenas nos logs. O Juntei os reproduz em memória, como descrito em
[Reprodução de logs do ESE](../commands/ese-recover.md). Uma cópia de instalação a partir de mídia
(`ntdsutil ifm`) já é consistente.

O banco de dados contém todos os hashes de senha do domínio, criptografados com uma chave guardada no hive
`SYSTEM`. O Juntei nunca os lê, mas eles continuam no arquivo: armazene-o e compartilhe-o como a parte mais
sensível das evidências.

Cada controlador de domínio tem a sua própria cópia. Os atributos replicados coincidem entre eles depois que a
replicação se atualiza; os atributos que não são replicados, como `lastLogon` e `badPasswordTime`, diferem.
Por isso, colete todos os controladores de domínio quando os logons importarem.

Uma instância do AD LDS (ADAM) mantém o seu diretório no `adamntds.dit`. O esquema dela não tem atributos de
conta, então o `parse-ese ntds` informa que não o leu, em vez de listar os seus objetos.

## Cuidados para o analista { #analyst-cautions }

- **Os horários têm significados diferentes.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` e `DeletionTime` são replicados: todos os controladores de domínio têm o mesmo valor.
  `LastLogon` e `BadPasswordTime` são exclusivos deste controlador de domínio, e `Changed` é quando este
  controlador de domínio gravou o objeto pela última vez, inclusive no caso de uma alteração replicada.
- **`LastLogonTimestamp` fica atrasado.** O Windows só o atualiza quando o valor armazenado é mais antigo que
  `msDS-LogonTimeSyncInterval` (14 dias por padrão, menos uma parte aleatória de até 5 dias), então ele pode
  estar até 14 dias atrás do logon mais recente. Ele serve para encontrar contas inativas, não para datar um
  logon.
- **Um horário vazio pode significar 0.** O Windows grava 0 para um logon ou uma senha incorreta que nunca
  aconteceu e para um `accountExpires` que nunca chega, o que 0x7FFFFFFFFFFFFFFF também significa. O Juntei
  deixa esses valores vazios em vez de gravar 1601 ou 30828. Um `PasswordLastSet` igual a 0 significa que a
  senha nunca foi definida ou precisa ser trocada no próximo logon.
- **Objetos excluídos perdem atributos.** Sem a Lixeira do AD, um objeto excluído vira um tombstone, que
  mantém apenas alguns atributos (entre eles o SID, o nome da conta e o último contêiner pai) e perde as suas
  associações a grupos. Com a Lixeira, um objeto excluído mantém os seus atributos durante o tempo de vida de
  objetos excluídos (180 dias por padrão) e depois vira um tombstone. Os tombstones são removidos depois do
  tempo de vida de tombstones (180 dias por padrão). `Deleted` é `true` nos dois casos.
- **Uma cópia parcial é parcial.** A cópia de outro domínio em um catálogo global contém apenas os atributos
  do conjunto parcial de atributos. Por padrão, isso deixa de fora `PasswordLastSet`, `LastLogon`,
  `BadPasswordTime`, `AdminCount` e o sistema operacional, e só os grupos universais mantêm os seus membros.
  `PartialReplica` marca essas entidades de segurança; para o restante, leia um controlador de domínio do
  outro domínio.
- **Os horários das associações dependem da replicação de valores vinculados.** As associações adicionadas
  antes de a floresta usar a replicação de valores vinculados (nível funcional de floresta do Windows Server
  2003) não têm horários. Uma associação removida permanece no banco de dados até passar o tempo de vida de
  tombstones.
- **`adminCount` não volta a zero.** Ele recebe 1 quando uma conta esteve em um grupo protegido, e o Windows
  não o limpa quando a conta sai do grupo. É uma pista, não uma associação atual.
- **A delegação é uma configuração.** Ela diz o que o Kerberos permite para a conta, não que a delegação foi
  usada. Para verificar o uso, consulte os logs de eventos Security dos controladores de domínio (eventos 4769
  e 4624).
- **As associações a grupos são diretas.** A associação por meio de grupos aninhados e o grupo primário não
  são expandidos: siga `MemberOf` até os registros dos grupos e leia `PrimaryGroup`.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV é o formato de arquivo padrão. Com `-t json` ou `-t jsonl` e sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

O resumo também informa se os logs foram reproduzidos e lista os bancos de dados do AD LDS, os arquivos que
não são bancos de dados do Active Directory e os problemas. Adicione `-C` para sobrescrever uma saída
existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro por entidade de segurança, na ordem do banco de dados, um banco de dados por vez. O
tipo vem das classes do objeto e, no caso das contas, de `userAccountControl`: um computador com
`server_trust_account` é um controlador de domínio, um com `partial_secrets_account` é um controlador de
domínio somente leitura, e um usuário com `interdomain_trust_account` é uma conta de confiança. Objetos de
outras classes, como contatos e objetos `trustedDomain`, não são entidades de segurança e ficam de fora.

Um banco de dados que não pode ser lido por completo mantém o que foi lido: um arquivo truncado ou danificado
fornece as entidades de segurança das páginas que puderam ser lidas, ou uma mensagem explicando por que ele não
é um banco de dados do Active Directory. Danos nunca interrompem o Juntei.

## Campos de saída { #output-fields }

As listas são unidas com `|` no CSV e são arrays no JSON e no JSONL. Os horários estão em UTC, no formato
RFC 3339.

| Campo | Interpretação |
|---|---|
| `Domain` | O nome DNS do domínio ao qual a entidade de segurança pertence. Vazio para as entidades de segurança bem conhecidas da partição de configuração. |
| `AccountName` | `sAMAccountName`. Contas de computador, de serviço gerenciadas e de confiança terminam com `$`. Vazio para entidades de segurança externas. |
| `UserPrincipalName` | `userPrincipalName`, quando definido. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` ou `Foreign security principal`. |
| `ObjectClass` | A classe mais específica do objeto, como `user`, `inetOrgPerson`, `computer` ou `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | O identificador relativo do SID, para SIDs com duas ou mais subautoridades. |
| `DistinguishedName` | O DN do objeto, montado a partir da árvore do banco de dados, com vírgulas e outros caracteres especiais escapados. O DN de um objeto excluído fica sob `CN=Deleted Objects`, com `\0ADEL:<GUID>` no nome. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` para um objeto excluído (`isDeleted`), seja um tombstone ou um objeto na Lixeira. |
| `Enabled` | `false` quando `userAccountControl` tem `disabled`. Vazio para grupos e entidades de segurança externas. |
| `UserAccountControlFlags` | Os flags de `userAccountControl` por nome: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` e `use_aes_keys`. Outros bits são gravados em hexadecimal. O Windows calcula `locked_out` e `password_expired` quando eles são consultados e não os mantém atualizados no valor armazenado. |
| `UserAccountControl` | O valor armazenado, como número. |
| `AdminCount` | `adminCount`: 1 quando a conta está ou esteve em um grupo protegido. |
| `PrimaryGroupID` | `primaryGroupID`: o RID do grupo primário da conta (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | O nome do grupo primário, quando o banco de dados o contém. |
| `GroupType` | O escopo e o tipo de um grupo: `builtin`, `global`, `domain_local` ou `universal` (e `app_basic` ou `app_query`), seguidos de `security` ou `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. Qualquer usuário do domínio pode pedir um tíquete de serviço para uma conta de usuário que tenha SPN. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (`msDS-AllowedToDelegateTo` está definido) e `resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` está definido). |
| `AllowedToDelegateTo` | Os serviços da delegação restrita, de `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Candidatos diretos à delegação baseada em recursos em `msDS-AllowedToActOnBehalfOfOtherIdentity`, como `name (SID)` ou SID. O Juntei verifica o direito de acesso de controle e as negações diretas aplicáveis. Grupos e permissões condicionais podem alterar o acesso efetivo. |
| `Description` | `description`. |
| `HostName` | O `dNSHostName` de um computador. |
| `OperatingSystem`, `OperatingSystemVersion` | O `operatingSystem` e o `operatingSystemVersion` de um computador, como o próprio computador os gravou pela última vez. |
| `Created` | `whenCreated`: quando o objeto foi criado, no controlador de domínio que o criou (segundos inteiros). |
| `Changed` | `whenChanged`: quando este controlador de domínio gravou o objeto pela última vez (segundos inteiros). |
| `PasswordLastSet` | `pwdLastSet`. Vazio para 0: a senha nunca foi definida ou precisa ser trocada no próximo logon. |
| `LastLogon` | `lastLogon`: o último logon que este controlador de domínio processou. Não é replicado. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: um último logon replicado, com até 14 dias de atraso. |
| `BadPasswordTime` | `badPasswordTime`: a última senha incorreta tentada neste controlador de domínio. Não é replicado. |
| `AccountExpiration` | `accountExpires`, quando é uma data. Vazio para 0 e para "nunca" (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Quando o objeto foi excluído: o horário nos metadados de replicação do seu atributo `isDeleted`, do controlador de domínio em que ele foi excluído (segundos inteiros). |
| `LastKnownParent` | O contêiner de um objeto excluído antes da exclusão. |
| `MemberOf`, `MemberOfSID` | Os grupos dos quais a entidade de segurança é membro direto agora, por nome e SID. Os nomes são `DOMAIN\name` para entidades de segurança de domínio, `BUILTIN\name` para grupos internos e, para as identidades bem conhecidas, como o Windows as mostra. |
| `MemberOfAddedTime` | Para cada grupo em `MemberOf`, quando a associação foi adicionada pela última vez (os metadados de replicação do valor de `member`). Vazio para uma associação adicionada antes da replicação de valores vinculados. |
| `RemovedFrom`, `RemovedFromSID` | Os grupos dos quais a entidade de segurança foi removida e cujos valores removidos o banco de dados ainda guarda. Um valor desativado (`link_deactivetime`), que nenhuma amostra pública tem, também é listado aqui. |
| `RemovedFromAddedTime` | Para cada grupo em `RemovedFrom`, quando a associação foi adicionada pela primeira vez. |
| `RemovedFromTime` | Para cada grupo em `RemovedFrom`, quando a associação foi removida. Vazio para um valor desativado. |
| `Members`, `MemberSID` | Os membros diretos de um grupo agora, por nome e SID. Um membro de outro domínio ou uma identidade bem conhecida é armazenado como entidade de segurança externa: o Juntei dá a ele o nome da conta com o mesmo SID quando o banco de dados tem uma (na cópia parcial de um catálogo global), o seu nome bem conhecido ou, se não houver nenhum dos dois, o SID. |
| `PartialReplica` | `true` para uma entidade de segurança da cópia parcial somente leitura de outro domínio em um catálogo global. |
| `SourceDC` | O controlador de domínio ao qual este banco de dados pertence. |
| `SourceFile` | O banco de dados, relativo ao diretório de entrada. |
| `Problems` | Um valor que não pôde ser lido, como um descritor de segurança de delegação ou metadados de replicação danificados. Não suprima. |

JSON e JSONL mantêm os mesmos campos: `RID`, `UserAccountControl`, `AdminCount` e `PrimaryGroupID` são
números, `Deleted`, `Enabled` e `PartialReplica` são booleanos, as listas são arrays e valores vazios são
`null`.

## Segredos { #secrets }

O Juntei deixa de fora as colunas destes atributos em todas as tabelas que lê e as esvazia em todas as linhas,
antes de decodificar qualquer valor: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` e as senhas do
LAPS (`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` e
`msLAPS-EncryptedDSRMPasswordHistory`). Os testes verificam que nenhum dos seus valores chega à saída CSV,
JSON ou JSONL nem ao resumo.

## Análise automática { #automatic-parsing }

O `auto-parse` executa o `parse-ese ntds` em todos os computadores coletados que têm um `ntds.dit` e salva os
registros como `LateralMovement/NTDS.csv` (ou `.json`/`.jsonl`), ao lado das tabelas `GPO-<Table>` do
[`gpo-analysis`](../commands/gpo-analysis.md). Quando o hive `SYSTEM` do computador indica um banco de dados em
outro volume da coleta, esse banco de dados é lido. Em imagens VHDX e E01, o banco de dados e os seus logs são
copiados durante o staging.

## Comportamento na linha do tempo { #timeline-behavior }

O `super-timeline` gera estes eventos para cada entidade de segurança, com o nome da conta como usuário (no
caso das contas), o DN como caminho e o tipo, o domínio, o SID, os flags e a delegação nos detalhes:

| Evento | Origem |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, apenas quando é uma data |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` e `BadPasswordTime` ficam nos registros, mas não geram eventos. Uma data de expiração é um prazo configurado, não um evento
que aconteceu.

## Estratégia de investigação { #investigation-strategy }

1. Ordene por `Created` e `DeletionTime` em torno do incidente: contas criadas e removidas por um invasor e
   contas de computador inesperadas (por padrão, qualquer usuário do domínio pode adicionar dez).
2. Leia os horários das associações dos grupos privilegiados (Domain Admins, Enterprise Admins,
   Administrators, Backup Operators, DnsAdmins e semelhantes), tanto `MemberOfAddedTime` quanto as colunas
   `RemovedFrom`: uma associação de curta duração deixa apenas um valor removido.
3. Verifique a delegação: `unconstrained` fora dos controladores de domínio, `protocol_transition` e
   `AllowedToActOnBehalfOf` em computadores, que um invasor pode definir para assumir o controle de um
   computador.
4. Verifique contas de usuário com `ServicePrincipalNames` (alvos de Kerberoasting), `dont_require_preauth`
   (AS-REP roasting), `password_not_required` e `dont_expire_password`.
5. Compare `LastLogon` entre os bancos de dados dos controladores de domínio e confirme os logons com os logs
   de eventos Security deles (4624, 4768 e 4769).
6. Correlacione as alterações de contas com os eventos 4720, 4726, 4728, 4732, 4756 e 4738 nos controladores
   de domínio e com a [Política de Grupo no Active Directory](group-policy-ad.md), para alterações de política
   feitas ao mesmo tempo.

## Versões testadas { #tested-versions }

Dois bancos de dados públicos estão nos testes: o controlador de domínio Windows Server 2012 R2 do DFIR
Artifact Museum (sujo, com o seu log de transação) e o controlador de domínio do laboratório GOAD dos testes do
dissect.database (Windows Server 2019, um catálogo global com uma cópia parcial de um domínio filho, três
relações de confiança, objetos excluídos e uma associação a grupo removida). Todas as colunas de todas as
entidades de segurança dos dois, e das amostras `large` e `fve` do dissect.database (mais 41.439 entidades de
segurança), coincidem com uma leitura independente feita com o dissect.database, e o leitor ESE do impacket
confere as linhas da `link_table`. Um banco de dados do AD LDS e cópias danificadas também são testados.
Consulte [Validação dos analisadores](../resources/validation.md#active-directory-accounts).

Nenhum banco de dados público contém delegação restrita ou baseada em recursos, conta de serviço gerenciada de
grupo ou conta com data de expiração. Testes de unidade cobrem esses casos com valores sintéticos.

## Mais detalhes { #further-details }

- [Política de Grupo no Active Directory](group-policy-ad.md): os GPOs no mesmo banco de dados
- [Reprodução de logs do ESE](../commands/ese-recover.md): como os logs de transação são encontrados e
  reproduzidos
- [Contas locais SAM](sam.md): contas locais de servidores membros e estações de trabalho
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
