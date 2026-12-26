# ဝဘ် ဝင်ရောက်မှု မှတ်တမ်းများ { #web-access-logs }

## Log များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-logs-record }

Apache httpd၊ Nginx နှင့် Apache Tomcat တို့သည် request တစ်ခုလျှင် စာကြောင်းတစ်ကြောင်းကို ၎င်းတို့၏ access log
များတွင် ရေးသည်။ Windows ပေါ်တွင် ၎င်းတို့ကို XAMPP သို့မဟုတ် WampServer ဖြင့်၊ Apache Lounge နှင့် nginx.org build
များမှ သို့မဟုတ် Tomcat ကို ထည့်သွင်းထားသော Java application များ၏ အစိတ်အပိုင်းအဖြစ် install လုပ်ကြသည်။
installation အများစုသည် default format များကို မပြောင်းဘဲ ထားကြပြီး ၎င်းတို့အားလုံးသည် Common Log Format ၏
ပုံစံကွဲများ ဖြစ်သည်-

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (Apache နှင့် Tomcat တွင် `common`)- client ၏ လိပ်စာ၊ ident (အမြဲနီးပါး `-`)၊ HTTP authentication
  user၊ server ၏ UTC offset ပါသော အချိန်၊ request line၊ status နှင့် response body ၏ အရွယ်အစား။
- **Combined** (server သုံးခုလုံးတွင် `combined`)- အထက်ပါအတိုင်းပင် ဖြစ်ပြီး ၎င်းနောက်တွင် quote ထဲရှိ `Referer`
  နှင့် `User-Agent` header များ ပါသည်။
- **Virtual host**- Apache ၏ `vhost_common` နှင့် Debian ၏ `vhost_combined` သည် site အမည် သို့မဟုတ် `name:port` ကို
  စာကြောင်းရှေ့တွင် ထည့်သည်။
- **အပို field များ**- custom format တစ်ခုက ဤ field များ၏ နောက်တွင် ထည့်သမျှ။ ဥပမာ request ကြာချိန်၊ mod_logio ၏
  byte အရေအတွက်များနှင့် Nginx ၏ Windows `nginx.conf` ရှိ `main` format က ထည့်သော forwarded လိပ်စာ
  (`"$http_x_forwarded_for"`) တို့ ဖြစ်သည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> မှတ်တမ်းတင်ထားသော လိပ်စာရှိ client တစ်ခုသည်
မှတ်တမ်းတင်ထားသော အချိန်တွင် မှတ်တမ်းတင်ထားသော request line ကို server ထံ ပို့ခဲ့ပြီး server က မှတ်တမ်းတင်ထားသော
status နှင့် အရွယ်အစားဖြင့် တုံ့ပြန်ခဲ့သည်။ log သည် request body ကို မပြသလို application က request ကို မည်သို့
ကိုင်တွယ်ခဲ့သည်ကိုလည်း မပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Administrator များသည် log များကို အခြား drive သို့ မကြာခဏ ရွှေ့ကြသည် သို့မဟုတ် site အမည်ဖြင့် အမည်ပေးကြသောကြောင့်
Juntei သည် access log များကို ၎င်းတို့၏ အကြောင်းအရာဖြင့် သိရှိသည်။ Directory input နှင့် `auto-parse` သည် အမည်က
log နှင့် တူသော ဖိုင်တိုင်း၏ ပထမ 16 KiB ကို ဖတ်သည်- `.log` ဖိုင်နှင့် ၎င်း၏ rotate လုပ်ထားသော မိတ္တူများ
(`access.log.1`၊ `access.log.2.gz`) သို့မဟုတ် အမည်တွင် `access` ပါပြီး extension မရှိသော၊ `.txt` extension ရှိသော
သို့မဟုတ် rotation နံပါတ် သို့မဟုတ် ရက်စွဲ ပါသော ဖိုင် (`access_log`၊ `ssl_access_log-20261226`၊
`localhost_access_log.2026-12-26.txt`)။ ပထမ စာကြောင်း 16 ကြောင်းထဲမှ အနည်းဆုံး တစ်ကြောင်းသည် access log စာကြောင်း
ဖြစ်ပြီး ထက်ဝက်ထက် မနည်းသော စာကြောင်းများသည် access log စာကြောင်းများ ဖြစ်မှသာ ဖိုင်ကို ဖတ်သောကြောင့် error log
များ၊ IIS log များနှင့် အခြား `.log` ဖိုင်များကို မထိပါ။ gzip ဖြင့် ချုံ့ထားသော မိတ္တူများကိုလည်း ထိုနည်းအတိုင်း ဖတ်သည်။
အခြားအမည်ရှိသော log အတွက် `-f` ကို သုံးပါ။

