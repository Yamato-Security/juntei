# Política de Grupo { #group-policy }

**Qual política pode ter distribuído um script de inicialização para este computador?**

O Windows pode manter um vínculo mesmo com o cache incompleto. O cadastro de um script por si só não comprova sua execução.

## Onde procurar { #sources }

Preserve a estrutura de diretórios para identificar a política e o escopo. Guarde também os logs de transações próximos aos arquivos de hive para reaplicação automática. Nos controladores de domínio, procure os modelos no SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Analisar as duas fontes { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Políticas locais, modelos em cache, configurações do Registro, modelos de segurança, preferências e scripts cadastrados
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Vínculos, listas e histórico do computador e do usuário, controladores de domínio e horários de processamento

## Interpretar os resultados { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Compare o GUID da política e o domínio e separe os registros do computador e do usuário. As preferências e as extensões têm identificadores próprios. Um campo vazio indica ausência do dado na fonte.

### Arquivos de Política de Grupo { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Examine o comando junto com seus parâmetros. A ordem indica a posição do script, o índice da entrada ou a linha do INI. O Juntei não executa o comando.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Examine a configuração e a ação prevista. Uma política pode excluir um valor. Confira os filtros de direcionamento do item original antes de identificar os destinatários.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Os 16 bits superiores da versão do modelo contam as alterações do usuário e os 16 inferiores as do computador.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Estado das políticas no Registro { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Um vínculo indica uma política possível. Confira a lista, o histórico, os indicadores de desativação, as permissões e o resultado do filtro WMI separadamente. Identifique o controlador apenas se o nome estiver registrado.
- `Version` → `ContainerVersion`, `FileSystemVersion`. A lista no Registro compara as versões do diretório e do sistema de arquivos para o mesmo escopo. Investigue eventuais diferenças.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

A linha do tempo distingue a edição da preferência em UTC, a última gravação na chave e o início e fim do processamento. O horário de atualização sem deslocamento confiável e os scripts cadastrados sem horário ficam de fora.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Verifique o caminho de origem, o estado dos logs e os problemas de leitura. Os dados brutos preservam outras configurações. Os atributos de senha do XML de preferências são mascarados. Argumentos e dados do Registro ainda podem conter segredos.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Um vestígio no Registro sem o arquivo correspondente pode decorrer de coleta incompleta ou atualização do cache. Verifique os eventos de criação de processos no computador antes de afirmar que houve execução.

O leitor aceita UTF-8 e UTF-16, informa arquivos acima de 32 MiB e recusa XML com DTD. A visualização do Registro cobre chaves ativas. Para entradas excluídas, use o leitor geral de hives.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Mais detalhes { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
