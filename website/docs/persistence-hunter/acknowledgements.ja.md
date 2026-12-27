# Persistence Hunter の謝辞 { #persistence-hunter-acknowledgements }

Juntei の `persistence-hunter` コマンドは、コミュニティによる 2 世代にわたる永続化ハンティングの成果の上に成り立っています。手法、実装、調査結果を調査者が利用できるよう公開してくださった作者とコントリビューターの皆さまに感謝します。

## PyrsistenceSniper: Python プロジェクト { #pyrsistencesniper-the-python-project }

[Hexastrike](https://github.com/Hexastrike) による [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) は、この機能が直接参照しているプロジェクトです。Juntei は、その 130 項目のチェック カタログを、既定の許可リスト、LOLBAS のスナップショット、分類の動作とともにネイティブの Rust に移植しています。参照しているバージョンは [コミット `b99c117`](https://github.com/hexastrike/PyrsistenceSniper/tree/b99c117a3cd16c33992a56dd698aedaec024460f) に固定しています。

Python プロジェクトは MIT ライセンスです。Juntei は、その著作権表示とライセンス表示を [`THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt) に保持しています。Juntei の実装は、Python インタープリターなしでオフラインで動作します。収集データの扱い、カバレッジのレポート、不完全な証拠の慎重な解釈については、[コマンド ガイド](../commands/persistence-hunter.md) で説明しています。

## PersistenceSniper: オリジナルの PowerShell ツール { #persistencesniper-the-original-powershell-tool }

[**PersistenceSniper**](https://github.com/last-byte/PersistenceSniper) は、PyrsistenceSniper の着想元となった、オリジナルの PowerShell 製の永続化ハンティング プロジェクトです。PyrsistenceSniper は Federico Lagrasta をクレジットしており、元のリポジトリでは Riccardo Ancarani をはじめとするコントリビューターもクレジットされています。Windows の永続化メカニズムを調査しやすくしてくださった元のプロジェクトとそのコントリビューターに感謝します。

Juntei が直接の移植元としているのは Python プロジェクトです。オリジナルの PowerShell ツールは、その系譜の源としてクレジットしています。また Juntei は、[hongson11698](https://github.com/hongson11698) が元のプロジェクトの [スケジュールされたタスクの COM 解決に関する PR #31](https://github.com/last-byte/PersistenceSniper/pull/31) と [スタート メニューのライブラリ/CLSID フォルダーに関する PR #32](https://github.com/last-byte/PersistenceSniper/pull/32) で提案したメカニズムも、独自に実装しています。これらは Python 版の参照カタログに追加したものです。ただし、どちらのアップストリーム プロジェクトについても、稼働中のシステム向けのすべての機能を Juntei のオフライン コマンドが実装しているわけではありません。

## 参考にした研究とツール { #supporting-research-and-tools }

- [MITRE ATT&CK](https://attack.mitre.org/) は、カタログに含まれる手法 ID を提供しています。手法へのマッピングはメカニズムの使われ方の可能性を示すものであり、一致するレジストリ値やファイルがあるだけで、ATT&CK に該当する攻撃と確定するわけではありません。
- [Microsoft Sysinternals Autoruns](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns) も、Windows の自動起動を調べるうえでの着想元として、PyrsistenceSniper が謝意を示しています。
- [LOLBAS](https://github.com/LOLBAS-Project/LOLBAS) は、悪用される可能性のある正規の Windows バイナリをまとめています。これらのバイナリを見分けられるとコマンドの解釈に役立ちますが、それだけでそのコマンドが悪意のあるものになるわけではありません。

Juntei 全体で使われているレジストリ、NTFS、Shell Link、イベント ログなどのパーサーの基盤については、[プロジェクト全体の謝辞](../acknowledgements.md) を参照してください。

[永続化メカニズムのガイド](index.md)に戻ります。