Server ကို ဖိုင်အမည် (`nginx_access.log`၊ `tomcat_access.log`၊ Tomcat ၏ `<prefix>_access_log.<date>.txt`) မှ
သို့မဟုတ် ဖိုင်၏ အထက်ရှိ ဖိုင်တွဲလေးခုထဲမှ server အမည်ပါသော အနီးဆုံးဖိုင်တွဲ (`xampp\apache`၊ `Apache24`၊
`nginx-1.30.6`၊ `Tomcat 10.1`၊ `apache-tomcat-10.1.63`၊ `wamp64`၊ `/var/log/nginx`၊ `/var/log/httpd`) မှ ယူသည်။
အခြားဖိုင်တွဲထဲရှိ အခြားအမည်ဖြင့် log ကိုလည်း ဖတ်သော်လည်း ၎င်း၏ `Server` သည် ဗလာ ဖြစ်နေမည်။

rotate လုပ်ထားသော မိတ္တူများနှင့် ချုံ့ထားသော မိတ္တူများ အပါအဝင် `logs` ဖိုင်တွဲတစ်ခုလုံးကို စုဆောင်းပါ။ Disk-image
staging သည် server ဖိုင်တွဲများမှ အမည်တွင် `access` ပါသော ဖိုင်များကို ကူးယူပြီး အထက်ပါ အမည်များထဲမှ တစ်ခုခုရှိကာ
အစပိုင်းသည် access log ဖြစ်သော အခြားဖိုင်မှန်သမျှကိုလည်း ကူးယူသည်။

Juntei သည် `access.log-20261226.gz` ကဲ့သို့ ရက်စွဲပါသော လှည့်ပြောင်းသိမ်းဆည်းထားသည့် log များကိုလည်း စစ်ဆေးသည်။ ပထမ request က နမူနာထက် ရှည်ပါက အစပိုင်းကို ဦးစွာစစ်ပြီး ခွဲခြမ်းဖတ်ချိန်တွင် record အပြည့်အစုံကို စစ်ဆေးသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **Client လိပ်စာသည် connection ၏ လိပ်စာ ဖြစ်သည်။** server ကို forwarded လိပ်စာ မှတ်တမ်းတင်ရန် သတ်မှတ်မထားလျှင်
  (mod_remoteip၊ Nginx ၏ realip module သို့မဟုတ် Tomcat ၏ `RemoteIpValve`) reverse proxy သို့မဟုတ် load balancer
  နောက်ရှိ server တွင် ၎င်းသည် proxy ၏ လိပ်စာ ဖြစ်သည်။ forwarded လိပ်စာသည် မည်သည့် client မဆို ပို့နိုင်သော header မှ
  လာသည်။
