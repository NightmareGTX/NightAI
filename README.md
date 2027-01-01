# NightAI

واجهة محادثة عربية أولاً، بتصميم داكن، يمكن نشرها على GitHub Pages. يعمل الاتصال بالنموذج عبر خادم Node.js منفصل حتى لا يظهر مفتاح API في المتصفح أو المستودع.

## GitHub Pages (الواجهة)

1. افتح `public/config.js`.
2. استبدل `https://YOUR-NIGHTAI-SERVICE.onrender.com` بعنوان خادم NightAI بعد نشره على Render.
3. من إعدادات المستودع افتح **Settings → Pages** واختر **GitHub Actions** كمصدر النشر.
4. ادفع التغييرات إلى فرع `main`، أو شغّل سير العمل يدوياً من تبويب Actions.

سير العمل الموجود في `.github/workflows/pages.yml` ينشر مجلد `public` فقط.

## خادم API (Render)

- Build Command: `npm install`
- Start Command: `npm start`

أضف متغيرات البيئة في إعدادات خدمة Render، وليس في GitHub:

```env
AI_API_KEY=ضع_المفتاح_السري_في_إعدادات_الخادم_فقط
AI_BASE_URL=https://generativelanguage.googleapis.com/v1beta/openai/
AI_MODEL=gemini-helium
FRONTEND_ORIGIN=https://nightmaregtx.github.io
```

إذا كان رابط GitHub Pages يتضمن مسار مشروع مثل `/NightAI/`، فإن قيمة `FRONTEND_ORIGIN` تظل الأصل فقط: `https://nightmaregtx.github.io`.

لا تضع `AI_API_KEY` في `public/config.js` أو أي ملف عام أو commit. لا تشارك المفتاح في المحادثات.

## Local development

Requires Node.js 18 or newer.

1. Run `npm install`.
2. Copy `.env.example` to `.env` and fill the server-side values.
3. Set `public/config.js` to `http://localhost:3000`.
4. Run `npm start`.
5. Open `http://localhost:3000`.

## Important

GitHub Pages hosts only the static frontend. The chat will not answer until a separate API server is deployed and configured with a valid provider key. User accounts, cloud-saved history, file/image analysis, browsing, voice, and other advanced services are not implemented in this starter.

## License

MIT
