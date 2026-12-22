# PowerShell transcript test files

Public PowerShell transcripts with their license beside them, transcripts PowerShell 7 wrote for
these tests, and a set written for these tests. `tests/powershell_transcript_cli.rs` checks
`parse-file powershell-transcript` on all of them, and on plaso's files against plaso's own
expected values.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/powershell_transcript.txt` (Windows PowerShell 5.1 in English) and `test_data/powershell_transcript_ger.txt` (in German), commit 34d63daad1beee52006f93de75ff17934700e3af. Their content is unchanged (UTF-8 with a byte order mark, CRLF); they are renamed as PowerShell names transcripts, the German one with the name its first line of output gives | Apache-2.0, `plaso/LICENSE` and `plaso/NOTICE` | plaso's `tests/parsers/text_plugins/powershell_transcript.py`: the header values of each, and the commands and output that plaso joins with `; `, for the English session and the German file's first two parts |
| `pwsh7/` | Written by PowerShell 7.6.6 on Linux with `Start-Transcript`: an interactive session with `-IncludeInvocationHeader` (a command on three lines and an error), a `-Command` run, `-UseMinimalHeader` and then `-Append`, and a session without PSReadLine stopped by killing the process. `policy/20261223/` was written with transcription turned on in `powershell.config.json` (`EnableTranscripting`, `EnableInvocationHeader` and `OutputDirectory`). The computer name, user name and folder were replaced with `host01`, `analyst` and `/home/analyst/work`, and the program's path with `/opt/microsoft/powershell/7/pwsh.dll`; the files are renamed as PowerShell names transcripts. UTF-8 without a byte order mark, LF | RPL-1.5, like Juntei | Its own values |
| `synthetic/` | Written for these tests in Windows PowerShell's layout. `C/Users/alice/Documents/20240305/`: an interactive Windows PowerShell 5.1 session (UTF-8 with a byte order mark, CRLF) with commands on several lines (a here-string, a script block and a line ending with a pipe), a remote session's prompts, a nested prompt and an error, then an appended session with invocation headers, one of them with a date that does not exist, and no end. `C/Transcripts/20240306/`: a policy transcript of a script run as SYSTEM, in UTF-16LE with a byte order mark, with a host application on three lines and `PS>` prompts. `C/Users/bob/Documents/`: the shorter header of Windows PowerShell 2.0 to 4.0. `carved/`: a file without its start, and one cut short in its header | RPL-1.5, like Juntei | Its own values |

SHA-256:

```
c17fbbedb8288c6e928192130862df847b7866991380cecb37722386b8ec8036  plaso/PowerShell_transcript.MSEDGEWIN10.pl4s0En1.20220721023749.txt
775560e9b66df9a9c6f8bfbdbf903ac85a79eb2614ce823a3c1c80abaa59a3f9  plaso/PowerShell_transcript.MySystem.rvARGulQ.20220824122111.txt
9145a16ca2bd682fa215a6cd5b4080e69a66cb2136bdff6a8ac778b063c7f63a  pwsh7/policy/20261223/PowerShell_transcript.host01.Op8Dyn5l.20261223070737.txt
d8d3f6cc57e5c81867208bf894fb2848c470b088dde1bfbd035fd871a21b10b5  pwsh7/policy/20261223/PowerShell_transcript.host01.Tfl2tYuH.20261223070737.txt
a4fc3c07f1a972fe9782546ba0d1631874445046564e76c60b47f3ac11927ac4  pwsh7/PowerShell_transcript.host01.b7NwX2pd.20261223070415.txt
72688fc90c8b8ff7f9b6c55c5c84e9fea437fa0e44cd87a0ec87170c5427e4dd  pwsh7/PowerShell_transcript.host01.Hq4mT9sa.20261223070155.txt
1dd8f98aa78d4217aae0caa859da1789eda2af78f63a0ee8616360badd8488a6  pwsh7/PowerShell_transcript.host01.Rk3vQz8L.20261223070359.txt
d89fbf4de3e966b233d81917974eb2fc73804c7eb28166891d55c3ab3b19152e  pwsh7/PowerShell_transcript.host01.u2LcY6fe.20261223070155.txt
22948abcc5b368a276ebf4ed5dd385d765f2a608dce02d3e942ad3b2659fcfab  pwsh7/PowerShell_transcript.host01.zP8kD3rw.20261223070155.txt
5a60195c28983df4bf6c38893d461c9eed67870184fcb7c0c607f463bb64f43e  synthetic/carved/PowerShell_transcript.WS01.Pw5Ns7Ke.20240305130000.txt
49f1a1ee17c6aefb4a21df8a1ca844b15fec3575f577ea8d3685bdc547a8502e  synthetic/carved/PowerShell_transcript.WS01.Tr8Hd1Qw.20240305113000.txt
514d8d5d71e5686d1eeb0105560506e5a88832b9614ce0649bc4653ca6565040  synthetic/C/Transcripts/20240306/PowerShell_transcript.SRV01.Zx9Pq4Rt.20240306220001.txt
b150f0021c09c96e23f759ea4d7220c4e07898981853d232ac1bf440be41f483  synthetic/C/Users/alice/Documents/20240305/PowerShell_transcript.WS01.Kq7Lm2Xa.20240305091244.txt
2d017218e42f64835d69e99da3e2bfd2f4b869b860f23e8e4dde96e9d4530e34  synthetic/C/Users/bob/Documents/PowerShell_transcript.20131002142734.txt
```
