const $ = s => document.querySelector(s);
const form=$("#chatForm"), promptBox=$("#prompt"), messagesEl=$("#messages"), welcome=$("#welcome"), sendBtn=$("#sendBtn"), historyEl=$("#history");
const API_BASE=(window.NIGHTAI_API_BASE_URL||"").replace(/\/+$/,"");
let messages=[],chats=[],busy=false,language="ar";
function toast(text){const el=$("#toast");el.textContent=text;el.classList.add("show");setTimeout(()=>el.classList.remove("show"),3200)}
function escapeHTML(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}
function formatText(s){return escapeHTML(s).replace(/```([\s\S]*?)```/g,(_,code)=>`<pre><code>${code.trim()}</code></pre>`).replace(/`([^`]+)`/g,"<code>$1</code>").replace(/\*\*(.*?)\*\*/g,"<strong>$1</strong>").replace(/\n/g,"<br>");}
function addMessage(role,content){welcome.style.display="none";const node=document.createElement("article");node.className=`message ${role}`;node.innerHTML=`<div class="message-avatar">${role==="user"?"U":"N"}</div><div class="message-body">${formatText(content)}</div>`;messagesEl.appendChild(node);$("#chatArea").scrollTop=$("#chatArea").scrollHeight;return node;}
function renderHistory(){historyEl.innerHTML="";if(!chats.length){historyEl.innerHTML='<div class="empty-history">لا توجد محادثات بعد</div>';return;}chats.slice().reverse().forEach(chat=>{const b=document.createElement("button");b.className="history-item";b.textContent=chat.title;b.addEventListener("click",()=>{messages=chat.messages.slice();messagesEl.innerHTML="";welcome.style.display="none";messages.forEach(m=>addMessage(m.role,m.content));});historyEl.appendChild(b);});}
function saveChat(){if(!messages.length)return;const title=(messages.find(m=>m.role==="user")?.content||"محادثة جديدة").slice(0,38);const last=chats[chats.length-1];if(last&&last.id===window.activeChatId){last.messages=messages.slice();last.title=title;}else{window.activeChatId=Date.now();chats.push({id:window.activeChatId,title,messages:messages.slice()});}renderHistory();}
async function send(text){
  text=text.trim();if(!text||busy)return;
  if(!API_BASE){toast("خادم NightAI غير مضبوط. راجع public/config.js.");return;}
  busy=true;sendBtn.disabled=true;
  const userMessage={role:"user",content:text};messages.push(userMessage);addMessage("user",text);
  promptBox.value="";promptBox.style.height="auto";
  const loading=addMessage("assistant","NightAI يفكر…");loading.querySelector(".message-body").classList.add("typing");
  const controller=new AbortController();const timer=setTimeout(()=>controller.abort(),50000);
  try{
    const response=await fetch(`${API_BASE}/api/chat`,{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({messages}),signal:controller.signal,cache:"no-store"});
    const data=await response.json().catch(()=>({}));
    if(!response.ok)throw new Error(data.error||`تعذر إكمال الطلب (HTTP ${response.status}).`);
    if(typeof data.answer!=="string"||!data.answer.trim())throw new Error("وصل رد فارغ من الخادم.");
    messages.push({role:"assistant",content:data.answer});
    loading.querySelector(".message-body").classList.remove("typing");
    loading.querySelector(".message-body").innerHTML=formatText(data.answer);
    saveChat();
  }catch(err){
    loading.remove();
    const message=err.name==="AbortError"?"انتهت مهلة الاتصال. جرّب سؤالاً أقصر أو تحقق من الخادم.":(err.message==="Failed to fetch"?"المتصفح لم يصل إلى خادم NightAI. قد يكون الخادم متوقفاً أو إعداد CORS غير صحيح.":err.message||"تعذر الاتصال بالخادم.");
    addMessage("assistant",`تعذر إرسال الرسالة: ${message}\nرسالتك محفوظة في هذه المحادثة؛ اضغط إرسال مرة أخرى للمحاولة.`);
    toast(message);
  }finally{clearTimeout(timer);busy=false;sendBtn.disabled=false;promptBox.focus();}
}
form.addEventListener("submit",e=>{e.preventDefault();send(promptBox.value);});
promptBox.addEventListener("keydown",e=>{if(e.key==="Enter"&&!e.shiftKey){e.preventDefault();form.requestSubmit();}});
promptBox.addEventListener("input",()=>{promptBox.style.height="auto";promptBox.style.height=Math.min(promptBox.scrollHeight,170)+"px";});
$("#newChat").addEventListener("click",()=>{messages=[];window.activeChatId=null;messagesEl.innerHTML="";welcome.style.display="flex";promptBox.focus();$("#sidebar").classList.remove("open");});
document.querySelectorAll(".suggestion").forEach(b=>b.addEventListener("click",()=>send(b.dataset.prompt)));
$("#focusBtn").addEventListener("click",()=>document.body.classList.toggle("focus"));
$("#menuBtn").addEventListener("click",()=>$("#sidebar").classList.toggle("open"));
$("#themeBtn").addEventListener("click",()=>toast("المظهر الداكن هو المظهر الافتراضي حالياً."));
$("#languageBtn").addEventListener("click",()=>{language=language==="ar"?"en":"ar";document.documentElement.lang=language;document.documentElement.dir=language==="ar"?"rtl":"ltr";$("#languageBtn").textContent=language==="ar"?"EN":"AR";promptBox.placeholder=language==="ar"?"اكتب رسالتك إلى NightAI…":"Message NightAI…";});
async function checkStatus(){
  const el=$("#statusText");if(!API_BASE){el.textContent="رابط الخادم غير مضبوط";return;}
  try{const r=await fetch(`${API_BASE}/api/status`,{cache:"no-store",signal:AbortSignal.timeout(8000)});if(!r.ok)throw new Error();const s=await r.json();el.textContent=s.configured?"النموذج جاهز":"الخادم متصل — النموذج يحتاج إعداداً";el.parentElement.classList.toggle("online",s.configured);}
  catch{el.textContent="الخادم غير متاح حالياً";el.parentElement.classList.remove("online");}
}
checkStatus();
