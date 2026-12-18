# Análise de Política de Grupo { #group-policy-analysis }

Atacantes que controlam um domínio costumam usar a Política de Grupo para alcançar todos os computadores de
uma vez: uma tarefa agendada imediata, um script de inicialização ou um novo administrador local em um GPO é
executado em todos os computadores aos quais o GPO se aplica na próxima atualização da política. O
`juntei gpo-analysis` reconstrói a Política de Grupo offline a partir do `ntds.dit` de um controlador de
domínio, com o SYSVOL e os computadores coletados quando você os tem, para responder:

- quais GPOs existem, quais mudaram, quando cada configuração mudou e em qual controlador de domínio;
- o que eles fazem (tarefas agendadas, scripts, grupos locais, serviços, valores do Registro, direitos de
  usuário);
- onde estão vinculados e quem pode editá-los;
- a quem se aplicam e o que cada computador coletado diz ter aplicado;
- o que existe em uma fonte mas não em outra (um GPO apenas no SYSVOL, um vínculo para um GPO ausente, um
  GPO apenas nos logs de transação de um banco de dados sujo).

O [guia de Política de Grupo](../artifacts/group-policy-ad.md) explica as evidências, cada tabela e até que
ponto cada valor é confiável.

## Uso { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Exemplos { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Entradas { #inputs }

- `-f` lê um único arquivo `ntds.dit` e procura os logs de transações e o ponto de verificação correspondentes.
- `-d` lê todos os `ntds.dit` sob o diretório (uma subpasta da saída por banco de dados quando há
  vários), as pastas de GPO do SYSVOL (`Policies\{GUID}`, também sob `SYSVOL_DFSR`) e todos os
  computadores coletados, encontrados da mesma forma que o `auto-parse` os encontra.
- `--sysvol` indica o SYSVOL quando ele está em outro lugar: uma pasta `Policies`, a pasta `SYSVOL` ou
  uma coleta que o contenha. As cópias nas pastas privadas da Replicação do DFS (`DfsrPrivate`) são lidas
  e identificadas como tal.
- `--hosts` indica uma coleta de computadores. O Juntei lê o hive `SOFTWARE` de cada computador, o
  `NTUSER.DAT` de seus usuários, seu cache da Política de Grupo e sua política local
  (`System32\GroupPolicy`), reproduzindo os logs de transação dos hives.

`auto-parse` segue o caminho do SYSVOL registrado em `Netlogon\Parameters\SysVol` mesmo quando `ntds.dit` e SYSVOL estão em unidades diferentes. Selecione a pasta que contém os volumes do controlador de domínio. `gpo-analysis -d` lista as outras cópias em `Files` e `Settings` e explica as exclusões em `Problems`. Para comparar um par específico, combine `-f` com `--sysvol`.

Os arquivos de política e o estado da Política de Grupo dos computadores são lidos com os analisadores do
`parse-file group-policy` e do `parse-registry group-policy`; consulte o
[guia de arquivos de Política de Grupo e estado das políticas no Registro](../artifacts/group-policy.md).

Nada é descriptografado: os hashes de senha e a chave de criptografia do banco de dados nunca são lidos, e
um `cpassword` das Preferências de Política de Grupo é relatado como presente, sem o seu valor. As entradas
são apenas lidas, e o diretório de saída deve ficar fora delas.

## Tabelas de saída { #output-tables }

Toda execução grava as mesmas 13 tabelas, `GPO-<Table>.csv` (ou `.json` ou `.jsonl`), mesmo quando
alguma delas está vazia (apenas a tabela Affected pode ser omitida, se solicitado):

