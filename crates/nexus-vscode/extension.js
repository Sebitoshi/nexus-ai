const vscode=require('vscode'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFile}=require('node:child_process');

exports.activate=context=>{
  const exe=path.join(context.extensionPath,'nexus-ai.exe');
  const out=vscode.window.createOutputChannel('NEXUS AI');
  const status=vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right,20);
  const modelPath=path.join(process.env.APPDATA||'','nexus-ai','modelos','seleccion.txt');
  const hasModel=()=>fs.existsSync(modelPath);
  const refresh=()=>{status.text=hasModel()?'$(comment-discussion) NEXUS AI':'$(warning) NEXUS sin modelo';};
  status.command='nexus.chat';status.tooltip='Abrir el chat de NEXUS AI';refresh();status.show();
  const timer=setInterval(refresh,10000);

  let panel=null,ready=false,busy=false,history=[],pendingAsk=null,pendingChild=null,lastEditor=vscode.window.activeTextEditor||null;

  function page(webview){
    const nonce=crypto.randomBytes(16).toString('base64');
    return `<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-${nonce}';">
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
html,body{height:100%}
body{margin:0;display:flex;flex-direction:column;background:var(--vscode-editor-background,#212121);color:var(--vscode-editor-foreground,#ececec);font:14px/1.55 var(--vscode-font-family,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif)}
header{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:10px 18px;border-bottom:1px solid var(--vscode-panel-border,#333);background:var(--vscode-editor-background,#212121)}
.marca{display:flex;align-items:center;gap:10px;font-weight:600;font-size:14px}
.logo,.avatar{display:inline-flex;align-items:center;justify-content:center;flex:none;width:26px;height:26px;border-radius:50%;background:#19c37d;color:#052218;font-weight:800;font-size:12px}
.acciones{display:flex;align-items:center;gap:10px}
.modelo{font-size:11px;color:var(--vscode-descriptionForeground,#aaa);border:1px solid var(--vscode-panel-border,#3a3a3a);border-radius:999px;padding:3px 9px}
.modelo.malo{color:#fbbf24;border-color:#7c5a14}
button{font:inherit;color:inherit;background:transparent;border:1px solid var(--vscode-panel-border,#3f3f3f);border-radius:9px;padding:4px 10px;cursor:pointer}
button:hover:not(:disabled){background:var(--vscode-toolbar-hoverBackground,#2f2f2f)}
button:disabled{opacity:.45;cursor:default}
#chat{flex:1;overflow-y:auto;padding:22px 18px 12px}
.col{max-width:780px;margin:0 auto}
.bienvenida{display:flex;flex-direction:column;align-items:center;text-align:center;gap:10px;padding:12vh 8px 20px}
.bienvenida .logo{width:44px;height:44px;font-size:20px}
.bienvenida h1{margin:0;font-size:23px;font-weight:600}
.bienvenida p{margin:0;color:var(--vscode-descriptionForeground,#aaa);max-width:34rem;font-size:13px}
.sugerencias{display:flex;flex-wrap:wrap;justify-content:center;gap:8px;margin-top:6px}
.sugerencias button{border-radius:999px;padding:6px 12px;font-size:12px}
.mensaje{display:flex;gap:11px;margin:16px 0;align-items:flex-start}
.mensaje.usuario{justify-content:flex-end}
.mensaje.usuario .burbuja{max-width:82%;white-space:pre-wrap;overflow-wrap:anywhere;padding:10px 14px;border-radius:18px 18px 5px 18px;background:var(--vscode-button-background,#2f2f2f);color:var(--vscode-button-foreground,#fff)}
.mensaje.asistente .texto{flex:1;min-width:0;white-space:pre-wrap;overflow-wrap:anywhere;padding-top:2px}
.mensaje.asistente .avatar{margin-top:1px}
.mensaje.error .texto{color:var(--vscode-errorForeground,#f87171)}
.pensando{color:var(--vscode-descriptionForeground,#aaa)}
.pensando::after{content:"";display:inline-block;width:1.2em;text-align:left;animation:puntos 1.2s steps(4,end) infinite}
@keyframes puntos{0%{content:""}25%{content:"."}50%{content:".."}75%{content:"..."}}
footer{border-top:1px solid var(--vscode-panel-border,#333);padding:10px 18px 14px;background:var(--vscode-editor-background,#212121)}
.compositor{max-width:780px;margin:0 auto;display:flex;align-items:flex-end;gap:8px}
textarea{flex:1;resize:none;min-height:42px;max-height:160px;padding:10px 13px;border-radius:18px;border:1px solid var(--vscode-input-border,#444);background:var(--vscode-input-background,#2f2f2f);color:var(--vscode-input-foreground,#eee);font:inherit;outline:none}
textarea:focus{border-color:var(--vscode-focusBorder,#19c37d)}
.enviar{width:40px;height:40px;padding:0;border-radius:50%;border:0;background:#19c37d;color:#052218;font-size:19px;font-weight:800;line-height:1}
.enviar:hover:not(:disabled){filter:brightness(1.08);background:#19c37d}
.pie{max-width:780px;margin:6px auto 0;color:var(--vscode-descriptionForeground,#888);font-size:11px;text-align:center}
</style></head>
<body>
<header>
  <div class="marca"><span class="logo">N</span><span>NEXUS AI</span><span id="modelo" class="modelo">Modelo local</span></div>
  <div class="acciones"><button id="nuevo" type="button">＋ Nuevo chat</button></div>
</header>
<main id="chat"><div class="col">
  <section id="bienvenida" class="bienvenida">
    <span class="logo">N</span>
    <h1>¿En qué puedo ayudarte?</h1>
    <p>Pregunta al modelo local de NEXUS AI. Si tienes texto seleccionado en el editor, se adjuntará como contexto a tu mensaje.</p>
    <div class="sugerencias">
      <button type="button" data-prompt="Explícame qué hace este código.">Explicar código</button>
      <button type="button" data-prompt="Propón una mejora sencilla y segura.">Proponer mejora</button>
      <button type="button" data-prompt="Resume la idea principal en tres puntos.">Resumir en 3 puntos</button>
    </div>
  </section>
</div></main>
<footer>
  <form id="form" class="compositor">
    <textarea id="pregunta" rows="1" maxlength="4000" placeholder="Escribe un mensaje" aria-label="Mensaje"></textarea>
    <button id="enviar" class="enviar" type="submit" aria-label="Enviar" title="Enviar">↑</button>
  </form>
  <div class="pie">NEXUS AI · el historial de este chat vive solo en esta pestaña</div>
</footer>
<script nonce="${nonce}">
const vscode=acquireVsCodeApi();
const chat=document.getElementById('chat'),col=chat.querySelector('.col'),form=document.getElementById('form'),input=document.getElementById('pregunta'),enviar=document.getElementById('enviar'),modelo=document.getElementById('modelo'),nuevo=document.getElementById('nuevo'),bienvenida=document.getElementById('bienvenida');
let busy=false,pendiente=null,cola=null;
function scrollAbajo(){requestAnimationFrame(()=>chat.scrollTo({top:chat.scrollHeight,behavior:'smooth'}));}
function ocultarBienvenida(){if(bienvenida) bienvenida.style.display='none';}
function mostrarBienvenida(){if(bienvenida) bienvenida.style.display='flex';}
function agregarUsuario(texto){
  ocultarBienvenida();
  const fila=document.createElement('div');fila.className='mensaje usuario';
  const burbuja=document.createElement('div');burbuja.className='burbuja';burbuja.textContent=texto;
  fila.append(burbuja);col.append(fila);scrollAbajo();
}
function agregarAsistente(texto,error){
  ocultarBienvenida();
  const fila=document.createElement('div');fila.className='mensaje asistente'+(error?' error':'');
  const avatar=document.createElement('span');avatar.className='avatar';avatar.textContent='N';
  const cuerpo=document.createElement('div');cuerpo.className='texto';cuerpo.textContent=texto;
  fila.append(avatar,cuerpo);col.append(fila);scrollAbajo();return fila;
}
function quitarPensando(){if(pendiente){pendiente.remove();pendiente=null;}}
function actualizarEstado(){
  enviar.disabled=busy;
  input.disabled=busy;
  nuevo.disabled=busy;
  modelo.textContent=modelo.dataset.listo==='1'?'Modelo local listo':'Sin modelo';
  modelo.classList.toggle('malo',modelo.dataset.listo!=='1');
}
function autoAlto(){input.style.height='auto';input.style.height=Math.min(160,input.scrollHeight)+'px';}
function enviarTexto(texto,contexto){
  texto=(texto||'').trim();if(!texto||busy)return;
  agregarUsuario(texto);
  pendiente=agregarAsistente('Pensando',false);pendiente.querySelector('.texto').classList.add('pensando');
  busy=true;actualizarEstado();scrollAbajo();
  vscode.postMessage({type:'send',text:texto,context:contexto});
}
function siguienteEnCola(){if(!cola)return;const pregunta=cola;cola=null;enviarTexto(pregunta.text,pregunta.context);}
window.addEventListener('message',event=>{
  const m=event.data||{};
  if(m.type==='state'){
    busy=!!m.busy;modelo.dataset.listo=m.hasModel?'1':'0';actualizarEstado();
    if(m.ask){const pregunta=typeof m.ask==='object'?m.ask:{text:m.ask};if(busy)cola=pregunta;else enviarTexto(pregunta.text,pregunta.context);}
  }else if(m.type==='busy'){
    busy=!!m.busy;actualizarEstado();
  }else if(m.type==='answer'){
    quitarPensando();busy=false;actualizarEstado();agregarAsistente(m.text,false);input.focus();siguienteEnCola();
  }else if(m.type==='error'){
    quitarPensando();busy=false;actualizarEstado();agregarAsistente(m.text,true);input.focus();siguienteEnCola();
  }
});
input.addEventListener('input',autoAlto);
input.addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();form.requestSubmit();}});
form.addEventListener('submit',e=>{e.preventDefault();const texto=input.value;if(!texto.trim()||busy)return;input.value='';autoAlto();enviarTexto(texto);});
nuevo.addEventListener('click',()=>{if(busy)return;cola=null;col.querySelectorAll('.mensaje').forEach(n=>n.remove());mostrarBienvenida();input.value='';autoAlto();vscode.postMessage({type:'new'});input.focus();});
document.querySelectorAll('.sugerencias button').forEach(b=>b.addEventListener('click',()=>{input.value=b.dataset.prompt;autoAlto();input.focus();}));
actualizarEstado();vscode.postMessage({type:'ready'});
</script>
</body></html>`;
  }

  function post(message){if(panel)panel.webview.postMessage(message);}

  function seleccionTexto(){
    const editor=vscode.window.activeTextEditor||lastEditor;
    return editor&&!editor.selection.isEmpty?editor.document.getText(editor.selection).slice(0,2500):'';
  }

  function enviar(texto,contexto){
    const q=(texto||'').trim();
    if(!q||busy||!panel)return;
    const selection=typeof contexto==='string'?contexto.slice(0,2500):seleccionTexto();
    const prior=history.slice(-3);
    busy=true;post({type:'busy',busy:true});
    const child=execFile(exe,['--consulta'],{windowsHide:true,timeout:180000,encoding:'utf8',maxBuffer:2*1024*1024},(error,stdout,stderr)=>{
      pendingChild=null;busy=false;
      if(error){
        const msg=(stderr||'').trim().split('\n').pop()||(stdout||'').trim()||'Abre NEXUS y activa un modelo.';
        out.appendLine(msg);post({type:'error',text:msg});return;
      }
      const answer=(stdout||'').trim();
      history.push([q,answer]);if(history.length>8)history.shift();
      out.appendLine('Tú: '+q);out.appendLine(answer);
      post({type:'answer',text:answer});
    });
    pendingChild=child;
    child.stdin.on('error',()=>{});
    child.stdin.end(JSON.stringify({q,history:prior,context:selection})+'\n');
  }

  function openPanel(){
    if(panel){
      panel.reveal(vscode.ViewColumn.Active,false);
      if(ready){const ask=pendingAsk?{text:pendingAsk.text,context:pendingAsk.context}:null;pendingAsk=null;post({type:'state',busy,hasModel:hasModel(),ask});}
      return panel;
    }
    ready=false;
    panel=vscode.window.createWebviewPanel('nexus.chat','NEXUS AI',vscode.ViewColumn.Active,{enableScripts:true,retainContextWhenHidden:true});
    panel.webview.html=page(panel.webview);
    panel.webview.onDidReceiveMessage(message=>{
      if(!panel||!message)return;
      if(message.type==='ready'){
        ready=true;
        const ask=pendingAsk?{text:pendingAsk.text,context:pendingAsk.context}:null;pendingAsk=null;
        post({type:'state',busy,hasModel:hasModel(),ask});
      }else if(message.type==='send'){
        enviar(message.text,message.context);
      }else if(message.type==='new'){
        history=[];pendingAsk=null;
      }
    },null,context.subscriptions);
    panel.onDidDispose(()=>{
      panel=null;ready=false;history=[];pendingAsk=null;
      if(pendingChild){try{pendingChild.kill();}catch{}pendingChild=null;busy=false;}
    },null,context.subscriptions);
    return panel;
  }

  context.subscriptions.push(status,out,{dispose(){clearInterval(timer);if(pendingChild){try{pendingChild.kill();}catch{}}}},
    vscode.window.onDidChangeActiveTextEditor(editor=>{if(editor)lastEditor=editor;}),
    vscode.commands.registerCommand('nexus.chat',()=>{openPanel();}),
    vscode.commands.registerCommand('nexus.preguntar',async()=>{
      const editor=vscode.window.activeTextEditor||lastEditor;
      if(editor)lastEditor=editor;
      const selection=editor&&!editor.selection.isEmpty?editor.document.getText(editor.selection).slice(0,2500):'';
      const q=await vscode.window.showInputBox({title:'NEXUS AI local',prompt:selection?'Se incluirán hasta 2500 caracteres de tu selección en el modelo local':'Pregunta al modelo local'});
      if(!q||!q.trim())return;
      pendingAsk={text:q.trim(),context:selection};
      openPanel();
    })
  );
};
