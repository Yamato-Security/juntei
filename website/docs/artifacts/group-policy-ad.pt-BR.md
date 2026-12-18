# Política de Grupo no Active Directory { #group-policy-in-active-directory }

## Como a Política de Grupo é armazenada { #how-group-policy-is-stored }

Um objeto de Política de Grupo (GPO) tem duas partes:

- o **contêiner de Política de Grupo** (GPC), um objeto `groupPolicyContainer` na partição de domínio do
  Active Directory, sob `CN=Policies,CN=System,<domain>`. Ele contém o nome do GPO (seu GUID), seu nome de
  exibição, seu status (`flags`: 1 desabilita as configurações de usuário, 2 as configurações de
  computador), sua versão (`versionNumber`: a versão de usuário nos 16 bits altos, a versão de computador
  nos 16 bits baixos), as extensões do lado do cliente de que cada metade precisa
  (`gPCMachineExtensionNames`, `gPCUserExtensionNames`), seu filtro WMI (`gPCWQLFilter`) e suas
  permissões;
- o **modelo de Política de Grupo** (GPT), uma pasta `Policies\{GUID}\` no SYSVOL, replicada para todos os
  controladores de domínio. Ele contém o `GPT.INI` (a mesma versão) e as configurações: `Registry.pol`,
  scripts, o modelo de segurança `GptTmpl.inf`, arquivos XML das Preferências de Política de Grupo e
  pacotes de instalação de software.

Um GPO não faz nada até ser vinculado. O atributo `gPLink` de um domínio, de uma OU ou de um site lista
seus GPOs como entradas `[LDAP://<GPO DN>;<options>]`: a opção 1 desabilita um vínculo, a opção 2 o impõe.
A última entrada tem a ordem de vínculo 1, a de maior precedência. `gPOptions` 1 em um contêiner bloqueia a
herança: os vínculos dos contêineres acima dele deixam de se aplicar, exceto os impostos. Um computador ou
usuário está no escopo dos vínculos do seu domínio e de cada OU acima dele; o cliente de Política de Grupo
não lê vínculos em contêineres `CN=`, como `CN=Users` e `CN=Computers`.

Um GPO no escopo só se aplica a uma conta se suas permissões concederem a essa conta tanto **Leitura**
quanto o direito estendido **Aplicar política de grupo** (filtragem de segurança) e, quando ele tem um
filtro WMI, se cada consulta do filtro retornar algo no computador. Por padrão, Authenticated Users têm
ambos os direitos, e Domain Admins, Enterprise Admins e SYSTEM podem editar o GPO.

<span class="evidence-strength">Melhor conclusão:</span> o banco de dados informa quais GPOs existiam, como
estavam vinculados, quem podia aplicá-los e editá-los e quando cada atributo mudou pela última vez, no
momento da cópia. Ele mostra quais contas estavam no escopo segundo essas regras; que um GPO foi de fato
executado em um computador é demonstrado pelas evidências do próprio computador.

## O que os computadores registram { #what-the-computers-record }

Cada computador registra o resultado do seu último processamento da Política de Grupo no hive `SOFTWARE`,
sob `Microsoft\Windows\CurrentVersion\Group Policy`:

| Chave | O que contém |
|---|---|
| `State\Machine` e `State\<user SID>` | O DN e o site da conta no último processamento, e o início e o fim dele (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Cada GPO processado: seu GUID, nome de exibição, versão, vínculo e se foi negado pela filtragem de segurança (`AccessDenied`) ou pelo seu filtro WMI (`WQLFilterPass`) |
| `History\{CSE}\<n>` e `Shadow\{CSE}\<n>` | Os GPOs que cada extensão do lado do cliente aplicou ao computador |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | O mesmo para um usuário |

O cache da Política de Grupo (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
guarda cópias das pastas de GPO que um computador aplicou, e `C:\Windows\System32\GroupPolicy\` contém a
política local. O Juntei as lê da mesma forma que o SYSVOL. O
[guia de arquivos de Política de Grupo e estado das políticas no Registro](group-policy.md) descreve essas
chaves e arquivos; o `gpo-analysis` os lê com os mesmos analisadores. A contrapartida nos logs de eventos é o
log
`Microsoft-Windows-GroupPolicy/Operational`: os eventos 5312 e 5313 listam os GPOs aplicados e os que foram
filtrados, com o motivo, como `Denied (WMI Filter)` ou `Denied (Security)`. Analise-o com o
[Hayabusa](https://github.com/Yamato-Security/hayabusa); o `gpo-analysis` não lê logs de eventos.

## Localização e coleta { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

A pasta do banco de dados pode ser outra (seu caminho está no hive `SYSTEM` do controlador de domínio,
`Services\NTDS\Parameters`). Colete a pasta inteira: o banco de dados fica aberto enquanto o controlador de
domínio está em execução, e suas alterações mais recentes ficam apenas nos logs de transação até serem
gravadas no banco de dados. Colete o SYSVOL do mesmo controlador de domínio e, dos demais computadores, os
hives `SOFTWARE` e `NTUSER.DAT` com seus logs de transação e a pasta `System32\GroupPolicy`. Consulte
[Um banco de dados sujo](../commands/gpo-analysis.md#a-dirty-database) sobre uma cópia cujos logs não
foram reproduzidos.

A mesma chave indica as pastas dos logs de transações (`Database log files path`) e do checkpoint (`DSA Working Directory`), que podem estar em outro volume. Colete-as também. Se a coleta tiver o hive `SYSTEM`, o Juntei encontra os logs ali.

## Leitura das tabelas { #reading-the-tables }

### GPOs { #gpos }

- `Domain` é o domínio do GPO. `PartialReplica` marca a cópia somente leitura que um catálogo global tem do
  GPO de outro domínio: ela é listada, mas suas contagens e suas colunas de SYSVOL e de host ficam vazias
  (veja os limites da interpretação do [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` e `ComputerVersion` como o AD os guarda. Uma metade
  cuja versão é 0 não tem configurações para o cliente (`HalfEmpty` conta as contas que isso deixa de
  fora).
- `MachineExtensions` e `UserExtensions` nomeiam as extensões do lado do cliente de que as metades
  precisam. Normalmente um cliente executa apenas essas.
- `Created` e `Changed` são `whenCreated` e `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` e `NameChanged` são a última alteração de cada atributo
  segundo os metadados de replicação; `LastChangeDC` fez a mais recente delas.
- `Links` conta os vínculos habilitados e `LinkedTo` lista todos os vínculos. `InScopeUsers` e
  `InScopeComputers` contam as contas sob os vínculos; `AffectedUsers` e `AffectedComputers`, aquelas às
  quais o GPO se aplica. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` e `HalfEmpty` contam as
  demais; `WMI-FilterPass`, `WMI-FilterFail` e `WMI-FilterUnknown`, as estimativas do filtro WMI.
- Com o SYSVOL: `SysvolFolder`, `SysvolVersion` (com suas metades) e `VersionMismatch`; uma versão do
  `GPT.INI` diferente da do AD pode significar que o SYSVOL foi editado sem as ferramentas de Política de
  Grupo. `UnregisteredExtensions` lista as extensões de que o conteúdo do SYSVOL precisa e que o AD não
  lista.
- Com computadores coletados: `CacheVersions` (a versão no cache de cada computador),
  `HostsApplied`, `HostsDenied`, `HostsNotListed` e `HostVersions`; `HostVersionDiffers` conta os
  computadores que aplicaram uma versão diferente da do AD, o que ajuda a datar uma alteração.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Vínculos (Links) { #links }

Uma linha por entrada de `gPLink`, na ordem armazenada (`Position`). `LinkOrder` é a ordem que o GPMC
mostra (1 = a maior precedência, a última entrada). `LinkEnabled`, `Enforced`, `BlockInheritance` (o
`gPOptions` do contêiner) e `Applies`, que indica se o cliente usa o vínculo: vínculos em contêineres
excluídos ou em contêineres `CN=`, vínculos desabilitados e vínculos para GPOs ausentes ou excluídos não se
aplicam, e vínculos de site não podem ser decididos offline. `DuplicateLink` marca um GPO listado novamente
no mesmo `gPLink` (só a primeira entrada conta). `PartialReplica` marca um vínculo em um contêiner da cópia
de outro domínio mantida por um catálogo global, ou para um GPO de uma dessas cópias, que não é analisada; um
vínculo para um GPO de um domínio que o banco de dados não contém tem o destino `GPO of another domain`.
`LinksChanged`, `LinksChangedOn` e `LinksVersion` são a última alteração do `gPLink` do contêiner;
`BlockInheritanceChanged`, a do seu `gPOptions`.

### Permissões (Permissions) { #permissions }

Uma linha por entrada da DACL, em ordem, e uma para o proprietário. `ApplyGroupPolicy` e `Read` indicam se
a entrada concede os direitos de que a filtragem de segurança precisa; `CanEdit` e `EditRights`, se ela
permite que a entidade (trustee) altere o GPO (gravar, criar, excluir, alterar as permissões ou o
proprietário). `UnexpectedEditor` marca um editor que não seja Domain Admins, Enterprise Admins, SYSTEM ou
CREATOR OWNER, ou um proprietário que não seja um desses, o grupo Administrators, Group Policy Creator Owners ou
os membros deste último. Entradas marcadas como `Inherit only` não se aplicam ao próprio GPO. Editar as
configurações de um GPO também exige acesso de gravação à sua pasta do SYSVOL, que o banco de dados não
registra.

### Afetados (Affected) { #affected }

Uma linha por metade de GPO e conta: configurações de computador para computadores, configurações de usuário
para usuários. `Status` é `Applies`, ou `Denied (Apply Group Policy)` ou `Denied (Read)` quando uma entrada
de negação exclui a conta (as contas às quais os direitos simplesmente não são concedidos são apenas
contadas). `Precedence` classifica os GPOs que se aplicam à conta (o 1 vence os conflitos). `Link`,
`LinkOrder`, `LinkEnforced`, `Inheritance` e `AllLinks` indicam como o GPO chega à conta; `AllowedBy` e
`AllowedChain`, qual entidade concede Aplicar política de grupo e por meio de quais grupos, como
`alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult` é `Pass (estimated from AD)`,
`Fail (estimated from AD)`, `Unknown: <reason>` ou `No WMI filter`, e `WMI-FilterBasis` lista os valores
comparados. `HostEvidence` é `Confirmed applied`, `Denied on host (security filtering)`,
`Denied on host (WMI filter)`, `Disabled on host`, `Applied earlier (extension history only)`,
`Not in the host's applied list` ou `No host evidence`, com `HostVersion` e `HostVersionStatus` em relação
a `AD-Version`.

### Alterações (Changes) { #changes }

Uma linha por atributo de um GPO, de um contêiner que o vincula (apenas `gPLink` e `gPOptions`) ou de um
filtro WMI. `Version` conta as alterações do atributo (1: nunca mudou desde que foi definido). `Changed` e
`OriginatingDC` indicam quando e onde a última alteração foi feita. `InvocationState` é `retired` quando o
controlador de domínio recebeu depois um novo ID de invocação (após uma restauração ou a reversão de um
snapshot de máquina virtual), com `InvocationRetiredTime`.

### Configurações (Settings) e arquivos (Files) { #settings-and-files }

`Settings` contém os registros do `parse-file group-policy` de cada pasta de GPO, com as mesmas colunas
(consulte [Arquivos de Política de Grupo](group-policy.md#files)), precedidas de `Host` (o computador de um
cache ou de uma política local) e `GPO` (o nome do GPO no AD) e seguidas de `Tags`. `RecordType` indica o que
foi lido: `Preference` (com o item em `Section` e, para uma tarefa, `Command` e `Parameters`), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` e assim por diante. `Changed` é o horário da última
alteração de um item de preferência, em UTC segundo o MS-GPPREF. `Tags` nomeiam o que uma configuração é
(`ImmediateTask`, `ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`,
`UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`, `FirewallPolicy`,
`CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`); elas não dizem nada sobre a
intenção. `Files` lista todos os arquivos das pastas, com `Source` (`SYSVOL`, `SYSVOL (DfsrPrivate copy)`,
`GP cache on <computer>` ou `Local policy on <computer>`), seu SHA-256, os horários da cópia coletada e as
tags `ExecutableOrScript` e `SoftwareInstallation`; para os horários NTFS dos próprios arquivos, use o `$MFT`
do volume.

### AppliedOnHosts, Orphans e os logs de transação { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` tem uma linha por GPO nas listas de um computador, a partir dos registros do
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`), com o
`Domain` do GPO, a versão aplicada em relação à do AD, o vínculo, o site do computador, o horário da
última gravação da chave e os horários do último processamento. `InAD` é `Yes`, `Deleted`, `No` ou, para um
GPO de um domínio que o banco de dados não contém por completo, `Other domain (not analyzed)`. `Orphans` lista,
com o `Domain` do GPO, `SYSVOL folder without a GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`, `GPO without a SYSVOL folder`,
`Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`, `Applied on a host but not in ntds.dit` e
`In a host's Group Policy cache but not in ntds.dit`. Para um GPO malicioso, uma linha dessas pode ser a
única evidência. `TransactionLogHits` conta cada GUID de GPO em cada log de transação, em UTF-16 e ASCII;
para um GUID que o `ntds.dit` não tem, o objeto do GPO pode existir apenas no log não reproduzido.

## Cuidados para o analista { #analyst-cautions }

- As tabelas refletem a cópia do banco de dados. Associações a grupos removidas, vínculos anteriores e
  valores anteriores se perderam; os metadados de replicação guardam apenas a última alteração de cada
  atributo.
- O relógio de um controlador de domínio e o atraso de replicação afetam todos os horários do diretório.
  `OriginatingDC` nomeia o controlador de domínio onde uma alteração foi feita, não a conta que a fez; o
  log de eventos Security (evento 5136, com a auditoria de alterações do diretório) pode nomeá-la.
- `Affected` estima o escopo offline. Sites, processamento de loopback, direcionamento no nível do item e a
  maioria dos filtros WMI não podem ser decididos, e um computador que estava desligado ou offline não
  aplicou nada.
- Os valores `cpassword` das GPP são criptografados com uma chave que a Microsoft publicou (MS14-025):
  trate qualquer linha com `cpassword` como uma credencial exposta, seja qual for a data.
- Os GPOs excluídos permanecem em `CN=Deleted Objects` com poucos atributos até serem expurgados; a pasta
  deles no SYSVOL geralmente é excluída junto.
