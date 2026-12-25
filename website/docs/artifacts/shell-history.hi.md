# Unix शेल और REPL इतिहास { #unix-shell-and-repl-history }

## इतिहास क्या दर्ज करते हैं { #what-the-histories-record }

Unix shells और Python तथा Node.js के prompts (REPLs) उनमें टाइप किए गए commands को उपयोगकर्ता के home folder
की एक file में सहेजते हैं। Windows पर ये files Git Bash से, Windows पर चलाए गए Python और Node.js से, और WSL
distributions के Linux file systems से आती हैं:

| File | किसने लिखी | समय |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin और MSYS2) | केवल तब, जब `HISTTIMEFORMAT` set था: हर command से पहले एक `#<seconds>` line |
| `.sh_history` | ksh93 (एक binary file), या POSIX mode में bash (text) | कोई नहीं |
| `.zsh_history`, `.zhistory` | zsh | केवल `EXTENDED_HISTORY` के साथ: हर command के शुरू होने का समय और वह कितनी देर चला |
| `.local\share\fish\fish_history` | fish | हर command का आख़िरी run (`when`), और fish 4.8 और बाद के versions में, अगर command एक से ज़्यादा बार चला हो, तो उसका पहला run (`added_when`) |
| `.python_history` | Python का prompt: GNU readline, libedit (जैसे macOS पर) या Python 3.13 और बाद के versions का नया REPL (Windows पर भी) | कोई नहीं |
| `.node_repl_history` | Node.js का prompt (script के बिना `node`) | कोई नहीं |

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> किसी ने उपयोगकर्ता के account (या WSL उपयोगकर्ता के
account) में उस program के prompt पर वह command टाइप किया, और समय मौजूद हो तो उस समय, जब shell ने उसे दर्ज
किया। History entry यह नहीं दिखाती कि command सफल हुआ या उसने क्या किया।

## स्थान और संग्रह { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

