# NightAI

واجهة محادثة عربية أولاً بتصميم داكن. تُنشر الواجهة على GitHub Pages، ويعمل الاتصال بمزود الذكاء الاصطناعي عبر خادم Node.js منفصل حتى لا يظهر مفتاح API في المتصفح أو المستودع.

## DEV 3.0 — النموذج الأصلي

صفحة المشروع: `https://nightmaregtx.github.io/NightAI/dev3.html`

الهدف طويل المدى هو تطوير نموذج لغوي مستقل كبير يدعم العربية والإنجليزية، مع استخدام نماذج متقدمة مثل Claude Sonnet كمرجع طموح للتقييم، وليس ادعاءً بمساواة قدراتها. ملفات البحث الأولية موجودة في `dev3/`. التنفيذ الحالي نموذج Transformer تجريبي بأوزان عشوائية، وليس نموذجاً مدرّباً أو جاهزاً. راجع `dev3/README.md` لخطة البحث والقيود.
\n## 1) نشر الواجهة على GitHub Pages

1. من إعدادات المستودع افتح **Settings → Pages**.
2. اختر **GitHub Actions** كمصدر النشر.
3. سير العمل الموجود في `.github/workflows/pages.yml` ينشر مجلد `public` فقط.

رابط الواجهة المتوقع بعد نجاح النشر:
`https://nightmaregtx.github.io/NightAI/`

## 2) تجهيز خادم API على Infrlo

المشروع مُعدّ بإعدادات Infrlo التالية:

- Repository: `https://github.com/NightmareGTX/NightAI`
- Branch: `main`
- Runtime: Node.js 20+
- Build command: `npm install`
- Run command: `npm start`
- Port: `5000`
- Host: `0.0.0.0`

خطوات النشر:

1. افتح لوحة Infrlo وسجّل الدخول بالطريقة التي تسمح بها شروط الخدمة. إذا لم تكن مستوفياً الحد الأدنى للعمر المطلوب، اطلب من ولي أمرك تولّي إنشاء الحساب والنشر والإشراف عليه.
2. أنشئ تطبيقاً جديداً واختر مستودع `NightmareGTX/NightAI` والفرع `main`.
3. راجع أو أدخل أوامر البناء والتشغيل المذكورة أعلاه ثم ابدأ النشر.
4. بعد نجاح النشر، انسخ عنوان HTTPS الحقيقي الذي تمنحه Infrlo.

الخطة المجانية المعلنة حالياً تسمح بتطبيق واحد، وذاكرة 512MB، ومعالج 0.1 vCPU، وتخزين 3GB، ونقل بيانات 5GB شهرياً، دون بطاقة بنكية. قد تتغير الحدود أو شروط الخدمة؛ راجع صفحة الخطط الرسمية قبل الاستخدام.

## 3) إعداد متغيرات الخادم

من إعدادات التطبيق في Infrlo افتح **Environment variables** وأضف:

```env
AI_BASE_URL=https://generativelanguage.googleapis.com/v1beta/openai/
AI_MODEL=اسم_نموذج_متاح_في_حسابك
AI_API_KEY=ضع_المفتاح_السري_هنا
FRONTEND_ORIGIN=https://nightmaregtx.github.io
```

- لا تضع المفتاح الحقيقي في GitHub أو `public/config.js` أو المحادثات.
- اجعل `AI_API_KEY` متغيراً سرياً (Secret).
- اختر اسم النموذج من قائمة النماذج المتاحة حالياً لدى مزودك؛ لا تستخدم اسماً افتراضياً غير متحقق منه.
- احفظ المتغيرات ثم أعد نشر التطبيق لتطبيقها.

## 4) ربط الواجهة بالخادم

بعد نجاح النشر، حدّث `public/config.js` ليحتوي عنوان HTTPS الحقيقي فقط:

```js
window.NIGHTAI_API_BASE_URL = "https://YOUR-ACTUAL-APP.infrlo.com";
```

ثم ادفع التغيير إلى `main` وانتظر نجاح GitHub Actions.

## 5) الفحص

- `/` يعرض حالة عامة للخادم.
- `/health` يعرض `{"ok":true}` عند عمل الخادم.
- `/api/status` يوضح هل إعدادات النموذج موجودة.
- جرّب إرسال رسالة فعلية بعد إضافة المفتاح واسم النموذج للتحقق من اتصال المزود.

ملاحظة: `/api/status` لا يختبر صلاحية المفتاح؛ الاختبار الفعلي يكون بإرسال رسالة.

## Local development

Requires Node.js 20 or newer.

1. Run `npm install`.
2. Copy `.env.example` to `.env` and fill server-side values.
3. Set `public/config.js` to `http://localhost:5000`.
4. Run `npm start`.
5. Open `http://localhost:5000`.

## Security and scope

GitHub Pages hosts only the static frontend. The chat will not answer until a separate API server is deployed and configured with a valid provider key. User accounts, cloud-saved history, file/image analysis, browsing, voice, and other advanced services are not implemented in this starter.

## License

MIT
