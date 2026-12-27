# Windows 11 Notepad tab and window test files

`tests/notepad_tabs_cli.rs` checks `parse-file notepad-tabs` on these files: the files Notepad
wrote on a lab VM for these tests, the public test files of two open-source parsers and synthetic
files.

| Folder | Source | License | Expected (independent) |
| --- | --- | --- | --- |
| `windows11/` | Notepad 11.2609.11.0 on Windows 11 (build 26300.10251, ARM64) in a lab VM, driven with keystrokes for these tests: the `TabState` and `WindowState` folders at four moments, each under the profile path Notepad uses (`Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState`). See below | RPL-1.5, like Juntei | Their own values, the oracles below |
| `ogmini/11.2504.62.0/` | [ogmini/Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library)'s `NotepadStateLibrary/xUnitTests/TestFiles/11.2504.62.0`, commit ce53f9d66de4551fa78f3cb19df90d7820f08d94, unmodified, without the 1.7 MB tab file `215c7345-13c2-440a-b6bb-df737db3f327.bin` (the window still lists it) | MIT, `ogmini/LICENSE` | The library's xUnit tests and README |
| `notepad_parser/samples/` | [AbdulRhmanAlfaifi/notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)'s `samples`, commit f14171df0910e625dc2e6ec160de93ab7c8af9bd, unmodified, without the three files over 1 MB (`big_file/` twice and `vers/26200.6584/8f842aa4-044c-4044-9944-2b5de0d53548.bin`). Tab files from Notepad versions of 2024 (with the SHA-256 and two option bytes) and of build 26200.6584 (Markdown), English and Arabic text, right-to-left on and off. The files are not in `TabState` folders, so the tests read each with `-f` | MIT or Apache-2.0, `notepad_parser/LICENSE-MIT` and `notepad_parser/LICENSE-APACHE` | notepad_parser's output |
| `synthetic/` | Written by `python3 -I make_synthetic.py` (deterministic). `Users/sample/…`: an untitled tab typed with Backspace and Delete, an older file tab with a SHA-256, UTF-16BE, CR line endings and right to left, a file tab whose newer state file fails its CRC32 check, state files without a tab file, a state file of another tab file size and a window with 20 bytes of slack and a tab ID without a file. `damaged/`: tab files cut in the path, in the text and in the last edit chunk, a bad header CRC32, a bad edit chunk CRC32, an edit past the end of the text, an unknown tab type, a file that is not Notepad's, an empty file, an overlong number, an unpaired surrogate, a file time past the year 9999 and window copies cut in the tab list or with a bad CRC32. `exported/`: a tab, window and state file under other names | RPL-1.5 | Their own values |

## The lab VM's files