- **အချိန်များသည် request အချိန်များ ဖြစ်ပြီး ရေးသည့်အချိန်များ မဟုတ်ပါ။** Apache နှင့် Tomcat သည် request
  ရောက်လာသည့် အချိန်ကို မှတ်တမ်းတင်ပြီး Nginx သည် ၎င်း ပြီးဆုံးသည့် အချိန်ကို မှတ်တမ်းတင်သည်။ စာကြောင်းတစ်ကြောင်းစီကို
  request ပြီးဆုံးသည့်အခါ ရေးသောကြောင့် နှေးသော request တစ်ခုသည် ပိုစောသော အချိန်ဖြင့် နောက်ပိုင်း request များ၏
  နောက်တွင် ပေါ်လာနိုင်သည်။ ဖြစ်စဉ်အစီအစဉ်ကို တည်ဆောက်သည့်အခါ စာကြောင်းအလိုက် မဟုတ်ဘဲ `Timestamp` အလိုက် စီပါ။
- **User အမည်သည် client ပို့ခဲ့သည့်အရာ ဖြစ်သည်။** `User` သည် HTTP authentication user ဖြစ်သည်။ `401` status
  ပါလျှင် ၎င်းသည် client က စမ်းကြည့်ခဲ့သော အမည် ဖြစ်ပြီး အတည်ပြုထားသော account မဟုတ်ပါ။
- **Log တွင် request body များ မပါပါ။** web shell သို့ ပို့သော POST သည် ၎င်း၏ path နှင့် query ကိုသာ ပြသည်။
  web shell ဖိုင်များကို ကိုယ်တိုင် ရှာဖွေပြီး server ၏ account က ဖန်တီးခဲ့သော process များကိုလည်း ရှာပါ။
- **Status နှင့် အရွယ်အစားသည် response ကို ဖော်ပြသည်။** `404` သို့မဟုတ် `400` သည် တိုက်ခိုက်မှုက စာမျက်နှာတစ်ခုသို့
  မရောက်ခဲ့ကြောင်း ဆိုလိုပြီး ဘာမျှ မဖြစ်ခဲ့ကြောင်း မဆိုလိုပါ။ `BytesSent` သည် `common` နှင့် `combined` တွင် body
  ၏ အရွယ်အစား ဖြစ်ပြီး (body မရှိလျှင် `-`) format က `%O` ကို မှတ်တမ်းတင်လျှင် header များ ပါဝင်သော အရွယ်အစား
  ဖြစ်သည်။
- **Escape များကို decode လုပ်သည်။** server များသည် quote များ၊ backslash များနှင့် ပုံနှိပ်နိုင်သော ASCII မဟုတ်သော
  byte များကို escape များအဖြစ် ရေးသည်- Apache က `\"`၊ `\\` နှင့် `\xhh`၊ Nginx က `\xHH` (quote အတွက် `\x22`)၊
  Tomcat က `\"`၊ `\\` နှင့် `\uXXXX`။ Juntei သည် ၎င်းတို့ကို decode လုပ်သည်- UTF-8 ဖြစ်စေသော escape byte များသည်
  စာလုံးများ ဖြစ်လာပြီး control character များနှင့် UTF-8 မဟုတ်သော byte များကို `\xhh` အဖြစ် ရေးသည်။ ထို့ကြောင့်
  value တစ်ခုထဲရှိ `\x41` သည် client ပို့ခဲ့သော စာသား ဖြစ်နိုင်သလို decode လုပ်ထားသော byte လည်း ဖြစ်နိုင်သည်။ `Raw`
  သည် စာကြောင်းကို မှတ်တမ်းတင်ထားသည့်အတိုင်း ထိန်းထားသည်။
- **Binary request line များသည် HTTP မဟုတ်ပါ။** `\x16\x03\x01...` ကဲ့သို့ request line သည် ရိုးရိုး HTTP port သို့
  ပို့သော TLS handshake ဖြစ်သည်- scanner တစ်ခု သို့မဟုတ် မှားယွင်းစွာ configure လုပ်ထားသော client တစ်ခု။
