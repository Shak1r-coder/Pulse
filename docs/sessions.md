# Pulse 0.6.0 — جلسات قياس الأداء

## التشغيل على Windows 10/11 x64

1. اخرج من النسخة السابقة بالكامل باستخدام Ctrl + Alt + F10. فك ضغط الحزمة كاملة في مجلد جديد قابل للكتابة. أبقِ runtime بجانب pulse.exe ثم شغّل pulse.exe. النسخة غير موقّعة رقميًا.
2. يمكنك المتابعة دون صلاحيات المسؤول. إذا منع ويندوز التقاط الإطارات، استخدم زر التشغيل كمسؤول قبل بدء القياس. لا يلزم تثبيت تعريف جديد لميزة الجلسات. لا يُثبَّت أي تعريف تلقائيًا.
3. افتح اللعبة وتحقق من اسم عمليتها. استخدم Ctrl + Alt + F7 لاختيار اللعبة إذا لزم. ارجع إلى Pulse واضغط «بدء جلسة». تربط الجلسة القياس بأول معرّف عملية تصل له إطارات مختارة، حتى لو تغيّر التطبيق النشط. للانتقال إلى لعبة أخرى اخترها ثم ابدأ جلسة جديدة.
4. يواصل زر X المراقبة في الخلفية. استخدم Ctrl + Alt + F11 لاستعادة الواجهة، وCtrl + Alt + F9 لإظهار الأوفرلاي أو إخفائه. اضغط «إنهاء الجلسة» لتثبيت الملخص حتى تبدأ جلسة جديدة أو تمسحه.
5. أثناء القياس يمسح Reset الإحصائيات ويبدأ عدًّا جديدًا فورًا. بعد الإيقاف يمسح الملخص ويعود لوضع الانتظار. لا يتغير الأوفرلاي ولا إعداد OLED. تقرأ النسخة تفضيلات العرض من 0.5 عند أول استخدام وتحفظ تخصيصاتها في ملف منفصل.

## قراءة النتائج

- يعرض الجزء العلوي والأوفرلاي القراءة الحية المنعّمة، ويستخدم 1% Low الحي آخر 3000 عينة كحد أقصى. لا يمسح Reset تلك النافذة المستقلة.
- يستخدم ملخص الجلسة أزمنة الإطارات الخام الصالحة التي استلمها البرنامج أثناء الجلسة من سلسلة العرض المختارة. العبرة بوقت استلام العينة، وقد تصل بيانات PresentMon على دفعات.
- زمن الإطار هو المتوسط الحسابي بالملّي ثانية. متوسط FPS يساوي 1000 مقسومًا على متوسط زمن الإطار. مدة الجلسة تمثل الوقت المنقضي منذ البدء بما فيه انتظار الإطارات. لا تضاف إطارات مصطنعة عند انقطاع البيانات.
- يحسب 1% Low بقسمة 1000 على متوسط زمن أبطأ 1% من الإطارات، مع تقريب عددها للأعلى. تظهر N/A قبل 100 عينة لهذا المؤشر، وقبل أول عينة صالحة للمتوسطين.

## تصدير CSV

اضغط «تسجيل CSV» قبل البدء، ثم أنهِ الجلسة وأوقف التسجيل. الملف في مجلد المستخدم %USERPROFILE% باسم Pulse-رقم.csv. يمكنك أيضًا تسجيل ملخص متوقف بالضغط على التسجيل ثم إيقافه.

الأعمدة fps وframe_ms وlow_1pct للعرض الحي. أعمدة session_ تخص الجلسة. استخدم صف stop للنتيجة النهائية وbefore_reset للنتيجة السابقة عند التصفير. يحتفظ الملف بالصفوف القديمة ويفصل القياسات برقم session_id. يسجل reset حالة فارغة فورًا. يخصّ رقم الجلسة تشغيل البرنامج الحالي.

## English

Exit the previous copy with Ctrl + Alt + F10. Extract the entire ZIP into a fresh folder and run pulse.exe next to runtime. This unsigned Windows x64 build requires no new driver for sessions. Check the game process and use Ctrl + Alt + F7 to pin it if needed. Choose Start session, then Stop session to freeze the summary. Reset restarts a running session immediately or clears a stopped summary. Session capture follows the first selected PID with valid frames.

The HUD and top card remain live. The session uses raw positive frame intervals received during measurement. Average FPS is 1000 divided by mean milliseconds per frame. 1% Low uses the mean of the slowest ceil(N/100) intervals, with N/A below 100 frames. Duration includes waiting. Record CSV writes Pulse-*.csv to %USERPROFILE%. Filter by session_id and event (stop or before_reset) for final values. Earlier CSV rows remain intact.
