# بيانات الاعتماد والمفاتيح في DPAPI { #dpapi-credentials-and-keys }

## ما الذي تحميه DPAPI { #what-dpapi-protects }

واجهة برمجة حماية البيانات (Data Protection API، ‏DPAPI) هي الطريقة التي يحفظ بها Windows وبرامج كثيرة
الأسرار على القرص: كلمات المرور المحفوظة في إدارة بيانات الاعتماد وفي الخزنة، ومفاتيح Wi-Fi، وكلمات مرور
المهام المجدولة، والمفتاح الذي يشفّر به متصفح Chromium كلمات المرور وملفات تعريف الارتباط المحفوظة. وكل سرّ
هو "كتلة" DPAPI ‏(blob) مشفّرة بمفتاح رئيسي، وكل مفتاح رئيسي مخزَّن مشفّرًا بشيء لا يملكه إلا صاحبه: كلمة
مرور المستخدم، أو سرّ LSA المسمى `DPAPI_SYSTEM` بالنسبة إلى أسرار الكمبيوتر نفسه.

يقرأ `juntei parse-dpapi` هذه الملفات معًا، لأن الكتلة لا تعني الكثير دون المفتاح الرئيسي الذي تشير إليه:

- **دون أي مفتاح**، يُبلغ عمّا هو مخزَّن بنص واضح: إصدار كل مفتاح رئيسي وخوارزمياته وعدد تكراراته وأقسامه،
  وهل هو المفتاح المفضّل (مع تاريخ انتهاء صلاحيته)، وخوارزميات كل إدخال في CREDHIST، ومخطط كل بيانات اعتماد
  في الخزنة واسمها المألوف ووقت آخر كتابة لها، واسم الشبكة وإعدادات الأمان لكل ملف تعريف Wi-Fi، ونوع مفتاح
  كل متصفح، ولكل عنصر محمي: أي مفتاح رئيسي يحتاج إليه ولمن يعود هذا المفتاح.
- **مع كلمة مرور أو تجزئة NT أو مفتاح النسخ الاحتياطي للمجال أو مفتاح رئيسي أو `DPAPI_SYSTEM`**، يفتح
  المفاتيح الرئيسية، ويتتبع سلسلة CREDHIST وصولًا إلى المفاتيح التي أُنشئت في ظل كلمات مرور أقدم، ويقرأ
  العناصر المحمية: الهدف واسم المستخدم والنوع ونوع الحفظ ووقت آخر كتابة لكل بيانات اعتماد، والهدف واسم
  المستخدم لكل بيانات اعتماد في الخزنة.