- **Server အမည်သည် ဖိုင်နှင့် ဖိုင်တွဲ အမည်များမှ လာသည်။** ၎င်းက မည်သည့် server သီးသန့် Sigma rule များ
  အကျုံးဝင်မည်ကို ဆုံးဖြတ်သည်။ အမည်ပြောင်းထားသော သို့မဟုတ် ရွှေ့ထားသော log များအတွက် `Server` ကို စစ်ဆေးပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei သည် `WebAccessLogs-Requests` ကို၊ `--sigma` သို့မဟုတ် `--sigma-rules` ပါလျှင် `WebAccessLogs-SigmaAlerts` ကိုပါ
output directory သို့ ရေးသည်။ မူလအားဖြင့် CSV ဖြစ်ပြီး `-t` ဖြင့် JSON သို့မဟုတ် JSONL အဖြစ် ရေးနိုင်သည်။ ရှိပြီးသား
table များကို အစားထိုးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။
အနှစ်ချုပ်သည် server အလိုက် log များ၊ request များ၊ access log စာကြောင်း မဟုတ်သော စာကြောင်းများနှင့် scan လုပ်လျှင်
rule များနှင့် ၎င်းတို့၏ ကိုက်ညီမှုများကို ရေတွက်သည်။

စာကြောင်းတစ်ကြောင်းစီသည် row တစ်ခု ဖြစ်လာသည်- ဖိုင်များကို path အစီအစဉ်အတိုင်း၊ ဖိုင်တစ်ခုစီထဲရှိ စာကြောင်းများကို
အစီအစဉ်အတိုင်း။ စာကြောင်းတစ်ကြောင်းတည်းဖြင့် စာကြောင်းများ virtual host ဖြင့် စ၊ မစ မသိနိုင်သည့်အခါ (ဥပမာ site နှင့်
client နှစ်ခုလုံးသည် host အမည်များ ဖြစ်နေသည့်အခါ) ဖိုင်၏ ပထမ စာကြောင်း 64 ကြောင်းက ဆုံးဖြတ်သည်။ access log
စာကြောင်း မဟုတ်သော စာကြောင်းသည် ဗလာ အချိန်၊ `Raw` နှင့် `Problems` ထဲရှိ အကြောင်းရင်းတို့ဖြင့် ၎င်း၏ row ကို
ထိန်းထားသည်။ ပြဿနာတစ်ခုနှင့်အတူ ဖတ်ရသော စာကြောင်းများ (ဥပမာ server က escape မလုပ်ခဲ့သော quote များပါသည့်
request သို့မဟုတ် ပိတ်သည့် quote မပါသော user agent) သည် ဖတ်ရသမျှကို ထိန်းထားပြီး ဘာမှားသည်ကို ဖော်ပြသည်။ 1 MiB
ထက်ရှည်သော စာကြောင်းများကို ဖော်ပြပြီး မဖတ်ပါ။ ပျက်စီးနေသော gzip ဖိုင်မှ ပျက်စီးမှုမတိုင်မီ စာကြောင်းများကို
ထိန်းထားပြီး run သည် error ဖြင့် ပြီးဆုံးသည်။

## Sigma rule များ { #sigma-rules }

