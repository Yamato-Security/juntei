# CryptnetUrlCache { #cryptneturlcache }

## ما الذي تسجله ذاكرة التخزين المؤقت { #what-the-cache-records }

تحتفظ CryptoAPI على القرص بذاكرة تخزين مؤقت لما تنزّله عبر عناوين URL: قوائم إبطال الشهادات (CRL)،
واستجابات OCSP، وشهادات الجهات المُصدِرة، وقوائم الثقة بالشهادات (certificate trust lists) الخاصة بـ
Windows Update. ولكل حساب ذاكرة تخزين مؤقت خاصة به. ويستخدم `certutil -urlcache` ذاكرة التخزين المؤقت
نفسها، لذا فإن الملف الذي نزّله مهاجم باستخدام `certutil -urlcache -f <URL> <file>` يبقى فيها تحت عنوان
URL الذي جاء منه، إلى جانب نسخته في المسار الذي حُفظ فيه.

يتكون كل إدخال من ملفين يحملان الاسم نفسه:

- **`MetaData\<name>`**: ترويسة بحجم 116 بايت، يليها عنوان URL ووسم ETag الخاص بالخادم بترميز UTF-16LE.
  وتحتوي الترويسة على وقت آخر مزامنة، وحجم المحتوى، وثلاث بنى توثقها Microsoft في `wincrypt.h`:
  `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (نوع الكائن، وحالة الجلب المسبق، ووقتا this-update
  وnext-update لقائمة CRL أو استجابة OCSP)،
  و`CRYPTNET_URL_CACHE_FLUSH_INFO` (متى يجوز حذف الإدخال)،
  و`CRYPTNET_URL_CACHE_RESPONSE_INFO` (وقت Last-Modified في HTTP، وmax-age، وETag).
- **`Content\<name>`**: البايتات المنزّلة، دون أي تغيير.

الاسم هو تجزئة MD5 لعنوان URL بترميز UTF-16LE، بأحرف كبيرة. ويسبق اسمَ استجابة OCSP تجزئةٌ ثانية:
`<hash>_<MD5 of the URL>`.

<span class="evidence-strength">أفضل استنتاج:</span> نزّلت عمليةٌ تعمل بحساب ذاكرة التخزين المؤقت عنوانَ
URL هذا، أو تحققت من أن نسختها المخزنة مؤقتًا لا تزال حديثة، في وقت آخر مزامنة. وملف Content هو ما أعاده
الخادم. ولا تسجل ذاكرة التخزين المؤقت البرنامج الذي أرسل الطلب.

## الموقع والجمع { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

المسار `Packages` هو ذاكرة التخزين المؤقت لحاوية تطبيقات (app container)، لتطبيق من Microsoft Store أو
تطبيق مضمّن في Windows. اجمع المجلدين الفرعيين لكل ذاكرة تخزين مؤقت. فملفات MetaData وحدها تعطي عناوين
URL والأوقات، لكنها لا تعطي المحتوى المنزّل. ويعثر إدخال المجلد و`auto-parse` على كل مجلد
`CryptnetUrlCache`، ويُقرأ المجلد المنسوخ باسم آخر إذا احتوى على مجلد فرعي `MetaData`
أو `Content`. ويجمع Kumade افتراضيًا ذاكرة التخزين المؤقت في `AppData\LocalLow` لكل ملف تعريف،
بما في ذلك ذاكرة SYSTEM وذاكرات حسابات الخدمات.

## تحذيرات للمحلل { #analyst-cautions }

- **معظم الإدخالات فحوص شهادات يجريها Windows بنفسه.** تظهر قوائم CRL واستجابات OCSP وشهادات الجهات
  المُصدِرة وملفات CAB لقوائم الثقة من `ctldl.windowsupdate.com` على كل كمبيوتر. ابدأ بالتنزيلات التي
  ليس محتواها بيانات شهادات. ويسردها الملخص: كل شيء عدا المحتوى بصيغة ASN.1 ‏(DER) أو PEM أو المحتوى
  الفارغ، وعدا ملفات CAB من أنواع كائنات قوائم الثقة.
- **لا يُحتفظ إلا بآخر مزامنة.** يؤدي تنزيل عنوان URL نفسه مرة أخرى إلى استبدال الإدخال، لذا فإن وقت آخر
  مزامنة هو آخر تنزيل أو إعادة تحقق، لا أولهما. وسلسلة الاستعلام (query string) المختلفة تعني عنوان URL
  مختلفًا وإدخالًا مختلفًا.
- **الحساب حساب ذاكرة التخزين المؤقت، وليس دليلًا على فعل مستخدم.** يكتب `certutil` الذي يشغّله مستخدم
  في ذاكرة ذلك المستخدم. وإذا شُغّل بحساب SYSTEM، من خدمة أو مهمة مجدولة مثلًا، فإنه يكتب في
  `systemprofile`. وتكتب الخدمات التي تعمل بحساب LocalService أو NetworkService في ذاكرة حسابها. ويضع Juntei
  الحساب في `Profile` وحزمة حاوية التطبيقات في `Package`.
- **يمكن حذف الإدخالات.** يحذف `certutil -urlcache <URL> delete` إدخالًا واحدًا، ويحذف
  `certutil -urlcache * delete` جميع الإدخالات. ويكتب Windows ملف Content لكل إدخال، حتى الفارغ منها،
  لذا فإن ملف MetaData الذي لا يرافقه ملف Content يعني أن المحتوى أُزيل لاحقًا (يدويًا، أو بواسطة برنامج
  مكافحة فيروسات وضعه في الحجر). ويحتفظ Juntei بهذه الإدخالات ويذكر ذلك في `Problems`. كما يُبلَّغ عن
  ملف Content الذي لا يرافقه ملف MetaData، مع تجزئاته.
- **أوقات الخادم تصف ملف الخادم.** تأتي `LastModified` وETag و`ThisUpdate`
  و`NextUpdate` و`PublishTime` من الخادم أو من الكائن المنزّل. ويمكنها أن تربط بين نسخ الحمولة نفسها
  المستضافة في أماكن أخرى، لكنها ليست نشاطًا على الكمبيوتر.
- **الأوقات بتوقيت UTC.** جميع الأوقات من نوع FILETIME بتوقيت UTC.
- **الاسم الذي ليس تجزئة MD5 لعنوان URL الخاص به** يعني أن الملفات أُعيدت تسميتها أو وضعها هناك شيء آخر
  غير CryptoAPI. ويكون `NameMatchesURL` ‏`false`، ويذكر `Problems` ذلك.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: عدد ذاكرات التخزين المؤقت والإدخالات حسب الحساب، وأنواع
الكائنات وأنواع المحتوى، والتنزيلات التي ليست بيانات شهادات، والإدخالات التي فُقد ملف Content الخاص بها.
أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل إدخال، ذاكرةً تلو الأخرى بترتيب المسار ثم حسب اسم الملف. ومع `-f`، يُقرأ ملف Content
من المجلد `Content` المجاور لمجلد MetaData. ولا يوقف التلف التشغيل: فملف MetaData الأقصر من أن يتسع
لترويسته، أو عنوان URL أو ETag يمتد إلى ما بعد نهاية الملف، أو ترويسة ذات بنية أخرى، يُحتفظ منه بكل ما أمكن
قراءته، ويذكر `Problems` ما كان خاطئًا.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `LastSyncTime` | آخر مرة نزّل فيها Windows عنوان URL أو تحقق من نسخته المخزنة مؤقتًا (بتوقيت UTC، بتنسيق RFC 3339). فارغ لملف Content لا يرافقه ملف MetaData. |
| `URL` | عنوان URL كما طُلب، مع سلسلة الاستعلام. |
| `Host` | اسم المضيف أو عنوانه في عنوان URL. |
| `Profile` | حساب ذاكرة التخزين المؤقت: المجلد ضمن `Users` أو `ServiceProfiles`، أو `SYSTEM` أو `SYSTEM (SysWOW64)`. فارغ عندما لا يدل المسار على حساب. |
| `Package` | حزمة حاوية التطبيقات، لذاكرة تخزين مؤقت ضمن `Packages\<package>\AC`. |
| `ObjectType` | `None` (تنزيل عادي، كالتنزيل باستخدام `certutil -urlcache`)، أو `Blob`، أو `CRL`، أو `OCSP`، أو `AutoRootCab` أو `DisallowedCertCab` أو `PinRulesCab` (قوائم الثقة الخاصة بـ Windows Update)، أو `Unknown (n)`. |
| `ContentKind` | ما تدل عليه البايتات الأولى من ملف Content: `PE`، `ELF`، `CAB`، `ZIP`، `7z`، `RAR`، `GZIP`، `OLE`، `PDF`، `PEM`، `ASN.1` (بنية DER واحدة بحجم الملف)، `Text`، `Data` أو `Empty`. فارغ عند عدم وجود ملف Content. |
| `ContentSize` | حجم المحتوى الذي يذكره ملف MetaData، أو حجم ملف Content عند عدم وجود ملف MetaData. |
| `MD5`، `SHA1`، `SHA256` | تجزئات ملف Content. |
| `ETag` | وسم ETag الخاص بالخادم كما أُرسل، مع علامتي الاقتباس. |
| `LastModified` | ترويسة `Last-Modified` الخاصة بالخادم (UTC). |
| `MaxAge` | قيمة `Cache-Control: max-age` الخاصة بالخادم، بالثواني. |
| `ResponseType` | `HTTP`، أو `None` عندما لم تُحفظ تفاصيل استجابة HTTP. |
| `ResponseFlags` | `Validated` عندما تم التحقق من النسخة المخزنة مؤقتًا مقابل الخادم، وأي علامة أخرى بالنظام الست عشري. |
| `ThisUpdate`، `NextUpdate` | وقتا this-update وnext-update لقائمة CRL أو استجابة OCSP أو قائمة ثقة (UTC). |
| `PublishTime` | وقت نشر قائمة الثقة (UTC). |
| `PreFetchStatus` | التحديث الذي يجريه Windows في الخلفية لقائمة CRL أو استجابة OCSP أو قائمة ثقة: `Pending`، أو `OCSP offline` (الخطأ 4304)، أو `Unchanged` (الخطأ 4350)، أو `Invalid content` (الخطأ 13)، أو `Error n`. فارغ للتنزيل العادي. |
| `ExpireTime` | متى يجوز لـ Windows حذف الإدخال (UTC). |
| `FlushExemptSeconds` | `Default` (قيمة سجل Windows ‏`CryptnetDefaultFlushExemptSeconds`، وهي 28 يومًا ما لم تُغيَّر)، أو `Disabled` (لا يُحذف أبدًا)، أو عدد من الثواني. |
| `ProxyID` | جزء من تجزئة MD5 التي يحسبها Windows من الترويسات `Via` وETag و`Last-Modified` في الاستجابة، بالنظام الست عشري. فارغ عندما يكون صفرًا. |
| `NameMatchesURL` | ما إذا كان اسم الملف (بعد أي `<hash>_`) هو تجزئة MD5 لعنوان URL. |
| `SourceFile` | ملف MetaData، نسبةً إلى مجلد الإدخال. |
| `ContentFile` | ملف Content، نسبةً إلى مجلد الإدخال. |
| `Problems` | ملف مفقود أو تالف، أو حجم أو اسم غير متطابق، أو نص ليس UTF-16 صالحًا. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: `ContentSize` و`MaxAge` رقمان، و`NameMatchesURL` قيمة منطقية
(Boolean)، و`Problems` قائمة، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `NetworkActivity/CryptnetUrlCache.csv` (أو `.json`/`.jsonl`)
ويضيفها إلى الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل إدخال في وقت
`LastSyncTime` الخاص به، هو `CryptnetUrlCache download or revalidation`، مع عنوان URL بوصفه المسار
وحساب ذاكرة التخزين المؤقت بوصفه المستخدم. وتبقى أوقات الخادم في التفاصيل.

## استراتيجية التحقيق { #investigation-strategy }

1. اقرأ قائمة الملخص بالتنزيلات التي ليست بيانات شهادات: الملفات التنفيذية، والبرامج النصية،
   والأرشيفات، والمستندات التي جُلبت عبر عنوان URL.
2. ابحث عن التنزيلات العادية (`ObjectType` ‏`None`) من عناوين IP أو مضيفين غير مألوفين، وعن الإدخالات
   في ذاكرات التخزين المؤقت الخاصة بـ SYSTEM وحسابات الخدمات.
3. ابحث عن التجزئات في مصادر معلومات التهديدات (threat intelligence) وعلى القرص: فقد تكون النسخة المحفوظة
   قد أُعيدت تسميتها أو حُذفت بينما لا تزال ذاكرة التخزين المؤقت تحتفظ بها.
4. قارن أوقات آخر مزامنة بأحداث إنشاء العمليات (Security 4688 أو Sysmon 1) الخاصة بـ
   `certutil.exe` وبـ Prefetch، وافحص الإدخالات التي فُقد ملف Content الخاص بها.

## الإصدارات المختبرة { #tested-versions }

لا توجد مجموعة بيانات عامة تحتوي على ملفات CryptnetUrlCache، لذا تستخدم الاختبارات ذاكرات تخزين مؤقت
اصطناعية مكتوبة بالبنية التي يستخدمها Windows: ذاكرات المستخدم وحاوية التطبيقات وSYSTEM وNetworkService،
وتنزيلات على طريقة `certutil`، وقوائم CRL، واستجابات OCSP، وملفات CAB لقوائم الثقة، وإدخال بلا ملف Content،
وملف Content بلا ملف MetaData، وملفات MetaData تالفة. ويقرأ CryptnetURLCacheParser الخاص بـ AbdulRhman Alfaifi
منها عناوين URL والأوقات والأحجام ووسوم ETag وتجزئات MD5 نفسها. كما جرى التحقق من البنية مقابل ذاكرات
تخزين مؤقت حقيقية غير عامة.

## مزيد من التفاصيل { #further-details }

- [الشبكات](networks.md): ملفات تعريف الشبكات وواجهاتها
- [Prefetch](prefetch.md): متى شُغّل `certutil.exe`
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