यही नाम इन सभी home folders में, और service और system profiles में
(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`) पढ़े जाते हैं। WSL 1 हर
distribution की files एक `rootfs` folder में रखता है। WSL 2 उन्हें एक `ext4.vhdx` disk में रखता है, जिसे
Juntei नहीं पढ़ता: histories को उस disk से बाहर copy करें (उदाहरण के लिए उसे Linux में mount करके) और उन्हें
`-d` या `-f` से parse करें।

Directory input और `auto-parse` किसी profile या WSL home folder में केवल यही नाम पढ़ते हैं, बड़े-छोटे अक्षरों
का भेद किए बिना: उदाहरण के लिए, `Documents` में रखी `.bash_history` नहीं पढ़ी जाती। `HISTFILE`,
`PYTHON_HISTORY`, `NODE_REPL_HISTORY` और `fish_history` variable किसी history को दूसरे नाम से या दूसरी जगह
सहेज सकते हैं, और Cygwin और MSYS2 के अपने home folders होते हैं (`C:\cygwin64\home\<user>`,
`C:\msys64\home\<user>`): उन files को `-f` से parse करें, जो कोई भी file पढ़ता है और नाम से पता न चलने पर
format को file की सामग्री से पहचानता है। Kumade user profiles और WSL distributions में मौजूद histories एकत्र
करता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **ज़्यादातर entries का कोई समय नहीं होता।** bash time stamps केवल तब लिखता है, जब file सहेजने वाले shell में
  `HISTTIMEFORMAT` set था (ज़्यादातर distributions इसे set नहीं करते), zsh केवल `EXTENDED_HISTORY` के साथ, और
  Python, Node.js और ksh93 कभी नहीं। बिना समय वाली entries उसी क्रम में होती हैं, जिसमें वे सहेजी गईं। उन्हें
  समय-क्रम में रखने के लिए file के modification time और अन्य आर्टिफ़ैक्ट का उपयोग करें।
- **समय वह है, जब shell ने command दर्ज किया।** bash और fish वह समय दर्ज करते हैं जब command enter किया जाता
  है, उसके चलने से पहले, और zsh उसके शुरू होने का समय, साथ में यह कि वह कितनी देर चला। कई बार चलाया गया fish
  item, fish के file को दोबारा लिखने के बाद, `when` में अपने आख़िरी run का समय रखता है; fish ऐसा लगभग हर 25
  commands पर करता है। fish 4.8 और बाद के versions पहला run भी रखते हैं, item के `added_when` में।
- **Histories shell से exit करने पर सहेजी जाती हैं।** bash, Python, Node.js और zsh (जब तक
  `INC_APPEND_HISTORY` या `SHARE_HISTORY` set न हो) session समाप्त होने पर अपनी history लिखते हैं, और fish हर
  command के बाद। बंद की गई window या kill किए गए process के कारण कोई session छूट सकता है, और collection के
  समय चल रहे session के commands file में नहीं होते।
- **हर command सहेजा नहीं जाता।** उपयोगकर्ता history बंद कर सकते हैं या साफ़ कर सकते हैं (`unset HISTFILE`,
  `history -c`, `HISTFILE=/dev/null`, `fish --private`), space से शुरू होने वाले commands (bash का
  `HISTCONTROL`, zsh का `HIST_IGNORE_SPACE`, fish default रूप से) या दोहराए गए commands छोड़ सकते हैं, और file
  को edit या delete कर सकते हैं। Shells केवल सबसे नई entries भी रखते हैं (bash default रूप से 500, Node.js
  1,000)। किसी command का न होना कुछ साबित नहीं करता।
- **bash के कई lines वाले commands।** Time stamps के साथ, किसी time stamp line के बाद अगली time stamp line तक
  की lines एक entry होती हैं, जैसे `HISTTIMEFORMAT` set होने पर bash उन्हें पढ़ता है। `HISTTIMEFORMAT` के बिना
  चल रहे किसी shell ने बाद में ऐसी file में जो commands जोड़े, वे भी वैसे ही दिखते हैं और अपने से पहले वाली
  entry का हिस्सा बन जाते हैं; लंबी entries को line-दर-line पढ़ें। Time stamps के बिना, bash कई lines वाले
  command को एक line पर (`cmdhist`) सहेजता है, या `lithist` के साथ कई lines पर, जिन्हें अलग-अलग commands से
  अलग पहचाना नहीं जा सकता।
- **Node.js पुराना text पीछे छोड़ देता है।** Node.js अपनी history को file की शुरुआत के ऊपर लिखता है, file को
  छोटा किए बिना, इसलिए जब history छोटी हो जाती है, तो किसी पुरानी, लंबी line का अंतिम हिस्सा नई lines के बाद
  रह जाता है: आख़िरी line दो commands का मिश्रण हो सकती है (Juntei के tests में ऐसी एक line है)।
- **ksh93 `r` या `hist -s` से चलाए गए command को दो बार लिखता है।** वह पहले वह लिखता है जो टाइप किया गया था
  (`r print`), उसे cancelled चिह्नित करता है, और फिर वह command लिखता है जो चला। Juntei cancelled command को
  बिना `EntryNumber` वाली row के रूप में रखता है।
- **उपयोगकर्ता एक folder का नाम है।** `User` Windows profile folder (`Users\<name>`) या Linux home folder
  (`home\<name>`, या `root`) है, जो WSL में Linux account होता है, Windows account नहीं। Profile folder का नाम
  account के नाम से अलग हो सकता है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे
जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: हर shell की files और entries, कितनी entries
में समय है, सबसे पहला और सबसे आख़िरी समय, और users। मौजूदा output को overwrite करने के लिए `-C` जोड़ें।
Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर history entry के लिए एक record लिखता है, file के क्रम में, और हर format को उसी तरह पढ़ता है जैसे
उसे लिखने वाला program उसे वापस पढ़ता है:

- **bash**: हर line पर एक command। जो line `#` और एक अंक से शुरू होती है, वह time stamp है (bash 5.3 का
  `HIST_TIMESTAMP_START`), और उसके बाद की lines एक command हैं। 0 वाला, बहुत बड़ा, 2004 से पहले का (जब bash ने
  इन्हें लिखना शुरू किया) या `#` के बाद अंकों के अलावा कुछ और रखने वाला time stamp कोई समय नहीं देता, क्योंकि
  वह किसी command की line हो सकती है, और `Problems` यह बताता है। जिस time stamp के बाद कोई command न हो, वह
  बिना command वाली row बनता है। Line feed से पहले का CR हटा दिया जाता है। bash line feed के बिना वाली आख़िरी
  line नहीं पढ़ता; Juntei उसे दिखाता है और यह बात दर्ज करता है।
