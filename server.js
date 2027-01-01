import express from "express";
import dotenv from "dotenv";
import path from "node:path";
import { fileURLToPath } from "node:url";

dotenv.config();
const app = express();
const __dirname = path.dirname(fileURLToPath(import.meta.url));
app.use(express.json({ limit: "1mb" }));

// Allow only the configured frontend origin.
app.use((req, res, next) => {
  const origin = req.headers.origin;
  const allowedOrigin = process.env.FRONTEND_ORIGIN;
  if (origin && allowedOrigin && origin === allowedOrigin) {
    res.setHeader("Access-Control-Allow-Origin", allowedOrigin);
    res.setHeader("Vary", "Origin");
    res.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");
    res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
  }
  if (req.method === "OPTIONS") return res.sendStatus(origin && allowedOrigin && origin === allowedOrigin ? 204 : 403);
  next();
});

app.get("/", (_req, res) => {
  res.json({ name: "NightAI API", status: "online", health: "/health", apiStatus: "/api/status" });
});

app.get("/health", (_req, res) => res.json({ ok: true }));

app.get("/api/status", (_req, res) => {
  res.json({ configured: Boolean(process.env.AI_API_KEY && process.env.AI_MODEL) });
});

app.post("/api/chat", async (req, res) => {
  const { messages } = req.body ?? {};
  if (!Array.isArray(messages) || messages.length === 0) return res.status(400).json({ error: "أرسل رسالة صالحة أولاً." });
  if (!process.env.AI_API_KEY || !process.env.AI_MODEL) return res.status(503).json({ error: "لم يتم ربط نموذج AI بعد. أضف AI_API_KEY و AI_MODEL إلى إعدادات الخادم." });
  const safeMessages = messages.slice(-24).map(m => ({ role: ["user", "assistant", "system"].includes(m.role) ? m.role : "user", content: String(m.content ?? "").slice(0, 12000) }));
  try {
    const base = (process.env.AI_BASE_URL || "https://api.openai.com/v1").replace(/\/+$/, "");
    const upstream = await fetch(`${base}/chat/completions`, {
      method: "POST",
      headers: { Authorization: `Bearer ${process.env.AI_API_KEY}`, "Content-Type": "application/json" },
      body: JSON.stringify({ model: process.env.AI_MODEL, messages: [{ role: "system", content: "You are NightAI, a helpful, clear, and honest AI assistant. Reply in the user's language." }, ...safeMessages], temperature: 0.7 })
    });
    const data = await upstream.json().catch(() => ({}));
    if (!upstream.ok) return res.status(upstream.status).json({ error: data?.error?.message || "تعذر على مزود النموذج إكمال الطلب." });
    const answer = data?.choices?.[0]?.message?.content;
    if (!answer) return res.status(502).json({ error: "وصل رد غير متوقع من مزود النموذج." });
    res.json({ answer });
  } catch { res.status(502).json({ error: "تعذر الاتصال بمزود الذكاء الاصطناعي. حاول لاحقاً." }); }
});

const port = Number(process.env.PORT || 5000);
app.listen(port, "0.0.0.0", () => console.log(`NightAI API running on 0.0.0.0:${port}`));
