# Logs de uso do CLR do .NET { #net-clr-usage-logs }

## O que o log registra { #what-the-log-records }

O runtime do .NET Framework 4 (o CLR) mantém um pequeno log de texto para cada programa que executa, para que o Auto
NGen, a [tarefa de imagens nativas](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
possa compilar imagens nativas das bibliotecas que os programas usam. O log recebe o nome do arquivo de imagem do
programa e fica no perfil da conta que o executou:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

As linhas dele listam os contextos de associação e os assemblies do cache de assembly global (GAC) que o programa
carregou:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** declara um contexto de associação e o número pelo qual as outras linhas se referem a ele. O log de um
  programa de desktop começa com `fusion`/`GAC` (0) e `WinRT`/`NotApp` (1).
- **`3`** é um assembly que o runtime carregou da imagem nativa dele, com o caminho da imagem.
- **`2`** é um assembly carregado sem imagem nativa. No contexto `WinRT`, é o caminho de um arquivo de metadados do
  Windows Runtime.

O log recebe o nome do processo, não o do código .NET: um programa nativo que hospeda o runtime, como
`powershell.exe`, ganha um log com o próprio nome. Não aparecem o próprio programa, `mscorlib`, DLLs privadas
carregadas da pasta do programa ou com `Assembly.LoadFrom`, assemblies carregados a partir de bytes nem assemblies de
recursos específicos de uma cultura.

<span class="evidence-strength">Melhor conclusão:</span> um programa do .NET Framework com esse nome de arquivo de
imagem foi executado com a conta deste perfil, e o runtime dele foi encerrado normalmente pelo menos uma vez. As
linhas listam os assemblies do GAC da execução que gravou o arquivo por último. O log não tem caminho, linha de
comando, hash nem horário.

## Quando o runtime grava e exclui um log { #when-the-runtime-writes-and-deletes-a-log }

Estas regras vêm de testes no Windows 11 (versão 26H2, ARM64) com o `clr.dll` 4.8.10011.0 do runtime, nos builds x64,
x86 e ARM64, e do código desse build.

- **Somente quando o runtime é encerrado normalmente.** O log é gravado uma única vez, quando `Main` retorna ou o
  programa chama `Environment.Exit`. Um programa que termina com uma exceção sem tratamento ou com
  `Environment.FailFast`, ou que é encerrado à força, não grava log, e o log de um programa em execução só aparece
  quando ele sai.
- **No máximo uma vez a cada 24 horas.** Na inicialização e de novo antes de gravar, o runtime lê o horário da última
  gravação do log existente. Se o log foi gravado menos de 24 horas antes, a execução o deixa inalterado.
- **O arquivo inteiro é substituído.** Uma execução posterior grava um novo log sobre o antigo. O arquivo mantém o
  horário de criação, e as linhas são apenas as da execução mais recente.
- **Nada acima de 32 KiB.** As linhas ficam em um buffer de 32 KiB. Uma execução cujas linhas não cabem nele não
  grava log nenhum. Nos testes, um programa que carregou 440 assemblies do GAC gravou um log de 28.985 bytes, e um que
  carregou 500 não gravou nenhum.
- **Neste build, somente com um valor do Registro.** O build testado só grava logs quando o valor DWORD
  `AllowPotentiallyInsecureAutoNgenBehaviors` é 1 em `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` para programas de 32 bits). Sem ele, nenhum log foi gravado.
  Uma pesquisa pública de 2021 descreve logs em computadores com as configurações padrão, então builds anteriores os
  gravavam sem esse valor. Logs gravados antes de uma atualização permanecem até serem excluídos. Não foi testado a
  partir de quando o runtime passou a exigir o valor.