Notepad had never saved a session on the VM (`LocalState\TabState` did not exist). The test
files were made in `C:\Temp\notepad-claude\files\` with made-up text and set last write times:

| File | Content | Last write time (UTC) |
| --- | --- | --- |
| `saved-crlf.txt` | UTF-8, CRLF, 59 bytes | 2026-12-19T23:10:20.1234567 |
| `saved-lf.txt` | UTF-8, LF, 66 bytes | 2026-12-20T01:02:03.4567891 |
| `utf16le-bom.txt` | UTF-16LE with a byte order mark, CRLF | 2026-12-21T02:00:00 |
| `ansi-cr.txt` | Windows-1252 (`é`), CR only | 2026-12-21T03:00:00 |
| `メモ-utf8bom.txt` | UTF-8 with a byte order mark, Japanese, CRLF | 2026-12-22T05:06:07.0000001 |
| `edit-then-save.txt` | UTF-8, CRLF | 2026-12-21T04:00:00 |

Notepad opened the six files in one window. Text was added to `edit-then-save.txt`, which was
saved with Ctrl+S (at 2026-12-27T09:14:11.7904405Z) and then changed again; a line was added to
`saved-lf.txt` and a Japanese line to `メモ-utf8bom.txt` without saving. A new tab got an unsaved
draft with a Japanese line, a typo erased with Backspace and a word erased with Delete, and seven
characters were left selected. Another new tab got a line and was closed with "Don't save".

- `running/`: copied while Notepad still ran. Three file tabs and the draft hold edit chunks; the
  older WindowState copy still lists the closed tab, whose file Notepad deleted.
- `closed/`: after the window was closed. Notepad wrote the edits into each tab's text and state
  files beside the tabs without new edits.
- `reopened/`: Notepad started again. The draft got another line, a new tab got Markdown
  formatting (bold) and a second window (Ctrl+Shift+N) got one untitled tab.
- `final/`: the second window was closed with "Don't save" and Notepad was closed. Then Notepad
  was started again, the Markdown tab was closed with "Don't save", a new empty tab was opened and
  closed and Notepad was closed. The older WindowState copy lists the empty tab.

The stored file time of a file tab is the file's last write time when Notepad last read or saved
it, to the 100 ns: the values above and the time of the save. Notepad stored the CR-only
`ansi-cr.txt` with the line-ending value of CRLF. The files hold no names of people or computers
other than `analyst`, the profile folder they were copied under; `strings -el` and `strings` show
only the paths and the text above.

## Validation

Two oracles that share no code with Juntei read the files:

- An independent Python reader written for the comparison from ogmini's and Alfaifi's format
  notes compares every value of every record of the `windows11/`, `ogmini/` and `synthetic/`
  folders (1,449 values) and of four more snapshots of the lab session with Juntei's JSONL
  output: no differences on the lab and ogmini files. On the synthetic files it differs only where Juntei
  keeps what can be read and the stricter reader drops it: a cut text and a cut edit chunk, the
  tab placed by the only window copy with a whole tab list (which fails its CRC32 check), a file
  time out of range and the records of state files without a tab file and of a cut window copy.
- notepad_parser 0.2.0 (commit f14171df0910e625dc2e6ec160de93ab7c8af9bd, built from source) reads
  all 125 tab files of these folders, notepad_parser's own samples (with the big files) and the
  lab snapshots: 1,541 values (tab type, path, size, file time to the second, SHA-256, encoding,
  line endings, the text with notepad_parser's edit chunks applied, the number of chunks and, for
  tabs without a state file, the selection, word wrap, right to left, Unicode control characters
  and formatting) agree with Juntei's.

SHA-256:

```
378d4fe001e2a89b85dab17a204b65bc1b95f861d4bd082ee876ec0150edff89  notepad_parser/samples/not_saved/arabic/rtl_set/bc0695dd-4239-47fd-9ca1-5b5d5087575a.bin
83747521bce9d1fce33de6fd0050054f59c803f32e12b7fce05d18b23112b627  notepad_parser/samples/not_saved/english/rtl_unset/9f7c2ef9-5635-4629-a936-d388ca307aac.bin
c0b00bec17eefa4bbfa377da96e7e49bcfaf70a99f7d354faff276d469deda6a  notepad_parser/samples/saved/arabic/rtl_set/c5bf63ad-799d-4d39-a41a-fcc280410497.bin
540298af9b0424593883e740bfcdb33c00ac88158118bb9e64293f07c6a0edc6  notepad_parser/samples/saved/arabic/unsaved_mod/c5bf63ad-799d-4d39-a41a-fcc280410497.bin
d84f6260dc88c4a77e7a9aef2087cf3ea828e6d03a25845cc0633ce27fe428fc  notepad_parser/samples/saved/english/rtl_unset/22bb38a5-0bf4-4ff5-8aec-b821a534b3e0.bin
492cb6109c2bd985b37e94ea477aa059ccc5415bfbf369633d1a8a7be896a87c  notepad_parser/samples/saved/english/unsaved_mod/22bb38a5-0bf4-4ff5-8aec-b821a534b3e0.bin
5cc6306868f3fbcfefbfbe6180ddb9a069b6b344c5f1e29feed5c877fb6f63cf  notepad_parser/samples/vers/26200.6584/2adb69ab-7ba0-4f17-9e09-88951912afd9.bin
d06a59c220b0f9237a018ab1fa86f849c2d40a0ec6b80d0f69c87e6a3d78da30  notepad_parser/samples/vers/26200.6584/9bad4cfd-7ba4-4b42-b219-5bb0e82464fc.bin
c00632272bde953b9852a39436510f216dfe2c75bd2754ca7ab1f46b49f513fe  ogmini/11.2504.62.0/TabState/00bc8eb6-b8bb-459b-973a-a998b734b47c.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ogmini/11.2504.62.0/TabState/00bc8eb6-b8bb-459b-973a-a998b734b47c.1.bin
2ccb974d017fd09cd92639d223c32e1e390ad7d29cca804311c5e5f1ca823052  ogmini/11.2504.62.0/TabState/00bc8eb6-b8bb-459b-973a-a998b734b47c.bin
7b81b5b15914e55914632e6ef0f0a6af307067dc5b9af70731f52c86b49a9901  ogmini/11.2504.62.0/TabState/1d971dfe-9e67-4849-a7e5-a46f4100ad0b.0.bin
988cb53bcbacbc8cedd480ae481edbe9bb22173cb043dcc157f11ef5e340fd7f  ogmini/11.2504.62.0/TabState/1d971dfe-9e67-4849-a7e5-a46f4100ad0b.1.bin
fbb3a67df0fcc903d838aa0f07bfb8d53f4abef33a668ade60ee4436f277c349  ogmini/11.2504.62.0/TabState/1d971dfe-9e67-4849-a7e5-a46f4100ad0b.bin
45617843a18a754b715c6574e6b289baaa17018b9afdbe4a7a7e9a0c2a5db7da  ogmini/11.2504.62.0/TabState/3249c0ef-a5ef-4dc6-bb00-b84a1dab317f.bin
e25276a705defc56e9adb3deaf02332c5415ec990f6c3ad90424c29b3a0dc9fa  ogmini/11.2504.62.0/TabState/8508552a-b3e8-46d6-9203-9c75dd0b24a5.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ogmini/11.2504.62.0/TabState/8508552a-b3e8-46d6-9203-9c75dd0b24a5.1.bin
15a7f3a11c41f9724a59c1c45676daced87a2ff935c2e58b87ddc971ba5336da  ogmini/11.2504.62.0/TabState/8508552a-b3e8-46d6-9203-9c75dd0b24a5.bin
06020b89c7e619caa83d7cd5febc5627413ceefcb07eab7b74baf26eb419a546  ogmini/11.2504.62.0/TabState/abb3d672-e5d2-4994-9bc3-483a44805b16.bin
9d990837892e7b9bdcd4ea7ad41d1b275cdc65279f7465ce85a2f0bca454f6de  ogmini/11.2504.62.0/WindowState/7e53e928-c430-4045-95f5-0619f1d906dd.0.bin
c836845ba4726dd6d6a3edb0f676117006851bb850dc79d4005d279c1c68517e  ogmini/11.2504.62.0/WindowState/7e53e928-c430-4045-95f5-0619f1d906dd.1.bin
048029142dd0abed631c016cdbfda7e7069bc0f4bffc0bbfbf15c68afe328cde  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000001.bin
72236c273cc64fafb29c6177476a9d9f30aac507fb136fcd86dd0673dc37dda5  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000002.bin
20e83c14816fd29188326a341c5f4c6aba0a4b6a212934accf967ab598c83e3a  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000003.bin
effcd954300f4a3291cd24895a0e8f6118caaa6fe25d11d58a2286d54e06c4eb  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000004.bin
c1896c5c374a6aa189f63055104e435c4ca80ddf5434c458f43f7b38fe4454a5  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000005.bin
802437be8f7fdb3d407edf2d6151f73718cf505ffa689b800665917c860c5928  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000006.bin
4a836914fba043fdb4c7f67e22e283aac2ec1459b1df16e4087631019986c362  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000007.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000008.bin
bbfd48476cd10068100e8b078d196eb665041a4aaada1ee3d2d9c0b0bb4b6b8f  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-000000000009.bin
752f6b18abd96630e1ff93f712a303d0a565427b0252da7aa5c187ea0741e39e  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-00000000000a.bin
fa557f372b3418ab676f13ab0e01763f8d188369c0f2e6d3a5ab5985716aba57  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-00000000000b.bin
80b7ebe7daaa1880a54371cb157cf015bf24a19a0a63d92f48de3bc03c75af8d  synthetic/damaged/LocalState/TabState/33333333-0000-4000-8000-00000000000c.bin
a992bd979e393b1ecdad14cf8a29ee2e1d2f318f6dda5d3f9ad951b3a130444c  synthetic/damaged/LocalState/WindowState/44444444-0000-4000-8000-000000000001.0.bin
ee60357967009f6c1793cf89b3383620679b6c0b0fa698030a46920bc7139bd4  synthetic/damaged/LocalState/WindowState/44444444-0000-4000-8000-000000000001.1.bin
c6a00f2a6e64bea92fe2500812e593b069e41d872f6629378bcdc6c7f48c8448  synthetic/exported/state-copy.dat
5b619ad9af0c27fcec26f5763aff35f190d9dcec748bfc8930b59cfba366cb23  synthetic/exported/tab-copy.dat
690fb2fcaa82faf008c5b5974db541dccf61bf665fd989262f42a2fa7a2762da  synthetic/exported/window-copy.dat
9d0208fdc60c90f0d8752aa8d863d6b773b5f31270f471f604df93c8ce8bd4e1  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000001.bin
e18d765f7749e349a8d17d4345428e753a6a0b41179ecabe98b5e6efdcd40df4  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000002.bin
f4fded4f4cf008f63103593c133ee22d6823fc22eca6fa849b6f4f07fb933e64  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000003.0.bin
3eb5376194deb7ea1567df01db0891832820b2b948f0ef3d50fee6ed8a2f21ba  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000003.1.bin
5ebd0efd1b40a86a18dccfa8e77f9eed469a5f157f25eb505f10a06180e913e0  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000003.bin
c5f9d189a22aecd2115e7bd85420aaf30751111dcc7a06f911ea60bc5a46ea04  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000004.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000004.1.bin
7badcf10805d1399f67fd578d968e5959c1f367a06b54d6c2e62b6206ac38a70  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000005.0.bin
197eedf81b0e76b3f9d577feae020ad7011f2b3ba4e4815de3bbe77360e69d5e  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/11111111-0000-4000-8000-000000000005.bin
4e21b68237e678f42d8e9e627d1dfbbb9006155196a41500b11b00b7f2ddf87d  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/22222222-0000-4000-8000-000000000001.0.bin
cafc7ebab4495edb1b400cc80838483ec94a6c2f0a1e50fce977bbe5b6712521  synthetic/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/22222222-0000-4000-8000-000000000001.1.bin
61b8ed06ef29ea813f6ad58be8089822cb27df20ca8810fb1e6c2af9f12deefb  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.bin
8454a5563d520d7a9cc950bc250a04f5e9a50f9de4be5709c2ce5be4217b4191  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.bin
879793a318780d4b1dba29991d52e73ea4801a483c626b28e47f1e1d19eb263b  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.bin
0c5e9787cbe347b06995aa272b204692dc5206e559292a96f523427d0cb092aa  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.1.bin
d4ac8bcf98a578101636e5f12772f3675d7f78f57ea85e4da5b21207140c5188  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin
883f755a6f45cc7ea92f3c2e639158583d1760d44a2866af3738c6fd3ab80c94  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin
16ce0c051a4427fe0c98156cfcedefdd2ce155317b4fb9a8e98ac1b75d507238  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.1.bin
95526ae4852f0ac521a5bd129c9ab0706d82bbe15b087eef5c03b3366d98db16  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.bin
bfbdf39caf5f8412358d3e0cff937250dbbf2a86af6f2772d5121c04436ed99f  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.1.bin
73575a4026b9f8974a7beb1b623fb3a2c64e21cb1612c648f473f12afbf38b85  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.bin
99151be764f993c4b19eb4f1f08265049cbaf6d65e73d8c9a08c3b5e018b31af  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.0.bin
057aeeb7c7f75659d0705833dd4ffed6a273816a68cf6f8b0f65514b41aea986  windows11/closed/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.1.bin
8a83175a3da3e1520e9e2a2fb838631f7e59e2d94f131a0b8f01b8daeceb44d4  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.0.bin
55893c144a7884c20dc97cd55a761f5ebcc65f1f9390688bc6e535764b8d6e6c  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.1.bin
61b8ed06ef29ea813f6ad58be8089822cb27df20ca8810fb1e6c2af9f12deefb  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.bin
11571f46b82f99b61cf6e0160dcb284eaa508656babb2967a6069558b6d68047  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.1.bin
8454a5563d520d7a9cc950bc250a04f5e9a50f9de4be5709c2ce5be4217b4191  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.bin
95c289b18db113b6b2f9cf85ec1330fffcc8eaa3d435e6d5932c92888d51b5ed  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.1.bin
879793a318780d4b1dba29991d52e73ea4801a483c626b28e47f1e1d19eb263b  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.bin
0c5e9787cbe347b06995aa272b204692dc5206e559292a96f523427d0cb092aa  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.1.bin
d4ac8bcf98a578101636e5f12772f3675d7f78f57ea85e4da5b21207140c5188  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin
ee9226b50bc88f39eeb89f30545d30e6139ccff7bd284576b227824743fec5cc  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin
16ce0c051a4427fe0c98156cfcedefdd2ce155317b4fb9a8e98ac1b75d507238  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.1.bin
95526ae4852f0ac521a5bd129c9ab0706d82bbe15b087eef5c03b3366d98db16  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.bin
bfbdf39caf5f8412358d3e0cff937250dbbf2a86af6f2772d5121c04436ed99f  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.1.bin
73575a4026b9f8974a7beb1b623fb3a2c64e21cb1612c648f473f12afbf38b85  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.bin
1f22b625202a952d45afd0ef1643900173a134010b2322e87859e58499a97f44  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.0.bin
e69d278fb341664a01e92c6b7d705eb0ead43a3a5f79e60fc729d9940380ff4e  windows11/final/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.1.bin
61b8ed06ef29ea813f6ad58be8089822cb27df20ca8810fb1e6c2af9f12deefb  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.bin
8454a5563d520d7a9cc950bc250a04f5e9a50f9de4be5709c2ce5be4217b4191  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.bin
879793a318780d4b1dba29991d52e73ea4801a483c626b28e47f1e1d19eb263b  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.bin
d4ac8bcf98a578101636e5f12772f3675d7f78f57ea85e4da5b21207140c5188  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin
02baaaa1ace8e9ebb16a94bc93df09421d97fae4bbfe2191d2d1fe32117d71a5  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin
95526ae4852f0ac521a5bd129c9ab0706d82bbe15b087eef5c03b3366d98db16  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.bin
b23a865774fa50c91b99180e363636362592ec8232f80579b1f19ea9af850678  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/d5ddf31b-791f-4f73-95ae-1f085a3ae359.bin
73575a4026b9f8974a7beb1b623fb3a2c64e21cb1612c648f473f12afbf38b85  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.bin
eda8e30e705319933ad940657d3ef3cb145646d3101c4917b09a1ef74f7d881e  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/f4d3a5a5-4d3c-4ed6-84fd-16cb30dc76c1.bin
ba9c1acb78b9e65659b52a1881baded67e66a1ab3d963f6892f1bbc6591c35e9  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/2fdcbe0a-11f3-406e-a3c6-30a5225c2c6c.0.bin
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/2fdcbe0a-11f3-406e-a3c6-30a5225c2c6c.1.bin
43d4cd7786dd398fe8e28dac8242a34b2817b9d7512400eb4da4ac5b2f5e46ba  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.0.bin
23418dee430c8bc66b21ac4f73679bd77f24d319ed3e5fa6d0d40aee33bdc804  windows11/reopened/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.1.bin
0477f06e08981d71a078b3aa627bac3e9af48852083e3577295c254540fe57e7  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/40406216-e488-4ede-9b76-9c366e8148eb.bin
58544ad68038a457157e82f4680dca5e3c85f10c3db1f8466d3361f7e57da5dd  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/84289976-45ee-4f29-99cf-82abb208d71c.bin
bbe2d5ffa010451046b55b470fe4b77543d08293849a719ba891910254ea689d  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8d2607fc-9d17-41ed-8cc7-527092c1246d.bin
d4ac8bcf98a578101636e5f12772f3675d7f78f57ea85e4da5b21207140c5188  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin
178d4d0dd283a7e2a86821669918a0e8f0a72d1b4e9f91273d593d847903554d  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin
95526ae4852f0ac521a5bd129c9ab0706d82bbe15b087eef5c03b3366d98db16  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/bd35633a-ecc9-4e68-a7e1-9478acc282c8.bin
73575a4026b9f8974a7beb1b623fb3a2c64e21cb1612c648f473f12afbf38b85  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState/deab0578-6675-452d-8e55-01a81ec91ecf.bin
99151be764f993c4b19eb4f1f08265049cbaf6d65e73d8c9a08c3b5e018b31af  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.0.bin
057aeeb7c7f75659d0705833dd4ffed6a273816a68cf6f8b0f65514b41aea986  windows11/running/Users/analyst/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/WindowState/51a0c5de-5d34-46c0-82c7-4dc615c0dfec.1.bin
```