- **zsh**: `\` पर समाप्त होने वाली line अगली line में जारी रहती है। `: <start>:<elapsed>;<command>` शुरू होने
  का समय और अवधि देता है (पुराने versions द्वारा लिखा गया समाप्ति का समय भी अवधि देता है)। zsh के metafied
  bytes decode किए जाते हैं, और शुरुआत में `\:` एक `:` है। जो line `:` से शुरू होती है लेकिन इस रूप में नहीं
  है, वह पूरी दिखाई जाती है (zsh उससे एक खाली command पढ़ता है)।
- **fish**: हर `- cmd:` item, अपनी `when`, `added_when` और `paths` lines के साथ; `\\` और `\n` ही एकमात्र
  escapes हैं। जिन lines को fish अनदेखा करता है, वे कारण सहित, बिना `EntryNumber` वाली rows के रूप में रखी
  जाती हैं।
- **Python**: हर line पर एक command। नया REPL कई lines वाले command की आख़िरी line को छोड़कर हर line को CR से
  समाप्त करता है; वे lines एक command हैं। `_HiStOrY_V2_` से शुरू होने वाली file libedit की है, जिसके escapes
  (`\040`, `\M-`, `\^`) decode किए जाते हैं।
- **Node.js**: हर line पर एक command, सबसे नया पहले: पहली line का `EntryNumber` सबसे बड़ा होता है। Node.js 24
  और बाद के versions कई lines वाले command को एक line पर रखते हैं, उसकी lines उलटे क्रम में और उनके बीच CR के
  साथ; Juntei उन्हें उसी क्रम में दिखाता है जिसमें वे टाइप की गई थीं।
- **ksh93**: byte 0x81 से शुरू होने वाली `.sh_history` ksh93 की binary history है: commands NUL पर समाप्त होते
  हैं, command-number और cancel marks के बीच। इस byte के बिना वाली `.sh_history` bash की history के रूप में
  पढ़ी जाती है।

`-f` के साथ, जिस file का नाम इनमें से कोई नहीं है, उसे उसकी सामग्री से पढ़ा जाता है: zsh की extended lines,
bash के time stamps, fish के items, libedit की पहली line या ksh93 का पहला byte। अन्य text हर line पर एक
command के रूप में पढ़ा जाता है, और `Problems` बताता है कि format पहचाना नहीं गया।

क्षति run को नहीं रोकती। Invalid UTF-8 U+FFFD बन जाता है, 1 MiB से लंबा command काट दिया जाता है और 256 MiB
से बड़ी file उसी आकार तक पढ़ी जाती है, हर बार `Problems` में एक note के साथ। बिना entries वाली file (खाली, या
केवल header वाली) report करके छोड़ दी जाती है।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `Time` | Shell ने command कब दर्ज किया (UTC): bash का time stamp, zsh का start time या fish का `when` (उसका आख़िरी run)। जब file में entry का कोई समय न हो, तो खाली। |
| `DurationSeconds` | Command कितनी देर चला, zsh की extended history से। |
| `FirstRunTime` | fish का `added_when`: command पहली बार कब चला, जो fish के दोहराए गए runs को एक item में मिलाने पर भी बना रहता है (UTC)। |
| `Shell` | `bash`, `sh` (bash की text `.sh_history`), `ksh`, `zsh`, `fish`, `python` या `node`। जब `-f` से पढ़ी गई file का format पहचाना न जा सके, तो खाली। |
| `Command` | Command वैसा, जैसा program उसे वापस पढ़ता है, कई lines वाले command के line feeds के साथ। बिना command वाले time stamp के लिए खाली। |
| `EntryNumber` | Entry की संख्या, जैसे program उसे गिनता है, सबसे पुरानी entry के लिए 1 से। उन rows के लिए खाली, जिन्हें program नहीं गिनता: बिना command वाला bash time stamp, fish द्वारा अनदेखी की गई lines, cancelled या बीच में कटा ksh93 command। |
| `LineNumber` | File में entry की पहली line। ksh93 की binary file के लिए खाली। |
| `Offset` | Entry की पहली line का, या ksh93 command का, byte offset। |
| `User` | उपयोगकर्ता, profile folder (`Users\<name>`, system profile के लिए `SYSTEM`) या WSL home folder (`home\<name>`, `root`) से। |
| `UserSource` | `ProfilePath` (एक Windows profile folder) या `HomePath` (किसी WSL distribution में एक Linux home folder)। |
| `Profile` | वह Windows profile folder, जिसमें file या WSL distribution है। |
| `Distribution` | WSL distribution: package का नाम (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), `AppData\Local\wsl` या किसी अन्य `WSL` folder के नीचे का folder, या पहली WSL release के लिए `lxss`। |
| `Paths` | वे paths, जो fish ने command के साथ सहेजे। CSV में `; ` से अलग किए गए। |
| `SourceFile` | पढ़ी गई file, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `Problems` | जो कुछ भी वैसा नहीं है, जैसा program लिखता है: असामान्य time stamp, ऐसी line जिसे program अनदेखा करता है, cancelled या कटा हुआ command, file के अंत में line feed के बिना line, invalid text, सामग्री से पहचाना गया format। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: `DurationSeconds`, `EntryNumber`, `LineNumber` और `Offset` संख्याएँ हैं,
`Paths` और `Problems` सूचियाँ हैं, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ShellHistory/ShellHistory.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। `-Z` समयों को अपने offset पर दिखाता है। `super-timeline` समय वाली हर entry
से एक event बनाता है, `<shell> command (history)` (जैसे `bash command (history)`), जिसमें command path के रूप
में होता है, और हर `FirstRunTime` से `<shell> command first run (history)`। बिना command वाला bash time stamp
एक `Shell history time stamp without a command` event बनता है। बिना समय वाली entries कोई event नहीं बनातीं।

## जाँच की रणनीति { #investigation-strategy }

1. हर profile, service और system profiles और हर WSL distribution से histories एकत्र करें, और WSL 2 disks से
   उन्हें बाहर copy करें।
2. Downloads (`curl`, `wget`), remote access (`ssh`, `scp`), archives, credential files, history settings में
   बदलाव और हटाई गई files खोजें।
3. बिना समय वाले commands को समय वाले commands, file के modification time और अन्य आर्टिफ़ैक्ट के बीच रखें।
4. Windows पर चलाए गए programs के लिए [PowerShell इतिहास](powershell-history.md), process creation events,
   [Prefetch](prefetch.md) और [Amcache](amcache.md) से, और commands द्वारा बनाई गई files से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण सार्वजनिक files और उनके लिए लिखी गई files का उपयोग करते हैं:

- plaso के bash, zsh और fish samples, plaso की अपनी अपेक्षित values से जाँचे गए।
- Linux पर GNU bash 5.3 (time stamps के साथ और बिना, और POSIX mode में), zsh 5.9 (`EXTENDED_HISTORY` के साथ
  और बिना), fish 4.9, ksh 93u+m 1.0.10, Python 3.14 (नया REPL और GNU readline), libedit 3.1 और Node.js 22 और
  24 द्वारा लिखी गई histories; हर history को लिखने वाले program ने ही वापस पढ़ा, और उसे वही commands और समय
  मिले जो Juntei देता है।
- Tests के लिए लिखी गई files: हर format में क्षतिग्रस्त और असामान्य files।

## अधिक जानकारी { #further-details }

- [PowerShell इतिहास](powershell-history.md): PowerShell का PSReadLine इतिहास
- [GNU Bash manual: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh manual: History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish documentation: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python documentation: interactive interpreter का इतिहास](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js documentation: REPL persistent history](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: WSL file system](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso bash history parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
