# NightAI

A black-and-white, Arabic-first AI chat workspace with a responsive interface and a server-side model API connection.

## Included
- Modern dark interface with subtle glow and motion
- Arabic RTL layout with an English direction toggle
- New chat, recent chat list, and focus mode
- Responsive layout for desktop and phone screens
- Server-side API proxy; secret API keys are never placed in frontend code
- Configurable OpenAI-compatible `/chat/completions` endpoint

## Run locally
Requires Node.js 18 or newer.

1. Run `npm install`.
2. Copy `.env.example` to `.env`.
3. Set `AI_API_KEY`, `AI_MODEL`, and optionally `AI_BASE_URL`.
4. Run `npm start`.
5. Open `http://localhost:3000`.

## Environment
```env
AI_API_KEY=your_secret_key
AI_BASE_URL=https://api.openai.com/v1
AI_MODEL=your_model_name
PORT=3000
```

Never commit `.env` or place API keys in `public/app.js`.

## Deploy
Use a Node web service with build command `npm install` and start command `npm start`. Add the three AI variables as server environment variables.

## Important
NightAI is an independent project starter. It does not automatically run GPT-6 or Astra and does not inherit ChatGPT's models or capabilities. Its responses depend on the provider and model configured by the project owner. User accounts, cloud-saved history, file/image analysis, browsing, voice, and other advanced services are not implemented in this starter.

## License
MIT