- **Outras configurações.** A configuração do runtime `NGenAssemblyUsageLog` (um valor de cadeia de caracteres em
  `HKLM\SOFTWARE\Microsoft\.NETFramework` ou `HKCU\SOFTWARE\Microsoft\.NETFramework`, ou a variável de ambiente
  `COMPlus_NGenAssemblyUsageLog`) substitui a pasta do perfil: com `C:\Temp\ulog`, o log foi gravado em
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. Uma pesquisa pública relata que uma pasta que não existe significa
  nenhum log. Segundo o código do runtime, o valor de política `OptimizeUsedBinaries` definido como 0 em
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` e a configuração do runtime `UseLegacyJit` definida como 1
  também desativam o log (não testado).
- **Exclusão após 30 dias.** Segundo o código do `NGenTask.exe`, que as tarefas agendadas
  `.NET Framework NGEN v4.0.30319` executam, a tarefa lê os logs e depois exclui aqueles cujo horário da última
  gravação tem mais de 30 dias, ou mais que o número de dias do valor de política `MinDaysInDisuse` em
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. Ela processa o perfil da conta com que é
  executada ou todos os perfis do computador. Isso não foi testado. Um log mais antigo permanece quando a tarefa não
  processou o perfil dele.

## Localização e coleta { #location-and-collection }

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

O runtime grava abaixo da pasta `LOCALAPPDATA` do processo, então o perfil é o da conta com que o programa foi
executado. A pasta indica o runtime: `CLR_v4.0` para x64, `CLR_v4.0_32` para x86 e `CLR_v4.0_ARM64` para ARM64. No
Windows ARM64, um programa AnyCPU ou x64 foi executado no runtime x64 sob emulação e gravou em `CLR_v4.0`, enquanto o
Windows PowerShell nativo para ARM64 gravou em `CLR_v4.0_ARM64`. Um programa de 32 bits executado como SYSTEM grava na
cópia `SysWOW64` do perfil do sistema, porque o Windows redireciona o acesso dele aos arquivos. Aplicativos
empacotados guardam os logs abaixo da pasta `AC` do pacote (não testado).

Colete as pastas `AppData\Local\Microsoft\CLR_*` de todos os perfis, incluindo os perfis do sistema e de serviço. A
entrada por diretório e o `auto-parse` leem todo arquivo `.log` em uma pasta `UsageLogs` de uma pasta `CLR_*`, seja
qual for o perfil ou a pasta em que ele esteja. O `ngen.log`, ao lado de `UsageLogs`, é o log da própria tarefa do
NGen e não é lido.

## Leitura dos horários { #reading-the-times }

O log não tem horários, e o Juntei não pega nenhum do sistema de arquivos. Leia os horários do arquivo de log no
`$MFT` (`parse-ntfs mft`) e no Diário USN (`parse-ntfs usn-journal`):

- **Horário de criação:** o primeiro encerramento normal registrado para esse nome de programa nessa pasta. Se o log
  foi excluído e gravado de novo, por exemplo depois que a tarefa do NGen o excluiu, é a primeira execução depois
  disso.
- **Horário da última modificação:** a execução que gravou as linhas atuais, pelo menos 24 horas depois da gravação
  anterior.
- **Execuções intermediárias:** execuções dentro de 24 horas após uma gravação, execuções que terminaram de forma
  anormal e execuções que carregaram assemblies demais não deixam rastro no arquivo. Horários de criação e de
  modificação com menos de um segundo de diferença significam que apenas uma execução registrada gravou o arquivo.
- **O horário é o fim da execução.** O runtime grava o log quando o programa é encerrado, então o programa foi
  iniciado antes, segundos ou dias antes.
- **Os registros do Diário USN** do arquivo mostram quando ele foi criado e regravado, enquanto o diário ainda os
  mantiver, incluindo gravações que os horários atuais dele já não mostram.

O horário de acesso não é um horário de execução.

## Cuidados para o analista { #analyst-cautions }

- **O nome é apenas um nome de arquivo de imagem.** Uma cópia renomeada ganha um log com o novo nome, e programas com
  o mesmo nome em pastas diferentes compartilham um log. O log não traz caminho nem hash.
- **O perfil é a conta, não a pessoa.** Serviços e tarefas agendadas executados como SYSTEM, LocalService ou
  NetworkService gravam nos perfis dessas contas. Um programa iniciado como outro usuário grava no perfil desse
  usuário.
- **A ausência de log prova pouco.** O programa pode não usar o .NET Framework, pode ter sido encerrado à força ou
  travado, pode ter sido executado dentro de 24 horas após uma execução registrada anterior, pode ter carregado
  assemblies demais ou pode ter sido executado em um build que só grava logs com
  `AllowPotentiallyInsecureAutoNgenBehaviors`. A tarefa do NGen, um usuário ou uma ferramenta de limpeza pode ter
  excluído o log, e as configurações do runtime descritas acima podem desativar o log.
- **As linhas são da última execução registrada.** Execuções anteriores podem ter carregado outros assemblies.
- **Os próprios programas do Windows também gravam logs.** Logs de programas e hosts .NET que vêm com o Windows, como
  `powershell.exe.log`, são comuns.
- **Os logs podem ser alterados.** Cada um é um arquivo de texto no próprio perfil da conta.

## Analisar com o Juntei { #parse-with-juntei }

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

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: os logs, as linhas de assembly, as pastas de runtime, os usuários
e os programas. Adicione `-C` para sobrescrever uma saída existente. A saída nunca é gravada sobre um dos arquivos de
entrada, mesmo com `-C`.

O Juntei grava um registro por log, na ordem dos caminhos. Um log é um registro da execução que o gravou por último:
o nome do arquivo dá o programa, e as pastas dão o usuário e o runtime. As linhas dele viram listas. Um registro por
linha repetiria o programa e o usuário em todas as linhas da saída e faria um programa que carrega muitos assemblies
parecer muitos eventos.

Com `-f`, qualquer arquivo é lido como log de uso. O usuário é lido das pastas acima do arquivo no caminho absoluto
dele, então um log informado com `-f` mantém o usuário. Danos não interrompem a execução: um arquivo vazio, um
arquivo de bytes NUL, uma última linha cortada, preenchimento NUL, texto UTF-16 ou uma marca de ordem de bytes (que o
runtime não grava), quebras de linha LF, bytes que não são UTF-8, tipos de linha desconhecidos, linhas malformadas e
referências a contextos não declarados mantêm o que pôde ser lido, e `Problems` informa o que estava errado. Um
arquivo é lido até 1 MiB.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `ExecutableName` | O nome do arquivo do log sem `.log`: o nome do arquivo de imagem do programa, como `powershell.exe`. |
| `User` | A conta em cujo perfil está o log: o nome da pasta abaixo de `Users` ou `ServiceProfiles`, ou `SYSTEM` para o perfil do sistema (`SYSTEM (SysWOW64)` para a cópia de 32 bits dele). Vazio quando o log não está abaixo da pasta `AppData\Local` de um perfil. |
| `UserSource` | `ProfilePath` quando `User` foi lido das pastas; vazio nos outros casos. |
| `Package` | A pasta do pacote do log de um aplicativo empacotado (`Packages\<package>\AC`). |
| `Architecture` | `x64`, `x86` ou `ARM64`: o runtime que grava na pasta. |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` ou outro nome de pasta `CLR_`. |
| `AssemblyCount` | O número de linhas de assembly (`2` e `3`). |
| `NativeImageCount` | O número de assemblies carregados de imagens nativas (linhas `3`). |
| `AssemblyNames` | Os nomes simples dos assemblies (ou o nome de um arquivo de metadados), na ordem do log. |
| `Assemblies` | Os nomes de exibição dos assemblies (ou os caminhos dos arquivos de metadados), como foram gravados. |
| `NativeImages` | Os caminhos das imagens nativas das linhas `3`. |
| `Contexts` | Os contextos de associação: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | O log, relativo ao diretório de entrada. |
| `Problems` | Um arquivo vazio ou danificado, outra codificação, uma linha malformada, um contexto não declarado ou imagens nativas de uma arquitetura diferente da pasta. Não suprima. |