- **الأسرار نفسها** (كلمات المرور، ومفاتيح Wi-Fi، ومفاتيح المتصفحات، والمفاتيح الرئيسية) لا تُكتب إلا مع
  `--reveal`. وفي غير ذلك لا يعرض الإخراج إلا طول كل سرّ. راجع [الأسرار و`--reveal`](#reveal).

<span class="evidence-strength">أفضل استنتاج:</span> حفظ هذا الحساب بيانات اعتماد لهذا الهدف باسم المستخدم
هذا، وكُتبت آخر مرة في هذا الوقت؛ أو خزّن الكمبيوتر مفتاحًا لشبكة Wi-Fi هذه. وتُظهر بيانات الاعتماد المحفوظة
أن أحدًا حفظها في ملف التعريف ذاك، لا أنها استُخدمت، ولا متى استُخدمت.

## الملفات وما يثبته كل منها { #files-and-what-each-proves }

| السجل | الملف | ما الذي يثبته |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | كانت للحساب مفاتيح DPAPI، وأيّ مفتاح كان المفضّل وحتى متى. وتكشف خوارزميات المفتاح جيل Windows الذي أنشأه (SHA-512 وAES-256 منذ Windows 7؛ وقبل ذلك HMAC بخوارزمية SHA-1 و3DES). ويدل القسم `DomainKey` على حساب مجال؛ وتاريخ انتهاء الصلاحية في `Preferred` مطروحًا منه 90 يومًا هو الوقت التقريبي لإنشاء المفتاح الحالي. |
| `MasterKey` | `Preferred` | أيّ مفتاح رئيسي هو الحالي، ومتى سينشئ Windows مفتاحًا جديدًا. ويُذكر تاريخ انتهاء صلاحيته في صف ذلك المفتاح. ومع `-f`، يُقرأ المفتاح الذي يشير إليه من المجلد نفسه. |
| `CredHist` | `Protect\CREDHIST` | غُيّرت كلمة مرور الحساب: إدخال واحد لكل كلمة مرور سابقة. وعند فتح كل إدخال، يعطي تجزئات كلمة المرور السابقة تلك، وهي تفتح المفاتيح الرئيسية التي لا تزال مشفّرة بها. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | إدخال في إدارة بيانات الاعتماد: بيانات اعتماد محفوظة لسطح المكتب البعيد ومشاركات الشبكة وغيرها من بيانات اعتماد Windows ‏(`cmdkey`، و"تذكر بيانات الاعتماد الخاصة بي")، وفي ملف تعريف SYSTEM، كلمات مرور المهام المجدولة المضبوطة للعمل بحساب آخر. ودون مفاتيح لا يُقرأ منه إلا مفتاحه الرئيسي ووصفه. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | الخزنة (`Web Credentials` أو `Windows Credentials`) والمفتاح الرئيسي الذي يفتح مفتاحيها. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | إدخال في الخزنة: كلمات مرور الويب في Internet Explorer وEdge القديم، وكلمات المرور التي حفظتها التطبيقات عبر `PasswordVault` في Windows. ومخططه واسمه المألوف ووقت آخر كتابة له مخزّنة بنص واضح؛ أما الهدف واسم المستخدم والسرّ فتحتاج إلى مفتاحي الخزنة. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | عرف الكمبيوتر هذه الشبكة اللاسلكية: اسمها ومصادقتها وتشفيرها. ومفتاحها محمي بمفتاح الجهاز الخاص بـ SYSTEM. |
| `BrowserKey` | `User Data\Local State` | كان لهذا المستخدم ملف تعريف في متصفح Chromium ‏(Chrome وEdge وBrave وOpera وVivaldi وغيرها)، ومعه المفتاح الذي يشفّر به المتصفح كلمات المرور وملفات تعريف الارتباط المحفوظة (`encrypted_key`، ومنذ Chrome 127 المفتاح المرتبط بالتطبيق `app_bound_encrypted_key`). |

لا يقرأ `parse-dpapi` إلا مفاتيح المتصفحات. فهو لا يفك تشفير `Login Data` ولا `Cookies`؛ وتقرأ صفحة
[متصفحات الويب](browser.md) حقولهما غير المشفّرة.

## الموقع والجمع { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

اجمع مجلد `Protect` الخاص بالمستخدم كاملًا مع بيانات الاعتماد والخزائن: فلا يمكن فتح الكتلة دون مفتاحها
الرئيسي، والمفتاح الرئيسي الذي أُنشئ في ظل كلمة مرور أقدم يحتاج إلى `CREDHIST`. ومجلدات `Protect` مخفية،
ولا يقرأ مفاتيح الجهاز إلا SYSTEM. ويعثر إدخال المجلد على هذه الملفات بحسب المكان الذي يحفظها فيه Windows،
على أي عمق، لذا يمكن تمرير مجلدات مجموعة البيانات المجمّعة أو الصورة المركّبة كما هي. ويُقرأ `DPAPI_SYSTEM`
من خلية `SYSTEM` وخلية `SECURITY` في المجلد نفسه، أو من خلية `SYSTEM` الوحيدة وخلية `SECURITY` الوحيدة
اللتين عُثر عليهما، مع إعادة تشغيل سجلات معاملاتهما. ويقرأ `-f` ملفًا واحدًا بأي اسم، ويتعرّف عليه من اسمه
أو محتواه، ويضيف `--master-keys <DIR>` مجلدًا من المفاتيح الرئيسية جُمع في مكان آخر.

## مواد المفاتيح { #key-material }

ما الذي يفتحه كل مفتاح:

| مادة المفتاح | ما الذي تفتحه |
|---|---|
| `--password [USER=]PASSWORD` | المفاتيح الرئيسية لذلك المستخدم. وتحميها الحسابات المحلية بتجزئة SHA-1 لكلمة المرور؛ وحسابات المجال بتجزئة NT، ومنذ Windows 10 الإصدار 1607 بمفتاح PBKDF2 مشتق منها. ويجرب Juntei الأشكال الثلاثة كلها. |
| `--ntlm-hash [USER=]HASH` | المفاتيح الرئيسية لحساب مجال، بشكلَي تجزئة NT كليهما. ولا يفتح مفاتيح حساب محلي، فهي تحتاج إلى كلمة المرور نفسها. |
| `--pvk FILE` | المفاتيح الرئيسية لجميع مستخدمي المجال، أيًّا كانت كلمات مرورهم، عبر القسم `DomainKey` في المفتاح الرئيسي. والملف هو مفتاح النسخ الاحتياطي لـ DPAPI في المجال، في صورة ملف `.pvk` غير مشفّر (مفتاح RSA خاص)، وهو التنسيق الذي تصدّره به الأدوات الشائعة. |
| `--dpapi-system HEX` | مفتاحا الجهاز والمستخدم الخاصان بـ SYSTEM، ومفاتيح LOCAL SERVICE وNETWORK SERVICE: مفاتيح Wi-Fi، وبيانات اعتماد SYSTEM (كلمات مرور المهام المجدولة)، وطبقة SYSTEM في مفاتيح المتصفحات المرتبطة بالتطبيق. ولا يُجرَّب إلا على المفاتيح الرئيسية الموجودة في مجلد `Protect` الخاص بـ SYSTEM ‏(`Windows\System32\Microsoft\Protect\S-1-5-18` ومجلده `User`) وفي ملفي تعريف LOCAL SERVICE وNETWORK SERVICE، خارج أي مجلد `Users` في مجموعة البيانات، وعلى مفتاح رئيسي مُعطى عبر `-f` يكون SID الخاص به غير معروف أو تابعًا لخدمة. حدّد مفتاح الجهاز أولًا ثم مفتاح المستخدم (40 بايت معًا بالنظام الست عشري؛ ويُتجاهل `0x` و`:` والمسافات، ويُقبل أيضًا السرّ ذو الـ 44 بايت مع إصداره). ودون هذا الخيار، تُقرأ القيمة من خليتي `SYSTEM` و`SECURITY` اللتين يعثر عليهما `-d`: القيمة الحالية والقديمة. |
| `--master-key GUID:HEX` | العناصر المحمية بذلك المفتاح الرئيسي، ويُعطى بوصفه المفتاح ذا الـ 64 بايت أو تجزئة SHA-1 الخاصة به ذات الـ 20 بايت، من صورة ذاكرة مثلًا. ويُتحقق من كل عنصر مقابل توقيع المفتاح، لذا يعطي المفتاح الخاطئ `Wrong password or key`. ويذكر صف المفتاح الرئيسي نفسه `GivenKey` ولا يكرر المفتاح. |
| `CREDHIST` (يعثر عليه `-d`) | عند فتحه بكلمة المرور الحالية أو تجزئتها، يعطي أحدث إدخالاته تجزئات كلمة المرور السابقة، وهذه تفتح الإدخال التالي، وهكذا. ثم تُفتح أيضًا المفاتيح الرئيسية التي لا تزال مشفّرة بأي من كلمات المرور تلك (`KeySource` بالقيمة `CredHist`). |

تُربط كلمة المرور أو التجزئة بمستخدم عبر `USER=`، حيث `USER` اسم مجلد ملف تعريف، مثل
`--password analyst=...`، أو SID، مثل `--ntlm-hash S-1-5-21-...-1105=...`. وتُجرَّب القيمة التي لا تتضمن
`USER=` لكل مستخدم. ولا يمكن أن تحتوي أسماء مستخدمي Windows على `=`، لذا ينهي أول `=` اسم المستخدم؛ ولتجربة
كلمة مرور تحتوي على `=` لكل مستخدم، مرّرها بالصيغة `*=PASSWORD`. ويمكن تكرار كل خيار. ولا يُجرَّب المفتاح
الرئيسي الموجود خارج مجلد `Protect\<SID>` إلا بالقيم المعطاة لـ SID، لأن الـ SID جزء من المفتاح.

ينشئ Windows مفتاحًا رئيسيًا جديدًا كل 90 يومًا ويحتفظ بالمفاتيح القديمة، لذا تظل الكتل القديمة قابلة للفتح.
وعندما يغيّر المستخدم كلمة مروره، يعيد Windows تشفير المفاتيح الرئيسية الموجودة بكلمة المرور الجديدة ويضيف
كلمة المرور القديمة إلى CREDHIST. أما ملف المفتاح الرئيسي الذي يعود إلى ما قبل التغيير، مثل ملف في نسخة
الظل أو في مجموعة بيانات جُمعت سابقًا، فلا يزال مشفّرًا بكلمة المرور القديمة، ويفتحه CREDHIST. وعندما يعيد
مسؤول تعيين كلمة مرور، لا تُضاف كلمة المرور القديمة إلى CREDHIST، لأن Windows لا يعرفها: فالمفاتيح المشفّرة
بها لا تُفتح إلا بكلمة المرور القديمة نفسها أو بمفتاح النسخ الاحتياطي للمجال.

## الأسرار و`--reveal` { #reveal }

اختر مع `-o` مجلدًا مقيّد الوصول خارج شجرة الأدلة. يرفض Juntei الروابط الرمزية كوجهة لملف التقرير. عند استخدام `-C`، لا يستبدل التقرير السابق إلا بعد كتابة الملف الجديد بنجاح. في Linux وmacOS يقتصر الوصول افتراضيًا على المالك. في Windows تحقّق من أذونات المجلد. عند إعادة توجيه المخرجات القياسية، يتحكم مفسّر الأوامر في إنشاء الملف.

دون `--reveal`، يحتوي الإخراج على الأعمدة نفسها، لكن `Secret` و`SecretFormat` يكونان فارغين، ويعطي
`SecretLength` طول السرّ بالبايت. ولا تُكتب أي تجزئة أو قيمة أخرى مشتقة من سرّ. ومع `--reveal`، يطبع
Juntei على stderr تحذيرًا من سطر واحد بأن الإخراج يحتوي على كلمات مرور ومفاتيح مفكوكة التشفير، ويحتوي
`Secret` على:

- سرّ بيانات الاعتماد أو بيانات اعتماد الخزنة، نصًّا إذا كان نصًّا صالحًا لا يحتوي على أحرف تحكم، وإلا
  فبالنظام الست عشري (`Hex`). وتُقرأ كلمات مرور المجال (`CredentialType` بالقيمة `Domain password` أو
  `Domain visible password`) وبيانات اعتماد الخزنة بترميز UTF-16LE ‏(`SecretFormat` بالقيمة `UTF-16LE`). أما
  بيانات الاعتماد الأخرى فتحتوي على ما كتبه البرنامج الذي حفظها: UTF-16LE من أدوات Windows نفسها، وغالبًا
  UTF-8 من غيرها، مثل مساعدات بيانات الاعتماد في Git. ويعرضها Juntei بترميز UTF-8 إذا كانت نصًّا صالحًا بهذا
  الترميز، وإلا فبترميز UTF-16LE. وبعض البايتات تُقرأ نصًّا بالطريقتين (فالنص `東山` بترميز UTF-16LE هو النص
  `qgq\` بترميز UTF-8)، وعندئذٍ يذكر `Problems` أن السرّ يُقرأ أيضًا نصًّا بترميز UTF-16LE؛
- مفتاح Wi-Fi كما هو مكتوب في ملف التعريف (عبارة المرور نصًّا، والمفتاح الخام بالنظام الست عشري)؛
- بالنظام الست عشري: المفاتيح الرئيسية (64 بايت)، ومفتاحا سياسة الخزنة أحدهما تلو الآخر، ومفاتيح المتصفحات
  (32 بايت)، وتجزئة SHA-1 ثم تجزئة NT لكلمة المرور السابقة من إدخال CREDHIST ‏(36 بايت).

لا تُكتب كلمات المرور والتجزئات والمفاتيح المعطاة في سطر الأوامر أبدًا في الإخراج ولا في السجل ولا في
`Problems` ولا في رسائل الخطأ. وإذا كانت قيمة خيار مشوّهة، تذكر الرسالة اسم الخيار لا القيمة. ومع ذلك قد
تبقى هذه القيم في سجل أوامر الصدفة وفي سجلات العمليات على كمبيوتر التحليل. احفظ الإخراج الذي كُشفت فيه
الأسرار بالعناية نفسها التي تحفظ بها الأدلة التي استُخرج منها. ولا يكشف `auto-parse` الأسرار أبدًا ولا
يقبل كلمات مرور.

## الاستخدام القانوني والأخلاقي { #legal-and-ethical-use }

قد يتطلب فك تشفير بيانات الاعتماد سلطة قانونية، مثل أمر قضائي أو موافقة المالك أو سياسة مؤسستك، حتى لو
كانت الأدلة في حوزتك. لا تستخدم إلا كلمات المرور والتجزئات والمفاتيح المصرّح لك باستخدامها، ولا تفتح إلا
ما يحتاج إليه التحقيق، وتعامل مع ما تكشفه بوصفه دليلًا. ولا تستخدم بيانات اعتماد مستعادة لتسجيل الدخول إلى
نظام أو خدمة ما لم يكن ذلك مصرّحًا به صراحةً.

## تحذيرات للمحلل { #analyst-cautions }

- **لا تأتي الأوقات إلا من محتوى الملفات.** لا تحتوي المفاتيح الرئيسية ولا إدخالات CREDHIST على أي وقت،
  ووقت آخر كتابة لملف إدارة بيانات الاعتماد موجود داخل الجزء المشفّر، فلا يظهر إلا عند فتح الملف. أما وقت
  آخر كتابة لبيانات اعتماد الخزنة فمخزَّن بنص واضح. ولا تُستخدم أوقات نظام الملفات أبدًا.
- **بيانات الاعتماد ليست تسجيل دخول.** تثبت بيانات الاعتماد المحفوظة أن ملف التعريف حفظها. وقبل القول إنها
  استُخدمت، افحص أحداث تسجيل الدخول وسجلات RDP وSMB على الجانبين.
- **لـ `Wrong password or key` أسباب عدة:** كلمة مرور خاطئة، أو كلمة مرور حساب آخر، أو تجزئة NT أُعطيت
  لحساب محلي، أو مفتاح أُنشئ في ظل كلمة مرور أقدم دون CREDHIST الخاص به، أو مفتاح رئيسي من كمبيوتر آخر.
  ويعني `Master key missing` أن العنصر يشير إلى مفتاح رئيسي لم يُعثر عليه: اجمع مجلد `Protect` الخاص
  بالمالك أو مرّره عبر `--master-keys`.
- **المستخدم** يُحدَّد من مجلد ملف التعريف ومن مجلد `Protect\<SID>` في ملف التعريف نفسه ‏(`UserSource`).
  والعنصر الذي عُثر على مفتاحه الرئيسي يأخذ مالك ذلك المفتاح (`Master key`) عندما لا يحدد ملف التعريف مالكًا
  أو يحدد مالكًا آخر: مثل مفاتيح Wi-Fi التي تفتحها مفاتيح SYSTEM، أو العناصر الموجودة في مجلد ملف تعريف يحتوي
  على مفاتيح لمعرّفَي SID اثنين. ويذكر إدخال CREDHIST الـ SID الذي ينتمي إليه.
- **مفاتيح المتصفحات المرتبطة بالتطبيق.** يشفّر Chrome 127 والإصدارات الأحدث المفتاح في ثلاث طبقات: خطوة من
  خدمة رفع الامتيازات في Chrome تُميَّز بعلامة، ثم مفتاح DPAPI الخاص بالمستخدم، ثم مفتاح المستخدم الخاص بـ
  SYSTEM. ويفتحها Juntei بالترتيب المعاكس. تُفتح العلامتان `1` (AES-256-GCM) و`2` (ChaCha20-Poly1305)؛ أما
  العلامة `3` فتشفّر المفتاح بمفتاح من مخزن مفاتيح CNG في Windows، وهو ما لا يقرؤه Juntei، فيُبلَّغ عنه بالقيمة
  `Not supported` مع العلامة في `Flags`. ويُقرأ المفتاح المخزَّن دون خطوة العلامة (32 بايت) كما هو.
- **التلف** يُبلَّغ عنه ولا يوقف التشغيل: يحتفظ الملف المقطوع أو التالف بما أمكن قراءته، ويذكر `Problems` ما
  الخلل. ويوقف إدخال CREDHIST التالف السلسلة عنده، فلا يمكن الوصول إلى كلمات المرور الأقدم. ولا تُجرَّب المفاتيح الرئيسية ولا إدخالات CREDHIST التي يزيد عدد
  تكرارات PBKDF2 فيها على 100,000 (يكتب Windows 10 و11 العدد 8,000)، ويتوقف التشغيل عن تجربة المفاتيح بعد
  100,000,000 تكرار PBKDF2 (نحو دقيقة)، كي لا تتمكن ملفات مدسوسة من تعطيله: ويُبلَّغ عن الحالتين بالقيمة
  `Not tried`. وإذا بلغ التشغيل هذا الحد، فأعطِ كل كلمة مرور أو تجزئة لمستخدمها فقط (`USER=`) أو حلّل عددًا
  أقل من الملفات.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

دون `-o` أو `-t`، لا يُعرض إلا ملخص: الملفات التي عُثر عليها، والمفاتيح الرئيسية، وعدد قيم `DPAPI_SYSTEM`
التي أعطتها الخلايا، والسجلات من كل نوع مع عدد ما فُك تشفيره منها. ومع `-t csv` أو `-t json` أو `-t jsonl`
ودون `-o`، تذهب السجلات إلى stdout. أضف `-C` للكتابة فوق إخراج موجود. وعندما لا يُعثر على أي ملف، يطبع
Juntei الرسالة `No DPAPI files (...) were found in <DIR>`. والملفات التي يزيد حجمها على 16 MiB ‏(64 MiB
لـ `Local State`) يُبلَّغ عنها ولا تُقرأ.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `RecordType` | `MasterKey`، أو `CredHist`، أو `Credential`، أو `VaultPolicy`، أو `VaultCredential`، أو `WifiProfile`، أو `BrowserKey`. |
| `Decrypted` | `Yes` عند فتح الجزء المحمي (أو عندما يكون مفتاح Wi-Fi بنص واضح)، وإلا `No`. |
| `KeySource` | ما الذي فتحه: `Password`، أو `NTLMHash`، أو `CredHist` (كلمة مرور سابقة من CREDHIST)، أو `DomainBackupKey`، أو `DPAPISystem`، أو `GivenKey`، أو `Unprotected` (مفتاح Wi-Fi بنص واضح). ويسرد مفتاح المتصفح المرتبط بالتطبيق مصدر كل طبقة. |
| `Reason` | سبب عدم فتحه: `No key given`، أو `Wrong password or key`، أو `Master key missing`، أو `Master key damaged`، أو `Vault policy missing`، أو `Damaged`، أو `Not supported`، أو `Not tried`، أو `No secret stored`. |
| `MasterKeyGUID` | معرّف GUID للمفتاح الرئيسي، أو المفتاح الرئيسي الذي يحتاج إليه العنصر (اثنان للمفتاح المرتبط بالتطبيق: مفتاح SYSTEM، ثم مفتاح المستخدم). |
| `User`، `UserSID`، `UserSource` | المالك، ومصدر هذه المعلومة: `Profile folder`، أو `Protect folder`، أو `System profile`، أو `Master key`، أو `CREDHIST entry`. |
| `LastWritten` | وقت آخر كتابة لبيانات الاعتماد (بعد فتحها) أو لبيانات اعتماد الخزنة، بتوقيت UTC. |
| `PreferredExpiryTime`، `Preferred` | للمفتاح الرئيسي: تاريخ انتهاء الصلاحية الذي يعطيه له ملف `Preferred` ‏(UTC)، وهل يشير إليه ذلك الملف. |
| `Version`، `Flags` | إصدار المفتاح الرئيسي أو إدخال CREDHIST وعلامات المفتاح الرئيسي؛ وعلامات بيانات الاعتماد؛ وعلامة المفتاح المرتبط بالتطبيق. |
| `HashAlgorithm`، `CipherAlgorithm`، `Rounds` | كيف يُحمى المفتاح الرئيسي أو إدخال CREDHIST، مثل `SHA-512` و`AES-256` و`8000`. |
| `Sections` | أقسام ملف المفتاح الرئيسي: `MasterKey` و`BackupKey` و`CredHist` و`DomainKey`. |
| `CredHistGUID`، `DomainKeyGUID` | إدخال CREDHIST الذي يرتبط به المفتاح الرئيسي أو الإدخال، ومعرّف GUID لمفتاح النسخ الاحتياطي للمجال. |
| `Description` | وصف الكتلة، مثل `Local Credential Data` أو `Enterprise Credential Data` أو `Google Chrome`. |
| `Name` | اسم الخزنة، أو الاسم المألوف لبيانات اعتماد الخزنة، أو اسم ملف تعريف Wi-Fi. |
| `Target`، `TargetAlias`، `Identity` | الغرض من بيانات الاعتماد (مثل `Domain:target=TERMSRV/rdp.example.test` أو `LegacyGeneric:target=...`)، واسمها المستعار، واسم المستخدم المحفوظ معها. ولبيانات اعتماد الخزنة: المورد واسم المستخدم. |
| `CredentialType`، `Persist` | `Generic`، أو `Domain password`، أو `Domain certificate`، أو `Domain visible password`، وغيرها؛ و`Session`، أو `Local machine`، أو `Enterprise` (تتنقل مع ملف التعريف). |
| `Comment`، `CredentialAttributes` | تعليق بيانات الاعتماد وأسماء سماتها. ولا تُكتب قيم السمات، لأنها قد تحتوي على أسرار. |
| `Schema` | اسم مخطط بيانات اعتماد الخزنة من ملف `.vsch` الخاص بها أو من المخططات المعروفة في Windows، وإلا فمعرّف GUID الخاص به. |
| `SSID`، `Authentication`، `Encryption`، `KeyType` | اسم شبكة Wi-Fi وإعدادات أمانها، ونوع المفتاح (`passPhrase` أو `networkKey`)؛ ولمفتاح المتصفح: `encrypted_key` أو `app_bound_encrypted_key`. |
| `Browser`، `ProfilePath` | المتصفح، مستنتجًا من مسار `Local State`، ومجلد `User Data` الخاص به. |
| `Secret`، `SecretLength`، `SecretFormat` | راجع [الأسرار و`--reveal`](#reveal). |
| `SourceFile` | الملف، نسبةً إلى مجلد الإدخال. |
| `Problems` | ملف مقطوع أو تالف، أو كتلة لا يطابق توقيعها مفتاحها الرئيسي، أو بنية غير معروفة، وملاحظات مشابهة. لا تتجاهلها. |

يحتفظ JSON وJSONL بالحقول نفسها: الأرقام تبقى أرقامًا، و`Problems` قائمة، والقيم الفارغة `null`.

## التحليل التلقائي { #automatic-parsing }

يشغّل `auto-parse` الأمر `parse-dpapi -d` على كل كمبيوتر مجمّع، ويحفظ السجلات بوصفها `Accounts/DPAPI.csv`
(أو `.json`/`.jsonl`)، مع `DPAPI-logs.txt`. ولا يمرّر أي كلمة مرور ولا يكشف الأسرار أبدًا: تحتوي السجلات على
البيانات الوصفية المذكورة أعلاه وما يفتحه `DPAPI_SYSTEM` الخاص بالكمبيوتر نفسه (ملفات تعريف Wi-Fi، وبيانات
اعتماد SYSTEM، ومفاتيح الجهاز)، مع أطوال الأسرار فقط. ولفتح الباقي، شغّل `parse-dpapi` بنفسك مع مواد
المفاتيح. وتُجهّز صور VHDX وE01 ملفات DPAPI ومخططات الخزائن وخليتي `SYSTEM` و`SECURITY` مؤقتًا.

## سلوك الجدول الزمني { #timeline-behavior }

ينشئ `super-timeline` ثلاثة أنواع من الأحداث، مع المستخدم والمفتاح الرئيسي ومصدر المفتاح، وهدف بيانات الاعتماد واسم
المستخدم ونوعها وتعليقها في التفاصيل. ولا يحتوي أي حدث على سرّ، حتى من إخراج أُنشئ مع `--reveal`.

| الحدث | المصدر | المسار |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` لبيانات اعتماد مفتوحة | الهدف، وإلا الملف |
| `Vault credential last written` | `LastWritten` | الهدف، وإلا الملف |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | معرّف GUID للمفتاح الرئيسي |

انتهاء الصلاحية موعد نهائي، لا شيء حدث فعلًا، لكنه يؤرّخ المفتاح الحالي: فقد ضبطه Windows على 90 يومًا بعد
إنشاء المفتاح، لذا يُظهر أن DPAPI كانت مستخدمة في ملف التعريف ذاك قبل انتهاء الصلاحية بنحو 90 يومًا.

## استراتيجية التحقيق { #investigation-strategy }

1. شغّل `parse-dpapi` دون مفاتيح أولًا، أو اقرأ `Accounts/DPAPI.csv`: فهو يُظهر أي ملفات التعريف تحتوي على
   بيانات اعتماد وخزائن، وأي شبكات Wi-Fi عرفها الكمبيوتر، وما الذي تفتحه مفاتيح الكمبيوتر نفسه، دون المساس
   بأي سرّ.
2. اقرأ بيانات اعتماد SYSTEM المفتوحة: الأهداف `Domain:batch=TaskScheduler:Task:{GUID}` هي مهام مجدولة مخزّنة
   بكلمة مرور، ويُظهر اسم المستخدم الحساب الذي تعمل به. وقارنها مع [ملفات المهام المجدولة](scheduled-tasks.md)
   و[TaskCache](taskcache.md).
3. إذا توفر التصريح ومواد المفاتيح، فافتح بيانات اعتماد المستخدمين. الأهداف `TERMSRV/<host>` هي عمليات تسجيل
   دخول محفوظة لسطح المكتب البعيد، و`Domain:target=<host>` مشاركات شبكة وعمليات تسجيل دخول أخرى إلى Windows:
   قارنها مع [الوصول عن بُعد (جهة المستخدم)](remote-access.md) و[ذاكرة التخزين المؤقت لصور RDP النقطية](rdp-cache.md)
   وأحداث تسجيل الدخول على أجهزة الكمبيوتر البعيدة.
4. استخدم `LastWritten` وتاريخ انتهاء صلاحية المفتاح المفضّل لتحديد موضع حفظ بيانات الاعتماد في الجدول
   الزمني، واستخدم إدخالات CREDHIST لعدّ مرات تغيير كلمة المرور.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات مجموعة بيانات اصطناعية يكتبها مولّد Juntei نفسه (`test_files/dpapi/`): حساب محلي بثلاث
كلمات مرور، ومفتاح رئيسي بأسلوب Vista يستخدم HMAC-SHA-1 و3DES، وسلسلة CREDHIST، وثمانية ملفات لإدارة بيانات
الاعتماد، وخزنة فيها بيانات اعتماد ويب وبيانات اعتماد تطبيق، ومفاتيح Chrome وEdge وBrave وChromium بعلامات
الارتباط بالتطبيق 1 و2 و3، وحسابا مجال مع مفتاح النسخ الاحتياطي للمجال، وخليتا SYSTEM وSECURITY تحتويان على
`DPAPI_SYSTEM`، ومفاتيح الجهاز ومفاتيح مستخدم SYSTEM، وبيانات اعتماد مهمة مجدولة، وملفات تعريف Wi-Fi، و16
ملفًا تالفًا. وتغطي ملفات كتبها Windows 11 الإصدار 26H2 ‏(البنية 26300) لحساب محلي مؤقت تغييرًا حقيقيًا
لكلمة المرور: مفاتيح رئيسية قبل التغيير وبعده، وCREDHIST، وست بيانات اعتماد، وخزنة فيها بيانات اعتماد اثنتان،
ومفاتيح Edge 159 وBrave 1.101 ‏(Chromium 159). وتفتح الوحدة `dpapi` في Impacket و`secretsdump` كل سرّ من
هذه الأسرار بالنتيجة نفسها؛ راجع [التحقق من المحللات](../resources/validation.md#dpapi). ولم يكتب Edge وBrave
على كمبيوتر المختبر مفاتيح مرتبطة بالتطبيق، لذا اختُبرت خطوات العلامات على محتويات أُعدّت للاختبارات: في
الملفات الاصطناعية، وعلى كمبيوتر المختبر داخل طبقتي DPAPI كتبهما Windows. ولم يتوفر أي مفتاح كتبه Chrome
نفسه.

## مزيد من التفاصيل { #further-details }

- [أسرار LSA](lsa-secrets.md): هل يحتفظ الكمبيوتر بـ `DPAPI_SYSTEM` ومتى ضُبط
- [حسابات SAM المحلية](sam.md) و[حسابات Active Directory](ntds.md): الحسابات التي تقف وراء معرّفات SID
- [متصفحات الويب](browser.md): سجل المتصفحات وتنزيلاتها وملفات تعريف الارتباط فيها
- [الشبكات](networks.md): متى اتصل الكمبيوتر بشبكة Wi-Fi
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: استكشاف أخطاء Data Protection API وإصلاحها](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: البنية CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [الوحدة DPAPI في impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
