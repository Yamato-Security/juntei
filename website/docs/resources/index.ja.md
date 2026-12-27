# 記事と参考文献 { #articles-and-references }

このページには、アーティファクト ガイドより深く学びたい読者のために、質の高い出発点を集めています。各アーティファクト ページの **「さらに詳しい情報」** セクションには、より的を絞った低レベルの資料へのリンクがあります。

## 初心者向け DFIR オリエンテーション { #beginner-dfir-orientation }

- [SANS Windows Forensic Analysis ポスター](https://www.sans.org/posters/windows-forensic-analysis/) — 一般的な Windows アーティファクトとその場所を視覚的にまとめたマップ。
- [SANS Hunt Evil ポスター](https://www.sans.org/posters/hunt-evil/) — ハンティングで役立つ実践的な着眼点と、Windows 調査で押さえておきたいポイント。
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) — 学習やパーサーの検証に使える、公開されたアーティファクトのサンプル。
- [Velociraptor アーティファクト リファレンス](https://docs.velociraptor.app/artifact_references/) — 多数の Windows アーティファクトについて、収集の観点からの説明と VQL による実装。
- [Plaso ドキュメント](https://plaso.readthedocs.io/) — 複数のアーティファクトを横断して分析するための、タイムラインの考え方とパーサー。

## ファイルシステムのアーティファクト { #file-system-artifacts }

- [Microsoft: マスター ファイル テーブル](https://learn.microsoft.com/en-us/windows/win32/fileio/master-file-table)
- [Microsoft Open Specifications: NTFS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-ntfs/)
- [Microsoft: 変更ジャーナル](https://learn.microsoft.com/en-us/windows/win32/fileio/change-journals)
- [Microsoft: USN_RECORD_V2](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-usn_record_v2)
- [Microsoft: セキュリティ記述子](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptors) と [SDDL](https://learn.microsoft.com/en-us/windows/win32/secauthz/security-descriptor-string-format)
- [Microsoft Open Specifications: MS-DTYP](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-dtyp/) — セキュリティ記述子、ACE、条件式。
- [libfsntfs のフォーマット ドキュメント](https://github.com/libyal/libfsntfs/tree/main/documentation)
- [Omer Ben-Amram の mft パーサー](https://github.com/omerbenamram/mft)
- [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) — INDX レコードとインデックス スラックのカービングに対応した NTFS パーサー。
- [INDXRipper](https://github.com/harelsegev/INDXRipper) — `$I30` のスラックからファイル名をカービングします。
- [LogFileParser](https://github.com/jschicht/LogFileParser) — NTFS トランザクション ログの詳しい研究と解析。
- [ntfs-linker](https://github.com/strozfriedberg/ntfs-linker) — `$LogFile`、`$MFT`、USN の履歴を関連付けます。

## 実行およびインベントリのアーティファクト { #execution-and-inventory-artifacts }

- [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic)
- [libyal libscca](https://github.com/libyal/libscca) — Prefetch フォーマットの調査とライブラリ実装。
- [Mandiant: フォレンジック調査におけるアプリケーション互換性キャッシュの活用](https://www.mandiant.com/resources/blog/leveraging-application-compatibility-cache-forensic-investigations)

## ユーザーアクティビティのアーティファクト { #user-activity-artifacts }

- [Microsoft Open Specifications: Shell Link (MS-SHLLINK)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-shllink/)
- [Microsoft Open Specifications: Compound File Binary (MS-CFB)](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/)
- [LnkParse3](https://github.com/Matmaus/LnkParse3)
- [Microsoft: Extensible Storage Engine](https://learn.microsoft.com/en-us/windows/win32/extensible-storage-engine/extensible-storage-engine)

## レジストリと永続化 { #registry-and-persistence }

- [Microsoft: レジストリ値の型](https://learn.microsoft.com/en-us/windows/win32/sysinfo/registry-value-types)
- [Maxim Suhanov の Windows レジストリ形式仕様](https://github.com/msuhanov/regf)
- [yarp](https://github.com/msuhanov/yarp) と [libregf](https://github.com/libyal/libregf) — ハイブの低レベル解析と復元に関する参考資料。
- [Microsoft: Services レジストリ ツリー](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/hklm-system-currentcontrolset-services-registry-tree)
- [Microsoft: タスク スケジューラ スキーマ](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [MITRE ATT&CK: Scheduled Task/Job](https://attack.mitre.org/techniques/T1053/)
- [Microsoft Open Specifications: SAM Remote Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-samr/)

## Defender とマルウェアの取り扱い { #defender-and-malware-handling }

- [Microsoft: Defender で隔離されたファイルを復元する](https://learn.microsoft.com/en-us/defender-endpoint/restore-quarantined-files-microsoft-defender-antivirus)
- [dissect.target Defender プラグイン](https://docs.dissect.tools/en/latest/projects/dissect.target/plugins/os/windows/defender.html)
- [defender-dump](https://github.com/knez/defender-dump) — 研究と抽出のための、別個の実装。
- [FIRST Malware Analysis Fundamentals](https://www.first.org/global/sigs/malware/analysis/) — マルウェアの取り扱いと分析に関する資料。

## YARA ハンティング { #yara-hunting }

- [YARA Forge](https://github.com/YARAHQ/yara-forge): Core、Extended、Full のルールパッケージです。
- [Boreal](https://github.com/vthib/boreal): `yara-scan` が使うポータブルな Rust エンジンです。
- [YARA ルールの書き方](https://yara.readthedocs.io/en/stable/writingrules.html): ルール言語のリファレンスです。

## Juntei パーサー プロジェクト { #juntei-parser-projects }

- [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser)
- [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`$MFT`、`$I30`、USN ジャーナル、`$LogFile`、`$Boot`、`$Secure:$SDS`)
- [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser)
- [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)
- [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser)
- [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser)
- [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)

!!! note "外部資料の内容は変わることがあります"
    記事の主張は、対象の Windows バージョンと収集したデータに照らして確認してください。有用な記事でも、普遍的なルールではなく、特定の世代のオペレーティング システム、特定のバージョンのパーサー、あるいは特定の実験について述べている場合があります。