`--sigma` သည် request တစ်ခုစီကို IIS သီးသန့် မဟုတ်သော ပါဝင်ပြီးသား
[webserver rule များ](https://github.com/Yamato-Security/iis-sigma-rules) ဖြင့် scan လုပ်သည်- `service` မပါသော
rule များ သို့မဟုတ် service သည် `apache`၊ `nginx` သို့မဟုတ် `tomcat` ဖြစ်ပြီး ထို server ၏ log ကို scan လုပ်သည့်အခါ
ထို rule များ။ ပါဝင်ပြီးသား rule 21 ခု အကျုံးဝင်သည် (detection 20 ခုနှင့် correlation တစ်ခု)- SigmaHQ ၏ ယေဘုယျ
webserver rule များ (SQL injection၊ cross-site scripting၊ template injection၊ path traversal၊ Java နှင့် JNDI payload
များ၊ web shell နှင့် ReGeorg string များ၊ Windows path များ၊ source code နှင့် short-name enumeration၊ recon tool
user agent များနှင့် F5 iControl endpoint) နှင့် community ၏ NemesIIS နှင့် IIS2Bleed path rule များ။ Yamato
Security ၏ IIS path traversal၊ forced browsing နှင့် password guessing rule များကဲ့သို့ IIS service အတွက် rule များကို
ချန်ထားသည်။ rule သုံးခုသည် access log များတွင် မရှိသော `sc-win32-status` ကို ဖတ်သောကြောင့် ဤနေရာတွင် ဘယ်တော့မှ
မကိုက်ညီပါ။ ၎င်းတို့ထဲမှ တစ်ခုပေါ်တွင် တည်ဆောက်ထားသော IIS2Bleed correlation သည်လည်း ဘယ်တော့မှ alert မထုတ်ပါ။

request တစ်ခုစီကို rule များ အသုံးပြုသော IIS W3C field အမည်များဖြင့် စစ်ဆေးသည်- `c-ip`၊ `cs-username`၊
`cs-method`၊ `cs-uri-stem`၊ `cs-uri-query`၊ `cs-version`၊ `sc-status` နှင့် `sc-bytes`။ virtual host ပါသော
စာကြောင်းများသည် `s-sitename` နှင့် `s-port` ကို ထပ်ထည့်ပြီး combined စာကြောင်းများသည် `cs(Referer)` နှင့်
`cs(User-Agent)` ကို ထပ်ထည့်သည်။ မှတ်တမ်းတင်ထားသော `-` သည် null value ဖြစ်ပြီး format တွင် မပါသော field သည်
missing ဖြစ်သည်။ `parse-file iis` ၏ decode လုပ်ထားသော URI view များကိုလည်း ထည့်သောကြောင့် log နှစ်မျိုးစလုံးတွင်
တူညီသော request အတွက် rule များသည် တူညီသော value များကို မြင်ရသည်။ `--sigma-rules` သည် သင်၏ ကိုယ်ပိုင် rule များနှင့်
correlation များကို ထည့်သည်- အခြား server အတွက် rule များကို အသုံးမပြုဘဲ IIS အတွက်သာ ဖြစ်သော rule များသည် error
ဖြစ်သည်။ correlation များသည် request များကို ကွန်ပျူတာ၊ server၊ virtual host နှင့် port အလိုက်၊ virtual host
မရှိလျှင် log ဖိုင်တွဲအလိုက် အုပ်စုဖွဲ့သည်။

`--rule-notices` သည် `parse-file iis` တွင်ကဲ့သို့ ပါဝင်ပြီးသား rule များ၏ credit များနှင့် license စာသားများကို print
လုပ်သည်။

`auto-parse` တွင် parser နှစ်ခုစလုံးက စိတ်ကြိုက် rule လမ်းကြောင်းကို မျှသုံးသည်။ စိတ်ကြိုက် rule များသည် အခြား server အမျိုးအစားနှင့်သာ သက်ဆိုင်လျှင်လည်း ဤ parser က ပါလာသော rule များကို ဆက်သုံးသည်။

## ထုတ်ယူမှု field များ { #output-fields }

`WebAccessLogs-Requests`:

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Comp` | `--computer` ဖြင့် ပေးထားသော ကွန်ပျူတာအမည် (`auto-parse` က သတ်မှတ်သည်)။ |
| `Timestamp` | UTC သို့ ပြောင်းထားသော မှတ်တမ်းတင်ချိန် (RFC 3339)။ access log စာကြောင်း မဟုတ်သော စာကြောင်းအတွက် ဗလာ။ |
| `TimeZoneOffset` | မှတ်တမ်းတင်ထားသည့်အတိုင်း server ၏ UTC offset၊ ဥပမာ `+09:00`။ |
| `SourceFile`, `SourceLine` | input directory မှ relative path ဖြင့် log နှင့် ၎င်းထဲရှိ စာကြောင်းနံပါတ် (decompress လုပ်ပြီးနောက်)။ |
| `Server` | ဖိုင် သို့မဟုတ် ဖိုင်တွဲ အမည်မှ ယူထားသော `Apache`၊ `Nginx` သို့မဟုတ် `Tomcat`။ အမည်များက မဖော်ပြလျှင် ဗလာ။ |
| `Site` | port မပါသော virtual host။ |
| `ClientIP` | မှတ်တမ်းတင်ထားသည့်အတိုင်း client ၏ လိပ်စာ သို့မဟုတ် host အမည်။ |
| `Method`, `URIStem`, `URIQuery` | request line ၏ method၊ ၎င်း၏ path နှင့် query (ပထမ `?` ၏ နောက်)၊ URL encoding ကို မှတ်တမ်းတင်ထားသည့်အတိုင်း ထားသည်။ request line ကို ခွဲ၍ မရလျှင် ဗလာ။ |
| `Status` | HTTP status။ |
| `ServerPort` | စာကြောင်းရှေ့ရှိ `name:port` မှ port။ |
| `BytesSent` | မှတ်တမ်းတင်ထားသော အရွယ်အစား။ `-` အတွက် ဗလာ။ |
| `User`, `Ident` | HTTP authentication user နှင့် ident field။ |
| `UserAgent`, `Referer` | combined စာကြောင်း၏ header များ။ |
| `HTTPVersion` | protocol၊ ဥပမာ `HTTP/1.1`။ HTTP/0.9 request အတွက် ဗလာ။ |
| `RequestLine` | decode လုပ်ထားသော request line တစ်ခုလုံး။ |
| `LogFormat` | `common`၊ `combined`၊ `vhost_common` သို့မဟုတ် `vhost_combined`။ |
| `ExtraFields` | common သို့မဟုတ် combined field များ၏ နောက်ရှိ field များ၊ decode လုပ်ပြီး quote များကို ဖယ်ထားသည်။ |
| `Problems` | စာကြောင်းတစ်ကြောင်းသည် access log စာကြောင်း မဖြစ်ရသည့် အကြောင်းရင်း သို့မဟုတ် ဖတ်ခဲ့သော စာကြောင်းတွင် မှားယွင်းနေသည့်အရာ။ မဖျောက်ပါနှင့်။ |
| `Raw` | မှတ်တမ်းတင်ထားသည့်အတိုင်း စာကြောင်း။ |

`WebAccessLogs-SigmaAlerts` တွင် rule ကိုက်ညီမှု တစ်ခုလျှင် row တစ်ခု ပါသည်- request ၏ `Comp`၊ `Timestamp`၊
`TimeZoneOffset`၊ `SourceFile`၊ `SourceLine`၊ `Server`၊ `Site`၊ `ClientIP`၊ `Method`၊ `URIStem`၊ `URIQuery` နှင့်
`Status`၊ ထို့နောက် `RuleTitle`၊ `RuleID`၊ `Level`၊ `RuleAuthor` နှင့် `RuleSource`။

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `SourceLine` သည် နံပါတ် ဖြစ်ပြီး `ExtraFields` နှင့်
`Problems` သည် စာရင်းများ ဖြစ်ကာ ဗလာ value များသည် `null` ဖြစ်သည်။ field များတွင် မည်သည့် စာသားမဆို ပါနိုင်သောကြောင့်
CSV တွင် `Problems` ကို `; ` ဖြင့် ဆက်ပြီး `ExtraFields` ကို JSON စာရင်းအဖြစ် ရေးသည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် table များကို `NetworkActivity/WebAccessLogs-Requests.csv` နှင့်
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော
`-j` timeline ထဲသို့ ထည့်သည်။ ၎င်း၏ `--sigma` နှင့် `--sigma-rules` option များသည် IIS log များအပြင် ဤ log များကိုလည်း
scan လုပ်သည်။ `super-timeline` သည် Sigma ကိုက်ညီမှု တစ်ခုစီကို rule ခေါင်းစဉ်ကို timestamp အမျိုးအစားအဖြစ်ထား၍
၎င်း၏ request အချိန်တွင် ထည့်သည်။ အသုံးများသော server တစ်ခုသည် request သန်းပေါင်းများစွာကို မှတ်တမ်းတင်သောကြောင့်
request များကိုယ်တိုင်ကို `--include-web-requests` ပါမှသာ `Apache HTTP request`၊ `Nginx HTTP request` သို့မဟုတ်
`Tomcat HTTP request` အဖြစ် ထည့်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `--sigma` ဖြင့် run ပြီး alert များမှ စတင်ပါ- ၎င်းတို့ကို `ClientIP` နှင့် rule အလိုက် အုပ်စုဖွဲ့ပြီး ပထမ alert ၏
   ဝန်းကျင်ရှိ ထိုလိပ်စာများမှ request တိုင်းကို ဖတ်ပါ။
2. upload ဖိုင်တွဲများရှိ script ဖိုင်များနှင့် မရင်းနှီးသော စာမျက်နှာများသို့ အောင်မြင်သော request များ (`200`) ကို
   ရှာပြီး path တစ်ခုတည်းကို အကြိမ်တိုင်း မတူညီသော query ဖြင့် ထပ်ခါထပ်ခါ တောင်းဆိုထားခြင်းကိုလည်း ရှာပါ- ၎င်းတို့သည်
   အသုံးပြုနေသော web shell ၏ လက္ခဏာများ ဖြစ်သည်။
3. `Problems` နှင့် HTTP မဟုတ်သော request line များကို filter လုပ်ပါ- scanner များနှင့် exploit များသည် server က
   မဖတ်နိုင်သော စာကြောင်းများကို မကြာခဏ ပို့တတ်သည်။
4. အချိန်များကို web root ထဲရှိ ဖိုင်များ ဖန်တီးမှု (`$MFT` နှင့် USN Journal) နှင့် server ၏ account က စတင်ခဲ့သော
   process များနှင့် နှိုင်းယှဉ်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် ဤစမ်းသပ်မှုများအတွက် Apache httpd 2.4.71၊ Nginx 1.30.6 နှင့် Apache Tomcat 10.1.63 တို့ default
format တိုင်း၊ Apache ၏ `vhost_common`၊ Debian ၏ `vhost_combined` နှင့် အပို field များပါသော format များဖြင့် ရေးခဲ့သော
log များ၊ plaso ၏ အများသုံး Apache စမ်းသပ် log၊ DFIR Artifact Museum မှ အများသုံး Nginx log တစ်ခုနှင့် ရှားပါးသော
ပုံစံကွဲများ၊ ပျက်စီးနေသော စာကြောင်းများ၊ rotate လုပ်ထားသော မိတ္တူများ၊ ချုံ့ထားသော မိတ္တူများနှင့် access log မဟုတ်သော
ဖိုင်များ ပါသော synthetic log များကို အသုံးပြုသည်။ သီးခြားလွတ်လပ်သော Python ဖတ်ရှုမှုတစ်ခုနှင့် plaso ၏ မျှော်လင့်ထားသော
value များသည် Juntei နှင့် ကိုက်ညီပြီး IIS W3C log အဖြစ် ရေးထားသော တူညီသည့် request များသည်
`parse-file iis --sigma` တွင် တူညီသော alert များကို ပေးသည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [IIS W3C နှင့် HTTPERR လော့ဂ်များ](../commands/execution.md#parse-file-iis)- IIS အတွက် တူညီသော request column
  များနှင့် rule များ
- [စူပါအချိန်လိုင်း](../commands/super-timeline.md)- `--include-web-requests` ဖြင့် request များကို ထည့်ခြင်း
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) နှင့်
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