| Tabela | Uma linha por |
|---|---|
| `GPOs` | GPO: status, versões, extensões, filtro WMI, proprietário, horários da última alteração de cada atributo importante, vínculos, contagens de a quem ele se aplica, comparações com o SYSVOL e com os hosts, tags |
| `Links` | Entrada de `gPLink` em um domínio, OU ou site: ordem de vínculo, habilitado, imposto, bloqueio de herança, se o cliente o aplica e quando os vínculos do contêiner mudaram pela última vez |
| `Permissions` | Entrada da DACL de um GPO, e seu proprietário: Aplicar política de grupo, Leitura, os direitos que permitem editar o GPO e os editores que não são os padrão |
| `WMIFilters` | Filtro WMI: nome, autor, consultas, horários, os GPOs que o usam |
| `Affected` | Metade de um GPO e o usuário ou computador ao qual ela se aplica (ou que uma entrada de negação exclui), com o vínculo, a cadeia de grupos que concede a aplicação, a estimativa do filtro WMI e a confirmação do host |
| `Changes` | Atributo de um GPO, de um contêiner que o vincula (`gPLink`, `gPOptions`) ou de um filtro WMI, segundo os metadados de replicação: quando mudou pela última vez, sua versão e o controlador de domínio de origem |
| `Settings` | Registro do `parse-file group-policy` para uma pasta de GPO do SYSVOL, do cache da Política de Grupo de um computador ou da política local, com o nome do GPO e tags |
| `Files` | Arquivo dessas pastas, com seu tamanho, seus horários como foram encontrados e seu SHA-256 |
| `AppliedOnHosts` | GPO que um computador coletado lista como aplicado ou negado, para o computador ou para um usuário |
| `Orphans` | GUID de GPO encontrado em uma fonte mas ausente de outra |
| `TransactionLogs` | Arquivo do conjunto de logs de transação ao lado do banco de dados |
| `TransactionLogHits` | GUID de GPO encontrado em um log de transação |
| `Problems` | Problema encontrado: o estado do banco de dados, logs ausentes, registros danificados, arquivos ilegíveis |

## Fluxo de investigação { #investigation-workflow }

