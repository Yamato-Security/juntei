# Guia de artefatos { #artifact-guide }

[**295 artefatos individuais em 72 famílias**](../overview/supported-evidence.md#individual-artifacts)

O Windows preserva vestígios sobrepostos no sistema de arquivos, no Registro, em bancos de dados de compatibilidade,
no histórico da interface do usuário, na contabilização de recursos e em produtos de segurança. O Juntei analisa essas fontes,
mas o investigador ainda precisa interpretar o que cada fonte significa.

## Escolha um artefato pela pergunta { #choose-an-artifact-by-question }

| Pergunta da investigação | Comece por aqui | Corrobore com |
|---|---|---|
| Qual política pode ter distribuído um script de inicialização para este computador? | [Estado das políticas no Registro](group-policy.md#registry) | [Arquivos de Política de Grupo](group-policy.md#files), [Prefetch](prefetch.md) |
| Quais linhas de comando do PowerShell foram salvas? | [Histórico do PowerShell](powershell-history.md) | Logs de eventos do PowerShell, telemetria de processos, Prefetch |
| O que uma sessão do PowerShell executou e o que ela exibiu? | [Transcrições do PowerShell](powershell-transcripts.md) | [Histórico do PowerShell](powershell-history.md), logs de eventos do PowerShell, telemetria de processos |
| O que foi digitado no Git Bash, em uma distribuição do WSL ou nos prompts do Python e do Node.js? | [Histórico de shells Unix e REPLs](shell-history.md) | [Histórico do PowerShell](powershell-history.md), eventos de criação de processos, [Prefetch](prefetch.md), `$MFT` e Diário USN |
| Este executável foi executado? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), logs de eventos |
| Quando um usuário iniciou um programa pela última vez no Windows 11, e ele travou? | [Logs do Assistente de Compatibilidade de Programas](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Quais programas do .NET Framework foram executados com cada conta, e quais bibliotecas eles carregaram? | [Logs de uso do CLR do .NET](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), eventos de criação de processos, `$MFT` e Diário USN |
| Este arquivo chegou a existir? | [Amcache](amcache.md), [$MFT](mft.md) | [Diário USN](usn-journal.md), [$I30](i30.md), [Índice do Windows Search](windows-search.md), ShimCache |
| Quais arquivos, e-mails e páginas estavam neste computador, e o que um documento dizia? | [Índice do Windows Search](windows-search.md) | [$MFT](mft.md), [Diário USN](usn-journal.md), [Outlook](outlook.md), [Navegadores web](browser.md) |
| Como eram as imagens, os vídeos e os documentos pelos quais um usuário navegou, mesmo depois de excluídos? | [Cache de miniaturas](thumbcache.md) | [Índice do Windows Search](windows-search.md), [Lixeira](recycle-bin.md), [$MFT](mft.md), [Diário USN](usn-journal.md) |
| Quando um arquivo foi criado, renomeado ou excluído? | [Diário USN](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), quarentena do Defender |
| O que um usuário enviou para a Lixeira, e quando? | [Lixeira](recycle-bin.md) | [Diário USN](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Que nome ou carimbo de data/hora existia antes de uma alteração de metadados? | [$LogFile](logfile.md) | [$MFT](mft.md), [Diário USN](usn-journal.md), [$I30](i30.md) |
| Quem é o proprietário de um arquivo, e quem pode alterá-lo? | [$Secure:$SDS](secure-sds.md) com [$MFT](mft.md) | [SAM](sam.md), logs de eventos Security |
| Em qual volume estava o destino de um atalho ou de um arquivo Prefetch? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [dispositivos USB](usb.md) |
| O que foi digitado no Bloco de Notas e nunca salvo, e quais arquivos estavam abertos nele? | [Abas do Bloco de Notas](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` e Diário USN |
| O que um usuário abriu? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Linha do tempo do Windows](activities-cache.md), SRUM, Prefetch |
| Quais programas e arquivos um usuário abriu, e por quanto tempo os programas ficaram em uso? | [Linha do tempo do Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Quais programas usaram a câmera, o microfone ou a localização, e quando? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), eventos de criação de processos |
| O que os dados de diagnóstico do Windows registraram sobre os aplicativos, dispositivos e páginas usados? | [Dados de diagnóstico](event-transcript.md) | [Navegadores web](browser.md), [Linha do tempo do Windows](activities-cache.md), [SRUM](srum.md), logs de eventos |
| Um programa transferiu uma grande quantidade de dados? | [SRUM](srum.md) | Telemetria de firewall, proxy, DNS, pacotes ou EDR |
| Quais sites um usuário visitou, e o que ele baixou? | [Navegadores web](browser.md), [Internet Explorer e Edge legado](webcache.md) | Logs de proxy e DNS, `$MFT` e Diário USN, Defender, SRUM |
| Quais conexões o firewall permitiu ou bloqueou, de quais endereços e para quais portas? | [Logs do Firewall do Windows](firewall.md) | Eventos 5156 e 5157 do Security, [SRUM](srum.md), [Redes](networks.md), logs de proxy, DNS e dos computadores remotos |
| O que o `certutil` ou o Windows baixou por URL, e o arquivo ainda está no cache? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), eventos de criação de processos, logs de proxy e DNS, `$MFT` e Diário USN |
| O que um programa colocou na fila para download ou upload com o BITS, e o que é executado quando o trabalho termina? | [Trabalhos do BITS](bits.md) | Log de eventos BITS-Client, eventos de criação de processos, [Prefetch](prefetch.md), `$MFT` e Diário USN, logs de proxy |
| Com quem um usuário trocou e-mails, e o que estava anexado? | [Outlook](outlook.md) | Logs de servidores e gateways de e-mail, `$MFT` e Diário USN, Defender, LNK e Jump Lists |
| Quais aplicativos exibiram notificações, e o que diziam as mensagens, os alertas e os lembretes? | [Notificações do Windows](notifications.md) | Os dados dos próprios aplicativos, [SRUM](srum.md), [Outlook](outlook.md), [Navegadores web](browser.md) |
| Quais solicitações web chegaram ao IIS ou foram rejeitadas pelo HTTP.sys? | [Logs W3C do IIS e HTTPERR](../commands/execution.md#parse-file-iis) | Logs de aplicativos web e eventos de criação de processos |
| Quais solicitações chegaram a um servidor Apache, Nginx ou Tomcat, e alguma delas parecia um ataque? | [Logs de acesso web](web-access-logs.md) | Logs de aplicativos web, arquivos na raiz web (`$MFT` e Diário USN), eventos de criação de processos |
| Quais clientes e contas usaram este servidor, e em quais dias? | [Registro de acesso do usuário (UAL)](ual.md) | Logs de eventos Security, logs de SMB e RDP, logs de firewall |
| Quem se conectou com AnyDesk, TeamViewer, Splashtop, RustDesk, Atera ou ScreenConnect, de onde, e o que transferiu ou executou? | [Logs de ferramentas de acesso remoto](remote-access-logs.md) | Eventos de criação de serviço e de logon, [Prefetch](prefetch.md), [Amcache](amcache.md), logs de firewall e de proxy |
| O que um usuário viu nos computadores que acessou pela Área de Trabalho Remota? | [Cache de bitmaps do RDP](rdp-cache.md) | [Acesso remoto (lado do usuário)](remote-access.md), [Jump Lists](jump-lists.md), os eventos de logon dos computadores remotos e o [UAL](ual.md) |
| Quais contas de domínio foram criadas, excluídas ou adicionadas a grupos privilegiados, e quais podem delegar? | [Contas do Active Directory](ntds.md) | Os logs de eventos Security dos controladores de domínio (4720, 4726, 4728, 4732, 4756), [Política de Grupo no Active Directory](group-policy-ad.md) |
| Um GPO distribuiu tarefas, scripts ou administradores para muitos computadores, e para quais? | [Política de Grupo no Active Directory](group-policy-ad.md) | Os logs de eventos da Política de Grupo dos computadores, [Cache do Agendador de Tarefas](taskcache.md), [Serviços](services.md), [SAM](sam.md) |
| Foi configurada persistência? | [Serviços](services.md), [TaskCache](taskcache.md), [Registro](registry.md) | Logs de eventos, Prefetch, `$MFT` |
| Quais tarefas agendadas estão registradas, o que executam, com qual conta e quando são iniciadas? Quando uma tarefa `.job` foi executada pela última vez? | [Arquivos de tarefas agendadas](scheduled-tasks.md) | [TaskCache](taskcache.md), logs de eventos do Agendador de Tarefas e Security, [Prefetch](prefetch.md) |
| Qual evento acionaria um comando ou script armazenado e o que seria executado? | [Repositório WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| O que o Defender detectou, e o que ele fez a respeito? | [Histórico de detecções do Defender](defender-history.md) | [Quarentena do Defender](defender-quarantine.md), logs de eventos |
| Quais programas o Defender verificou, e quais linhas de comando e arquivos ele relatou? | [Logs de proteção do Defender](defender-logs.md) | [Histórico de detecções do Defender](defender-history.md), [Prefetch](prefetch.md), logs de eventos |
| O que o Defender removeu? | [Quarentena do Defender](defender-quarantine.md) | Logs de eventos, `$MFT`, Diário USN |
| Contas locais foram adicionadas ou alteradas? | [SAM](sam.md) | Logs de eventos Security e histórico de transações do Registro |
| Quais credenciais um usuário salvou, para quais servidores e sites, e quais redes Wi-Fi o computador conhecia? | [Credenciais e chaves do DPAPI](dpapi.md) | Eventos de logon (4624, e 4648 com credenciais explícitas), [Acesso remoto (lado do usuário)](remote-access.md), [Redes](networks.md), [Segredos LSA](lsa-secrets.md) |
| Quem obteve um certificado da AC, e para qual identidade? Ele permite fazer logon como outra pessoa? | [Banco de dados da autoridade de certificação do AD CS](certlog.md) | Logs de eventos Security dos controladores de domínio (evento 4768 com campos de certificado), eventos de auditoria da AC, [UAL](ual.md) |

## Leia os avisos antes dos campos { #read-warnings-before-fields }

Toda página de artefato segue a mesma sequência:

1. **O que é** e quais perguntas ele pode responder.
2. **Onde encontrá-lo** e como a coleta o afeta.
3. **O que ele prova — e o que não prova.**
4. **Como analisá-lo** com o Juntei.
5. **Como ler cada campo de saída.**
6. **Como correlacioná-lo** com evidências independentes.
7. **Mais detalhes** para pesquisa de baixo nível.

!!! danger "Não trate registros incomuns como prova de atividade maliciosa"
    O Juntei analisa evidências para interpretação por um analista. As verificações do Persistence Hunter continuam disponíveis, mas uma entrada de inicialização configurada também pode fazer parte de uma administração legítima. Correlacione as observações com o contexto e evidências independentes antes de classificá-las como maliciosas.