O CSV junta as listas com `; `. Em JSON e JSONL, `AssemblyNames`, `NativeImages` e `Problems` são listas de strings,
`Assemblies` é uma lista de objetos com `Line`, `Assembly`, `Name`, `Version`, `Culture`, `PublicKeyToken`,
`NativeImage` e `Context` (o número do contexto), e `Contexts` é uma lista de objetos com `Line`, `ID`, `Binder` e
`Scope`. Valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ProcessExecution/CLRUsageLogs.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` não gera eventos a partir deles, porque os logs não têm horários; os
registros permanecem na entrada analisada. Para colocar um log em uma linha do tempo, use os registros do `$MFT` e do
Diário USN do arquivo dele.

## Estratégia de investigação { #investigation-strategy }

1. Liste os programas por usuário e procure nomes que não sejam programas .NET do próprio Windows ou que tenham sido
   executados com uma conta inesperada.
2. Leia os nomes dos assemblies: eles mostram quais bibliotecas .NET um programa usou, como
   `System.Management.Automation` (o mecanismo do PowerShell), `System.DirectoryServices` ou `System.Net.Http`.
3. Encontre os horários de criação e de modificação de cada log e os registros do Diário USN dele com
   `parse-ntfs mft` e `parse-ntfs usn-journal`.
4. Compare os nomes com [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md) e eventos de criação de
   processos (Security 4688 ou Sysmon 1) para encontrar o caminho do programa e outros horários de execução.

## Versões testadas { #tested-versions }

Os testes usam logs que o runtime gravou em uma VM de laboratório com o Windows 11 versão 26H2 (build 26300, ARM64) e
o `clr.dll` 4.8.10011.0, para pequenos programas de teste com nomes inventados e para o Windows PowerShell. Os
programas foram executados a partir de uma sessão do WinRM, da sessão do usuário conectado, de um compartilhamento de
rede e de `%TEMP%`, como SYSTEM, LocalService e NetworkService e nos runtimes x64, x86 e ARM64. Eles terminaram de
forma normal e anormal, foram executados de novo antes e depois de 24 horas e carregaram de 3 a mais de 500
assemblies do GAC. Logs sintéticos cobrem arquivos danificados e convertidos e a pasta de um aplicativo empacotado.
Um leitor separado em Python dá o mesmo valor em cada campo de cada log. Consulte
[Validação dos analisadores](../resources/validation.md#net-clr-usage-logs).

## Mais detalhes { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) e [BAM](bam.md): outros rastros de execução de programas
- [Tabela Mestre de Arquivos ($MFT)](mft.md) e [Diário USN](usn-journal.md): os horários dos arquivos de log
- [Microsoft: Ngen.exe e a tarefa de imagens nativas](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