1. Leia `GPO-Problems` primeiro. Um banco de dados em estado de desligamento sujo pode não conter suas
   alterações mais recentes: consulte [Um banco de dados sujo](#a-dirty-database).
2. Em `GPOs`, ordene por `Created`, `Changed` e pelas colunas `*Changed` para encontrar GPOs novos e
   alterados recentemente. Leia `Tags`: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` e `NoSysvolFolder` merecem atenção.
3. Em `Changes`, acompanhe os atributos que importam (`gPLink` de um contêiner, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) com o controlador de domínio que fez cada
   alteração.
4. Em `Permissions`, procure linhas `UnexpectedEditor`: contas que podem editar um GPO mas não são os
   editores padrão.
5. Em `Settings`, filtre pelas tags `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` e `DefenderPolicy`, e compare
   `Changed` com os horários em `Changes`.
6. Em `Orphans` e `TransactionLogHits`, procure GPOs que apenas o SYSVOL, um computador ou os logs de
   transação conhecem.
7. Em `Affected`, veja a quem um GPO se aplica e confirme isso com `HostEvidence` e
   `AppliedOnHosts`, e com os logs de eventos da Política de Grupo dos computadores (analisados com o
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Crie uma [super linha do tempo](super-timeline.md) para situar a criação de GPOs, as alterações de
   vínculos e as alterações de preferências entre as demais evidências.

## Limites da interpretação { #interpretation-limits }

- A associação a grupos, o estado das contas e os vínculos refletem o momento da cópia do banco de dados,
  não o momento em que um GPO foi aplicado.
- Os metadados de replicação fornecem apenas a última alteração de cada atributo, com sua versão (quantas
  vezes ele mudou).
- Os sites dos computadores não são registrados na partição de domínio: os vínculos de site são listados,
  mas não resolvidos, portanto um GPO vinculado a um site não tem linhas em `Affected`.
- O processamento de loopback não é resolvido. Uma configuração de loopback recebe a tag `Loopback` em
  `Settings`.
- Os filtros WMI são estimados a partir do objeto de computador apenas para consultas simples em
  `Win32_OperatingSystem` e `Win32_ComputerSystem`; o resultado indica isso, e os usuários recebem
  `Unknown`. Uma estimativa `Fail` mantém sua linha.
- A filtragem de segurança modela a conta, seus grupos (aninhados, o grupo primário), Everyone,
  Authenticated Users e, para controladores de domínio, ENTERPRISE DOMAIN CONTROLLERS e os grupos BUILTIN
  do domínio. Os SIDs de sessão de logon (INTERACTIVE, NETWORK, This Organization) não são modelados.
- Normalmente os clientes processam apenas as extensões do lado do cliente nomeadas nas listas de extensões
  do GPO no AD; um GPO cujo SYSVOL contém configurações para uma extensão não listada pode nunca ter sido
  executado. As evidências do host e os logs de eventos da Política de Grupo decidem.
- Um controlador de domínio que é catálogo global também guarda cópias somente leitura dos demais domínios da
  floresta, apenas com os atributos do conjunto parcial de atributos. Seus GPOs, contêineres e vínculos são
  listados com `PartialReplica` definido, mas não são comparados com o SYSVOL nem com os computadores, e seus
  usuários e computadores não são resolvidos. Analise cada domínio com o banco de dados de um dos seus próprios
  controladores de domínio.
- Cada domínio tem sua própria Default Domain Policy e sua própria Default Domain Controllers Policy, com os mesmos
  GUIDs em todos os domínios, por isso as pastas de GPO e as entradas dos computadores são associadas por domínio e
  GUID. `SYSVOL\domain\Policies` é considerado o domínio do próprio controlador de domínio;
  `SYSVOL\<domain>\Policies` e o `sysvol\<domain>\Policies` do cache nomeiam o domínio. A entrada de um computador
  obtém seu domínio do `DSPath` do GPO, do seu caminho no SYSVOL ou do seu vínculo; caso contrário, do próprio DN do
  computador. As entradas de domínios que o banco de dados não contém por completo são listadas em `AppliedOnHosts`
  como `Other domain (not analyzed)`; elas não são contadas e não são consideradas órfãs.

## Um banco de dados sujo { #a-dirty-database }

As alterações mais recentes na Política de Grupo podem estar apenas nos logs. O Juntei verifica primeiro as pastas indicadas pelo Registro do controlador de domínio (`NTDS\Parameters`) e depois a pasta de `ntds.dit` (normalmente `Windows\NTDS`). Se não houver configuração correspondente no Registro, também pode usar `Windows\Logs`. Ele os reproduz na memória sem alterar as evidências. Se a reprodução não for segura ou você usar `--no-log-replay`, o Juntei lê as páginas originais. A busca pelos GUIDs dos GPOs nos logs continua. Um GUID por si só não comprova que a transação foi confirmada.

Para obter uma cópia consistente, recupere uma cópia da pasta inteira em um computador Windows. Nunca
execute isto na evidência original:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

O segundo despejo do cabeçalho deve dizer `State: Clean Shutdown`. Em seguida, execute o `gpo-analysis`
na cópia recuperada. Se os logs não foram coletados, as alterações que só eles continham não podem ser
recuperadas por este método.

## No auto-parse e no super-timeline { #in-auto-parse-and-super-timeline }

O [`auto-parse`](auto-parse.md) executa o `gpo-analysis` em cada computador coletado que contém um
`ntds.dit`, com `--hosts` apontando para toda a evidência, de modo que cada computador coletado confirme o
que foi aplicado. As tabelas ficam em `LateralMovement` como `GPO-<Table>.csv` (JSON em
`LateralMovement/GPO/`), com `GPO-logs.txt`. O [`super-timeline`](super-timeline.md) rotula a criação e a
alteração de GPOs e de filtros WMI e a última alteração de cada atributo. As edições de preferências e o
processamento da Política de Grupo de cada computador vêm dos arquivos de Política de Grupo e do estado das
políticas no Registro, que o `auto-parse` também analisa para cada computador.
