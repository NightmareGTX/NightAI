import express from "express";
import dotenv from "dotenv";

dotenv.config();
const app = express();
app.disable("x-powered-by");
app.use(express.json({ limit: "1mb" }));

// GitHub Pages origin is allowed by default. Override with FRONTEND_ORIGIN if needed.
const allowedOrigins = new Set(
  (process.env.FRONTEND_ORIGIN || "https://nightmaregtx.github.io")
    .split(",").map(value => value.trim()).filter(Boolean)
);

app.use((req, res, next) => {
  const origin = req.headers.origin;
  if (!origin || allowedOrigins.has(origin)) {
    if (origin) {
      res.setHeader("Access-Control-Allow-Origin", origin);
      res.setHeader("Vary", "Origin");
    }
    res.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");
    res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
  } else if (req.method === "OPTIONS") {
    return res.status(403).json({ error: "This website is not allowed to access the NightAI API." });
  }
  if (req.method === "OPTIONS") return res.sendStatus(204);
  next();
});

app.get("/", (_req, res) => res.json({ name: "NightAI API", status: "online", health: "/health", apiStatus: "/api/status" }));
app.get("/health", (_req, res) => res.json({ ok: true }));
app.get("/api/status", (_req, res) => {
  res.setHeader("Cache-Control", "no-store");
  res.json({ configured: Boolean(process.env.AI_API_KEY && process.env.AI_MODEL), providerConfigured: Boolean(process.env.AI_BASE_URL || process.env.AI_API_KEY) });
});

app.post("/api/chat", async (req, res) => {
  const { messages } = req.body ?? {};
  if (!Array.isArray(messages) || messages.length === 0) return res.status(400).json({ error: "أرسل رسالة صالحة أولاً." });
  if (!process.env.AI_API_KEY || !process.env.AI_MODEL) return res.status(503).json({ error: "النموذج غير مضبوط بعد. راجع AI_API_KEY وAI_MODEL في إعدادات الخادم." });

  const safeMessages = messages.slice(-16).map(m => ({
    role: ["user", "assistant", "system"].includes(m.role) ? m.role : "user",
    content: String(m.content ?? "").slice(0, 8000)
  }));

  try {
    const base = (process.env.AI_BASE_URL || "https://api.openai.com/v1").replace(/\/+$/, "");
    const upstream = await fetch(`${base}/chat/completions`, {
      method: "POST",
      headers: { Authorization: `Bearer ${process.env.AI_API_KEY}`, "Content-Type": "application/json" },
      body: JSON.stringify({
        model: process.env.AI_MODEL,
        messages: [{ role: "system", content: "You are NightAI, a helpful, clear, and honest AI assistant. Reply in the user's language. Be concise by default, and explain when more detail is useful." }, ...safeMessages],
        temperature: 0.5,
        max_tokens: 700,
        stream: false
      }),
      signal: AbortSignal.timeout(45000)
    });

    const data = await upstream.json().catch(() => ({}));
    if (!upstream.ok) return res.status(upstream.status).json({ error: data?.error?.message || `مزود النموذج أعاد خطأ (${upstream.status}).` });
    const answer = data?.choices?.[0]?.message?.content;
    if (typeof answer !== "string" || !answer.trim()) return res.status(502).json({ error: "وصل رد فارغ أو غير مفهوم من مزود النموذج." });
    res.setHeader("Cache-Control", "no-store");
    res.json({ answer: answer.trim() });
  } catch (error) {
    if (error?.name === "TimeoutError" || error?.name === "AbortError") return res.status(504).json({ error: "تأخر مزود النموذج أكثر من 45 ثانية. جرّب سؤالاً أقصر." });
    res.status(502).json({ error: "تعذر الوصول إلى مزود النموذج من الخادم. تحقق من إعدادات المزود ثم حاول مجدداً." });
  }
});

const port = Number(process.env.PORT || 5000);
app.listen(port, "0.0.0.0", () => console.log(`NightAI API running on 0.0.0.0:${port}`));
