const vscode=require('vscode'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {execFile,spawn}=require('node:child_process');

// <agente-utilidades>
// Utilidades puras del agente (sin depender de la API de VS Code) para poder probarlas con Node.
const EXTENSIONES=new Set(['rs','ts','tsx','js','jsx','cjs','mjs','json','md','html','css','java','c','h','cpp','hpp','cs','py','toml','slint','xml','yml','yaml','txt','sh','ps1','sql']);

function listarArchivos(raiz,límite){
  límite=límite||120;
  const salida=[];
  const ignorar=new Set(['.git','node_modules','target','dist','build','.freebuff','out','.vscode']);
  (function walk(dir,rel,profundidad){
    if(salida.length>=límite||profundidad>3)return;
    let items;
    try{items=fs.readdirSync(dir,{withFileTypes:true});}catch{return;}
    items.sort((a,b)=>a.name.localeCompare(b.name));
    for(const it of items){
      if(salida.length>=límite)break;
      if(ignorar.has(it.name))continue;
      const r=rel?rel+'/'+it.name:it.name;
      if(it.isDirectory())walk(path.join(dir,it.name),r,profundidad+1);
      else if(it.isFile())salida.push(r);
    }
  })(raiz,'',0);
  return salida;
}

function rutaSegura(raiz,rel){
  if(!raiz||!rel)return null;
  const norm=String(rel).replace(/\\/g,'/').replace(/^\.\//,'').trim();
  if(!norm||path.isAbsolute(norm)||/^[a-zA-Z]:/.test(norm)||norm.startsWith('/'))return null;
  const base=path.resolve(raiz);
  const abs=path.resolve(base,norm);
  if(abs!==base&&!abs.startsWith(base+path.sep))return null;
  const relativa=path.relative(base,abs).replace(/\\/g,'/');
  if(/(^|\/)(\.git|node_modules|target|\.freebuff)(\/|$)/.test(relativa))return null;
  return abs;
}

function archivosMencionados(texto,lista,raiz){
  const encontrados=[];
  const vistos=new Set();
  const re=/[A-Za-z0-9_.\-/\\]+\.[A-Za-z0-9]{1,8}/g;
  let m;
  while((m=re.exec(String(texto||'')))){
    const rel=m[0].replace(/\\/g,'/').replace(/^\.\//,'');
    if(!EXTENSIONES.has(path.extname(rel).slice(1).toLowerCase()))continue;
    if(vistos.has(rel))continue;
    let valido=lista.includes(rel);
    if(!valido){
      const directo=lista.find(a=>a.endsWith('/'+rel)||path.basename(a)===rel);
      if(directo&&!rel.includes('/')){vistos.add(directo);encontrados.push(directo);continue;}
    }
    if(!valido&&raiz&&rutaSegura(raiz,rel)&&fs.existsSync(rutaSegura(raiz,rel)))valido=true;
    if(valido){vistos.add(rel);encontrados.push(rel);}
  }
  return encontrados;
}

function leerTexto(raiz,rel,máximo){
  máximo=máximo||2500;
  const abs=rutaSegura(raiz,rel);
  if(!abs)return null;
  try{
    if(!fs.statSync(abs).isFile())return null;
    let t=fs.readFileSync(abs,'utf8');
    if(t.length>máximo)t=t.slice(0,máximo)+'\n... (recortado)';
    return t;
  }catch{return null;}
}

function parsearPlan(texto){
  const tareas=[];
  for(const linea of String(texto||'').split(/\r?\n/)){
    const m=/^\s*(?:\d+[.)]|[-*•])\s+(.+?)\s*$/.exec(linea);
    if(m){
      const t=m[1].replace(/^["'`]|["'`]$/g,'').trim();
      if(t)tareas.push(t.slice(0,180));
    }
    if(tareas.length>=5)break;
  }
  return tareas;
}

function extraerJson(texto){
  const t=String(texto||'').replace(/```(?:json)?/gi,'');
  let i=t.indexOf('{');
  while(i>=0){
    let nivel=0,enCadena=false,escape=false;
    for(let j=i;j<t.length;j++){
      const c=t[j];
      if(enCadena){
        if(escape)escape=false;
        else if(c==='\\')escape=true;
        else if(c==='"')enCadena=false;
      }else if(c==='"')enCadena=true;
      else if(c==='{')nivel++;
      else if(c==='}'){
        nivel--;
        if(nivel===0){
          try{return JSON.parse(t.slice(i,j+1));}catch{break;}
        }
      }
    }
    i=t.indexOf('{',i+1);
  }
  return null;
}

// Normaliza un cambio del modelo. Si `buscar` trae marcas del protocolo
// (<<<archivo>>> o <<<fin>>>), se trata como archivo nuevo y se limpia el
// contenido. Un cambio sin contenido útil se descarta.
function limpiarCambio(c){
  if(!c||typeof c!=='object')return null;
  const rutaRaw=typeof c.ruta==='string'?c.ruta:typeof c.archivo==='string'?c.archivo:'';
  const ruta=rutaRaw.trim().replace(/^["'`«»]+|["'`«»]+$/g,'').replace(/\\/g,'/');
  if(!ruta||ruta.includes('<<<'))return null;
  let buscar=typeof c.buscar==='string'?c.buscar:'';
  let reemplazar=typeof c.reemplazar==='string'?c.reemplazar:
    typeof c.contenido==='string'?c.contenido:
    typeof c.nuevo==='string'?c.nuevo:'';
  const marcas=/«?\s*<<\s*(archivo|buscar|reemplazar|fin|contenido)\b/i;
  if(marcas.test(buscar))buscar='';
  if(marcas.test(reemplazar)){
    reemplazar=reemplazar.replace(/«?\s*<<[\s\S]*?>>+\s*»?/g,'').trim();
    if(reemplazar==='')return null;
  }
  if(buscar.length>400||(/\n/.test(buscar)&&buscar.trim().length>120))buscar='';
  if(buscar.trim()===''&&reemplazar.trim()==='')return null;
  return {ruta,buscar,reemplazar};
}

function parsearCambios(texto){
  const cambios=[];
  const j=extraerJson(texto);
  if(j&&Array.isArray(j.cambios)){
    for(const c of j.cambios){
      const limpio=limpiarCambio(c);
      if(!limpio)continue;
      cambios.push(limpio);
      if(cambios.length>=6)break;
    }
  }
  if(cambios.length)return cambios;
  const re=/ARCHIVO:\s*([^\r\n]+)[\r\n]+(?:BUSCAR:\s*([\s\S]*?)[\r\n]+)?(?:REEMPLAZAR:|CONTENIDO:)[ \t]*[\r\n]?```[a-zA-Z0-9_-]*\r?\n([\s\S]*?)```/gi;
  let m;
  while((m=re.exec(String(texto||'')))&&cambios.length<6){
    const limpio=limpiarCambio({ruta:m[1],buscar:m[2]||'',reemplazar:m[3]||''});
    if(limpio)cambios.push(limpio);
  }
  return cambios;
}

// Un archivo nuevo con contenido demasiado corto o de relleno se considera débil
// y merece un reintento antes de proponerlo.
function contenidoDebil(raiz,cambio){
  const abs=rutaSegura(raiz,cambio.ruta);
  if(!abs||fs.existsSync(abs))return false;
  const t=String(cambio.reemplazar||'').trim();
  const ext=path.extname(cambio.ruta).toLowerCase();
  if(/^(no necesariamente|no|sí|si|ok|ninguno|nada|texto)\.?$/i.test(t))return true;
  if(t.length<25&&['.html','.htm','.css','.js','.jsx','.ts','.tsx','.py','.rs','.java'].includes(ext))return true;
  return false;
}

function promptPlan(peticion,raiz,archivos,activo){
  const lista=archivos.slice(0,70).join(', ');
  return [
    'Eres un agente de código dentro de VS Code. Responde en español.',
    'No edites nada todavía. Primero crea un plan de tareas pequeñas y concretas.',
    'Devuelve SOLO una lista numerada, una tarea por línea, máximo 5 tareas, sin explicaciones.',
    'Ejemplo:',
    '1. Leer el archivo principal',
    '2. Cambiar el texto del botón',
    '',
    'Petición: '+peticion,
    'Proyecto: '+path.basename(raiz),
    'Archivos del proyecto: '+(lista||'(sin archivos)'),
    activo?'Archivo abierto: '+activo:''
  ].filter(Boolean).join('\n');
}

function promptCambios(peticion,tarea,raiz,objetivo,activo,archivos,reintento){
  let contexto='';
  let restante=2600;
  const vistos=new Set();
  for(const rel of objetivo){
    if(!rel||vistos.has(rel))continue;
    vistos.add(rel);
    const c=leerTexto(raiz,rel,Math.max(400,restante));
    if(c===null){contexto+='(El archivo '+rel+' no existe todavía. Para crearlo usa buscar vacío y todo el contenido en reemplazar.)\n';continue;}
    contexto+='Contenido de '+rel+':\n'+c+'\n---fin de '+rel+'---\n';
    restante-=Math.min(c.length,2600);
    if(restante<=400)break;
  }
  return [
    'Eres un agente de código. Propón cambios exactos para cumplir la tarea.',
    'Responde SOLO con JSON válido, sin markdown ni explicaciones, con esta forma:',
    '{"cambios":[{"ruta":"ruta/relativa","buscar":"texto exacto que ya existe","reemplazar":"texto nuevo"}]}',
    'Si el archivo NO existe, créalo: usa "buscar":"" y pon TODO el contenido real en "reemplazar" (por ejemplo una página HTML completa).',
    'Si el archivo ya existe y hay que cambiar algo, "buscar" debe ser un fragmento exacto y corto del archivo actual, y "reemplazar" el texto nuevo.',
    'No uses "<<<archivo>>>", "<<<fin>>>" ni marcas raras dentro de buscar o reemplazar.',
    'No dejes reemplazar vacío ni con texto como "no necesariamente".',
    'Usa solo archivos del proyecto. No uses rutas absolutas.',
    reintento?'IMPORTANTE: la respuesta anterior no sirvió. Devuelve ahora un JSON válido con contenido real para '+tarea+'.':'',
    '',
    'Petición original: '+peticion.slice(0,600),
    'Tarea actual: '+tarea,
    'Archivos del proyecto: '+archivos.slice(0,50).join(', '),
    activo?'Archivo abierto: '+activo:'',
    contexto?('Contexto de archivos:\n'+contexto):''
  ].filter(Boolean).join('\n');
}

function detectarBuild(raiz){
  try{
    if(fs.existsSync(path.join(raiz,'Cargo.toml')))return{comando:'cargo check',cwd:raiz};
    const pj=path.join(raiz,'package.json');
    if(fs.existsSync(pj)){
      const j=JSON.parse(fs.readFileSync(pj,'utf8'));
      const s=(j&&j.scripts)||{};
      if(s.build)return{comando:'npm run build',cwd:raiz};
      if(s.test)return{comando:'npm test',cwd:raiz};
    }
  }catch{}
  return null;
}
// </agente-utilidades>

exports._prueba={listarArchivos,rutaSegura,archivosMencionados,parsearPlan,extraerJson,parsearCambios,contenidoDebil,detectarBuild};

exports.activate=context=>{
  const exe=path.join(context.extensionPath,'nexus-ai.exe');
  const out=vscode.window.createOutputChannel('NEXUS AI');
  const status=vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right,20);
  const modelPath=path.join(process.env.APPDATA||'','nexus-ai','modelos','seleccion.txt');
  const hasModel=()=>fs.existsSync(modelPath);
  const refresh=()=>{status.text=hasModel()?'$(comment-discussion) NEXUS AI':'$(warning) NEXUS sin modelo';};
  status.command='nexus.chat';status.tooltip='Abrir el chat de NEXUS AI';refresh();status.show();
  const timer=setInterval(refresh,10000);

  let panel=null,ready=false,busy=false,history=[],pendingAsk=null,pendingChild=null,pendingBuild=null,decisionPendiente=null,lastEditor=vscode.window.activeTextEditor||null;
  let modo='chat';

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
.modos{display:flex;gap:4px;align-items:center}
.modos button.activo{background:#19c37d;border-color:#19c37d;color:#052218;font-weight:700}
.modos button.activo:hover:not(:disabled){background:#19c37d}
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
.mensaje.aviso .texto{color:#fbbf24}
.pensando{color:var(--vscode-descriptionForeground,#aaa)}
.pensando::after{content:"";display:inline-block;width:1.2em;text-align:left;animation:puntos 1.2s steps(4,end) infinite}
@keyframes puntos{0%{content:""}25%{content:"."}50%{content:".."}75%{content:"..."}}
.tarjeta-agente{border:1px solid var(--vscode-panel-border,#3a3a3a);border-radius:12px;padding:12px 14px;margin:14px 0;background:var(--vscode-sideBar-background,#1c1c1c)}
.tarjeta-agente h3{margin:0 0 8px;font-size:13px;font-weight:700}
.tarjeta-agente p{margin:6px 0;font-size:12px;color:var(--vscode-descriptionForeground,#aaa)}
.tarjeta-agente ol,.tarjeta-agente ul{margin:6px 0 10px;padding-left:20px;font-size:13px}
.tarjeta-agente li{margin:3px 0}
.tarjeta-agente pre{margin:4px 0 10px;padding:8px 10px;border-radius:8px;font:12px/1.45 var(--vscode-editor-font-family,Consolas,monospace);white-space:pre-wrap;overflow-wrap:anywhere;max-height:220px;overflow:auto}
.diff-antes{background:rgba(248,113,113,.12);border:1px solid rgba(248,113,113,.35)}
.diff-despues{background:rgba(52,211,153,.12);border:1px solid rgba(52,211,153,.35)}
.salida-build{background:var(--vscode-textCodeBlock-background,#151515)}
.etiqueta-diff{font-size:10px;text-transform:uppercase;letter-spacing:.06em;color:var(--vscode-descriptionForeground,#888);margin-top:8px}
.botones-agente{display:flex;gap:8px;flex-wrap:wrap;margin-top:4px}
.botones-agente button.primario{background:#19c37d;border-color:#19c37d;color:#052218;font-weight:700}
.botones-agente button.primario:hover:not(:disabled){background:#19c37d}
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
  <div class="acciones">
    <div class="modos" role="group" aria-label="Modo">
      <button id="modo-chat" type="button" class="activo">Chat</button>
      <button id="modo-agente" type="button">Agente</button>
    </div>
    <button id="nuevo" type="button">＋ Nuevo chat</button>
  </div>
</header>
<main id="chat"><div class="col">
  <section id="bienvenida" class="bienvenida">
    <span class="logo">N</span>
    <h1 id="bienvenida-titulo">¿En qué puedo ayudarte?</h1>
    <p id="bienvenida-texto">Pregunta al modelo local de NEXUS AI. Si tienes texto seleccionado en el editor, se adjuntará como contexto a tu mensaje.</p>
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
const modoChat=document.getElementById('modo-chat'),modoAgente=document.getElementById('modo-agente'),titulo=document.getElementById('bienvenida-titulo'),textoBienvenida=document.getElementById('bienvenida-texto');
let busy=false,pendiente=null,cola=null,modo='chat';
const SUGERENCIAS={
  chat:[['Explícame qué hace este código.','Explicar código'],['Propón una mejora sencilla y segura.','Proponer mejora'],['Resume la idea principal en tres puntos.','Resumir en 3 puntos']],
  agent:[['Añade un comentario al archivo abierto que explique qué hace.','Comentar archivo'],['Revisa el proyecto y propón una mejora pequeña.','Mejorar proyecto']]
};
function scrollAbajo(){requestAnimationFrame(()=>chat.scrollTo({top:chat.scrollHeight,behavior:'smooth'}));}
function ocultarBienvenida(){if(bienvenida) bienvenida.style.display='none';}
function mostrarBienvenida(){if(bienvenida) bienvenida.style.display='flex';}
function aplicarModo(m){
  modo=m==='agent'?'agent':'chat';
  modoChat.classList.toggle('activo',modo==='chat');
  modoAgente.classList.toggle('activo',modo==='agent');
  input.placeholder=modo==='agent'?'Describe el cambio que quieres en el proyecto':'Escribe un mensaje';
  titulo.textContent=modo==='agent'?'Agente de código':'¿En qué puedo ayudarte?';
  textoBienvenida.textContent=modo==='agent'
    ?'El agente crea un plan de tareas, te pide permiso antes de aplicar cada cambio y antes de compilar. Edita archivos dentro de la carpeta abierta.'
    :'Pregunta al modelo local de NEXUS AI. Si tienes texto seleccionado en el editor, se adjuntará como contexto a tu mensaje.';
  const caja=document.querySelector('.sugerencias');caja.textContent='';
  for(const [p,e] of SUGERENCIAS[modo]){const b=document.createElement('button');b.type='button';b.dataset.prompt=p;b.textContent=e;b.addEventListener('click',()=>{input.value=p;autoAlto();input.focus();});caja.append(b);}
}
function agregarUsuario(texto){
  ocultarBienvenida();
  const fila=document.createElement('div');fila.className='mensaje usuario';
  const burbuja=document.createElement('div');burbuja.className='burbuja';burbuja.textContent=texto;
  fila.append(burbuja);col.append(fila);scrollAbajo();
}
function agregarAsistente(texto,error,aviso){
  ocultarBienvenida();
  const fila=document.createElement('div');fila.className='mensaje asistente'+(error?' error':aviso?' aviso':'');
  const avatar=document.createElement('span');avatar.className='avatar';avatar.textContent='N';
  const cuerpo=document.createElement('div');cuerpo.className='texto';cuerpo.textContent=texto;
  fila.append(avatar,cuerpo);col.append(fila);scrollAbajo();return fila;
}
function quitarPensando(){if(pendiente){pendiente.remove();pendiente=null;}}
function actualizarEstado(){
  enviar.disabled=busy;
  input.disabled=busy;
  nuevo.disabled=busy;
  modoChat.disabled=busy;
  modoAgente.disabled=busy;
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
function iniciarAgente(texto){
  texto=(texto||'').trim();if(!texto||busy)return;
  agregarUsuario(texto);
  pendiente=agregarAsistente('Planeando tareas',false);pendiente.querySelector('.texto').classList.add('pensando');
  busy=true;actualizarEstado();scrollAbajo();
  vscode.postMessage({type:'agent',text:texto});
}
function tarjetaAgente(tituloTexto,cuerpo,botones){
  ocultarBienvenida();quitarPensando();
  const caja=document.createElement('div');caja.className='tarjeta-agente';
  const h=document.createElement('h3');h.textContent=tituloTexto;caja.append(h);
  for(const n of cuerpo)caja.append(n);
  if(botones&&botones.length){
    const fila=document.createElement('div');fila.className='botones-agente';
    const botonesCreados=[];
    for(const def of botones){
      const b=document.createElement('button');b.type='button';b.textContent=def.texto;if(def.primario)b.className='primario';
      b.addEventListener('click',()=>{botonesCreados.forEach(x=>x.disabled=true);vscode.postMessage({type:def.tipo,ok:def.ok});});
      botonesCreados.push(b);fila.append(b);
    }
    caja.append(fila);
  }
  col.append(caja);scrollAbajo();return caja;
}
function parrafo(t){const p=document.createElement('p');p.textContent=t;return p;}
function bloqueTexto(t,clase){const pre=document.createElement('pre');pre.textContent=t;if(clase)pre.className=clase;return pre;}
function etiqueta(t){const e=document.createElement('div');e.className='etiqueta-diff';e.textContent=t;return e;}
function mostrarPlan(tareas){
  const ol=document.createElement('ol');
  for(const t of tareas){const li=document.createElement('li');li.textContent=t;ol.append(li);}
  tarjetaAgente('Plan de tareas',[ol], [
    {texto:'Aprobar plan',tipo:'plan-decision',ok:true,primario:true},
    {texto:'Cancelar',tipo:'plan-decision',ok:false}
  ]);
}
function mostrarPropuesta(m){
  const cuerpo=[];
  if(m.antes&&m.antes!==''){cuerpo.push(etiqueta('Buscar'));cuerpo.push(bloqueTexto(m.antes,'diff-antes'));}
  cuerpo.push(etiqueta(m.esNuevo?'Contenido nuevo':(m.antes?'Reemplazar':'Contenido completo')));
  cuerpo.push(bloqueTexto(m.despues,'diff-despues'));
  tarjetaAgente((m.esNuevo?'Archivo nuevo · ':'Cambio en ')+m.ruta,cuerpo, [
    {texto:'Aplicar cambio',tipo:'edit-decision',ok:true,primario:true},
    {texto:'Omitir',tipo:'edit-decision',ok:false}
  ]);
}
function siguienteEnCola(){if(!cola)return;const pregunta=cola;cola=null;enviarTexto(pregunta.text,pregunta.context);}
window.addEventListener('message',event=>{
  const m=event.data||{};
  if(m.type==='state'){
    busy=!!m.busy;modelo.dataset.listo=m.hasModel?'1':'0';
    if(m.mode)aplicarModo(m.mode);
    actualizarEstado();
    if(m.ask){const pregunta=typeof m.ask==='object'?m.ask:{text:m.ask};if(busy)cola=pregunta;else enviarTexto(pregunta.text,pregunta.context);}
  }else if(m.type==='mode'){
    aplicarModo(m.mode);
  }else if(m.type==='busy'){
    busy=!!m.busy;actualizarEstado();
  }else if(m.type==='answer'){
    quitarPensando();busy=false;actualizarEstado();agregarAsistente(m.text,false);input.focus();siguienteEnCola();
  }else if(m.type==='error'){
    quitarPensando();busy=false;actualizarEstado();agregarAsistente(m.text,true);input.focus();siguienteEnCola();
  }else if(m.type==='agent-paso'){
    quitarPensando();agregarAsistente(m.text,false,true);
  }else if(m.type==='agent-aviso'){
    quitarPensando();agregarAsistente(m.text,false,true);
  }else if(m.type==='plan'){
    mostrarPlan(m.tareas||[]);
  }else if(m.type==='plan-estado'){
    quitarPensando();agregarAsistente(m.texto,false,true);
  }else if(m.type==='propuesta'){
    mostrarPropuesta(m);
  }else if(m.type==='propuesta-resultado'){
    agregarAsistente(m.texto,!m.ok,m.ok);
  }else if(m.type==='build-prompt'){
    tarjetaAgente('¿Puedo ejecutar la compilación?',[
      parrafo('El agente propone ejecutar este comando en la raíz del proyecto:'),
      bloqueTexto(m.comando)
    ],[
      {texto:'Sí, compilar',tipo:'build-decision',ok:true,primario:true},
      {texto:'No',tipo:'build-decision',ok:false}
    ]);
  }else if(m.type==='build-inicio'){
    quitarPensando();agregarAsistente('Compilando: '+m.comando,false,true);
  }else if(m.type==='build-fin'){
    const cuerpo=[bloqueTexto(m.texto||'(sin salida)','salida-build')];
    tarjetaAgente(m.ok?'Compilación correcta':'Compilación con errores',cuerpo,null);
  }
});
input.addEventListener('input',autoAlto);
input.addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();form.requestSubmit();}});
form.addEventListener('submit',e=>{
  e.preventDefault();const texto=input.value;if(!texto.trim()||busy)return;
  input.value='';autoAlto();
  if(modo==='agent')iniciarAgente(texto);else enviarTexto(texto);
});
nuevo.addEventListener('click',()=>{if(busy)return;cola=null;col.querySelectorAll('.mensaje,.tarjeta-agente').forEach(n=>n.remove());mostrarBienvenida();input.value='';autoAlto();vscode.postMessage({type:'new'});input.focus();});
modoChat.addEventListener('click',()=>{if(busy||modo==='chat')return;aplicarModo('chat');vscode.postMessage({type:'set-mode',mode:'chat'});});
modoAgente.addEventListener('click',()=>{if(busy||modo==='agent')return;aplicarModo('agent');vscode.postMessage({type:'set-mode',mode:'agent'});});
aplicarModo('chat');actualizarEstado();vscode.postMessage({type:'ready'});
</script>
</body></html>`;
  }

  function post(message){if(panel)panel.webview.postMessage(message);}

  function seleccionTexto(){
    const editor=vscode.window.activeTextEditor||lastEditor;
    return editor&&!editor.selection.isEmpty?editor.document.getText(editor.selection).slice(0,2500):'';
  }

  function consultar(prompt,maxTokens,timeoutMs){
    return new Promise((resolve,reject)=>{
      const child=execFile(exe,['--consulta'],{windowsHide:true,timeout:timeoutMs||180000,encoding:'utf8',maxBuffer:4*1024*1024},(error,stdout,stderr)=>{
        if(pendingChild===child)pendingChild=null;
        if(error){
          const msg=(stderr||'').trim().split('\n').pop()||(stdout||'').trim()||'Abre NEXUS y activa un modelo.';
          reject(new Error(msg));return;
        }
        resolve((stdout||'').replace(/\n\nTokens generados · \d+(?: \/ \d+)?\s*$/,'').trim());
      });
      pendingChild=child;
      child.stdin.on('error',()=>{});
      child.stdin.end(JSON.stringify({q:prompt,max_tokens:maxTokens||300})+'\n');
    });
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

  function esperarDecision(){
    return new Promise(resolve=>{decisionPendiente=resolve;});
  }

  function resolverDecision(ok){
    if(decisionPendiente){const r=decisionPendiente;decisionPendiente=null;r(!!ok);}
  }

  function raizWorkspace(){
    const f=vscode.workspace.workspaceFolders&&vscode.workspace.workspaceFolders[0];
    return f?f.uri.fsPath:null;
  }

  function carpetaActual(raiz){
    const editor=vscode.window.activeTextEditor||lastEditor;
    if(!editor||editor.document.uri.scheme!=='file')return '';
    const abs=editor.document.uri.fsPath;
    if(!rutaSegura(raiz,path.relative(raiz,abs)))return '';
    return path.relative(raiz,abs).replace(/\\/g,'/');
  }

  async function aplicarCambio(raiz,cambio){
    const abs=rutaSegura(raiz,cambio.ruta);
    if(!abs)throw new Error('Ruta fuera del proyecto o no permitida: '+cambio.ruta);
    const rel=path.relative(raiz,abs).replace(/\\/g,'/');
    const uri=vscode.Uri.file(abs);
    const existe=fs.existsSync(abs);
    if(cambio.buscar===''||!existe){
      if(typeof cambio.reemplazar!=='string'||cambio.reemplazar.trim()===''){
        throw new Error('El modelo no devolvió contenido para '+rel+'.');
      }
      const padre=path.dirname(abs);
      if(!fs.existsSync(padre))await vscode.workspace.fs.createDirectory(vscode.Uri.file(padre));
      await vscode.workspace.fs.writeFile(uri,Buffer.from(cambio.reemplazar,'utf8'));
      return existe?'Archivo escrito: '+rel:'Archivo creado: '+rel;
    }
    let doc;
    try{doc=await vscode.workspace.openTextDocument(uri);}catch{throw new Error('El archivo no existe: '+rel);}
    const norm=s=>String(s).replace(/\r\n/g,'\n');
    let contenido=doc.getText();
    let buscar=cambio.buscar;
    let idx=contenido.indexOf(buscar);
    if(idx<0){contenido=norm(contenido);buscar=norm(buscar);idx=contenido.indexOf(buscar);}
    if(idx<0)throw new Error('No se encontró el texto a cambiar en '+rel+'.');
    const antes=contenido.slice(0,idx);
    const hasta=contenido.slice(0,idx+buscar.length);
    const pos=p=>new vscode.Position(p.split('\n').length-1,p.length-p.lastIndexOf('\n')-1);
    const edit=new vscode.WorkspaceEdit();
    edit.replace(uri,new vscode.Range(pos(antes),pos(hasta)),norm(cambio.reemplazar));
    const ok=await vscode.workspace.applyEdit(edit);
    if(!ok)throw new Error('VS Code no aplicó el cambio en '+rel+'.');
    try{await doc.save();}catch{}
    return 'Cambio aplicado en '+rel;
  }

  function ejecutarBuild(build){
    return new Promise(resolve=>{
      post({type:'build-inicio',comando:build.comando});
      let salida='';
      let p;
      try{p=spawn(build.comando,{cwd:build.cwd,shell:true,windowsHide:true});}
      catch(e){post({type:'build-fin',ok:false,comando:build.comando,texto:'No se pudo iniciar: '+e.message});resolve();return;}
      pendingBuild=p;
      const sumar=d=>{salida+=d.toString();if(salida.length>20000)salida=salida.slice(-20000);};
      p.stdout.on('data',sumar);p.stderr.on('data',sumar);
      const limite=setTimeout(()=>{try{p.kill();}catch{}salida+='\n(Tiempo máximo de 10 minutos agotado)';},600000);
      p.on('error',e=>{clearTimeout(limite);pendingBuild=null;post({type:'build-fin',ok:false,comando:build.comando,texto:'No se pudo ejecutar: '+e.message});resolve();});
      p.on('close',code=>{
        clearTimeout(limite);pendingBuild=null;
        const texto=salida.trim()||'(sin salida)';
        post({type:'build-fin',ok:code===0,comando:build.comando,texto:'Código de salida: '+(code===null?'interrumpido':code)+'\n'+texto});
        resolve();
      });
    });
  }

  async function ejecutarAgente(texto){
    const q=(texto||'').trim();
    if(!q||busy||!panel)return;
    const raiz=raizWorkspace();
    if(!raiz){post({type:'error',text:'Abre una carpeta de proyecto en VS Code para usar el agente.'});return;}
    busy=true;post({type:'busy',busy:true});
    try{
      const archivos=listarArchivos(raiz);
      const activo=carpetaActual(raiz);
      out.appendLine('Tú (agente): '+q);
      const planTexto=await consultar(promptPlan(q,raiz,archivos,activo),220,120000);
      const tareas=parsearPlan(planTexto);
      if(!tareas.length)throw new Error('El modelo no devolvió un plan con tareas. Respuesta: '+planTexto.slice(0,400));
      post({type:'plan',tareas});
      const aprobado=await esperarDecision();
      post({type:'plan-estado',texto:aprobado?'Plan aprobado.':'Plan cancelado. No se tocó ningún archivo.'});
      if(!aprobado)return;
      const mencionados=archivosMencionados(q+' '+tareas.join(' '),archivos,raiz);
      const objetivo=[...new Set([...(activo?[activo]:[]),...mencionados])];
      if(!objetivo.length)objetivo.push(...archivos.slice(0,2));
      let aplicados=0;
      for(let i=0;i<tareas.length;i++){
        post({type:'agent-paso',text:'Tarea '+(i+1)+'/'+tareas.length+': '+tareas[i]});
        let respuesta=await consultar(promptCambios(q,tareas[i],raiz,objetivo,activo,archivos),1200,180000);
        let cambios=parsearCambios(respuesta);
        if(!cambios.length||cambios.some(c=>contenidoDebil(raiz,c))){
          const reintento=await consultar(promptCambios(q,tareas[i],raiz,objetivo,activo,archivos,true),1200,180000);
          const otros=parsearCambios(reintento);
          if(otros.length&&(!cambios.length||otros.every(c=>!contenidoDebil(raiz,c)))){
            respuesta=reintento;
            cambios=otros;
          }
        }
        if(!cambios.length){
          post({type:'agent-aviso',text:'Tarea '+(i+1)+': el modelo no devolvió cambios aplicables. Respuesta: '+respuesta.slice(0,300)});
          continue;
        }
        for(const cambio of cambios){
          const abs=rutaSegura(raiz,cambio.ruta);
          if(!abs){post({type:'agent-aviso',text:'Se omitió una ruta no permitida: '+cambio.ruta});continue;}
          const rel=path.relative(raiz,abs).replace(/\\/g,'/');
          if(/(^|\/)(\.git|node_modules|target|\.freebuff)(\/|$)/.test(rel)){post({type:'agent-aviso',text:'Se omitió una carpeta protegida: '+rel});continue;}
          const esNuevo=!fs.existsSync(abs)||cambio.buscar==='';
          post({type:'propuesta',ruta:rel,antes:cambio.buscar,despues:cambio.reemplazar,esNuevo});
          const ok=await esperarDecision();
          if(!ok){post({type:'propuesta-resultado',ok:false,texto:'Cambio omitido en '+rel});continue;}
          try{
            const r=await aplicarCambio(raiz,{...cambio,ruta:rel});
            aplicados++;
            out.appendLine(r);
            post({type:'propuesta-resultado',ok:true,texto:r});
            if(esNuevo&&!archivos.includes(rel))archivos.push(rel);
            if(!objetivo.includes(rel))objetivo.push(rel);
          }catch(e){post({type:'propuesta-resultado',ok:false,texto:String(e&&e.message||e)});}
        }
      }
      post({type:'agent-paso',text:aplicados?('Cambios aplicados: '+aplicados):'No se aplicaron cambios.'});
      const build=detectarBuild(raiz);
      if(!build){post({type:'agent-aviso',text:'No encontré Cargo.toml ni package.json en la raíz para compilar.'});return;}
      post({type:'build-prompt',comando:build.comando});
      const compilar=await esperarDecision();
      if(!compilar){post({type:'build-fin',ok:false,comando:build.comando,texto:'Compilación no ejecutada.'});return;}
      await ejecutarBuild(build);
    }catch(e){
      const msg=String(e&&e.message||e);
      out.appendLine(msg);
      post({type:'error',text:msg});
    }finally{
      busy=false;post({type:'busy',busy:false});
    }
  }

  function openPanel(){
    if(panel){
      panel.reveal(vscode.ViewColumn.Active,false);
      panel.title=modo==='agent'?'NEXUS AI · Agente':'NEXUS AI';
      if(ready){const ask=pendingAsk?{text:pendingAsk.text,context:pendingAsk.context}:null;pendingAsk=null;post({type:'state',busy,hasModel:hasModel(),mode:modo,ask});}
      return panel;
    }
    ready=false;
    panel=vscode.window.createWebviewPanel('nexus.chat',modo==='agent'?'NEXUS AI · Agente':'NEXUS AI',vscode.ViewColumn.Active,{enableScripts:true,retainContextWhenHidden:true});
    panel.webview.html=page(panel.webview);
    panel.webview.onDidReceiveMessage(message=>{
      if(!panel||!message)return;
      if(message.type==='ready'){
        ready=true;
        const ask=pendingAsk?{text:pendingAsk.text,context:pendingAsk.context}:null;pendingAsk=null;
        post({type:'state',busy,hasModel:hasModel(),mode:modo,ask});
      }else if(message.type==='send'){
        enviar(message.text,message.context);
      }else if(message.type==='agent'){
        ejecutarAgente(message.text);
      }else if(message.type==='plan-decision'||message.type==='edit-decision'||message.type==='build-decision'){
        resolverDecision(message.ok);
      }else if(message.type==='set-mode'){
        if(!busy){
          modo=message.mode==='agent'?'agent':'chat';
          panel.title=modo==='agent'?'NEXUS AI · Agente':'NEXUS AI';
          post({type:'mode',mode:modo});
        }
      }else if(message.type==='new'){
        history=[];pendingAsk=null;
        if(decisionPendiente)resolverDecision(false);
      }
    },null,context.subscriptions);
    panel.onDidDispose(()=>{
      panel=null;ready=false;history=[];pendingAsk=null;
      resolverDecision(false);
      if(pendingChild){try{pendingChild.kill();}catch{}pendingChild=null;}
      if(pendingBuild){try{pendingBuild.kill();}catch{}pendingBuild=null;}
      busy=false;
    },null,context.subscriptions);
    return panel;
  }

  function abrirConModo(m){
    modo=m==='agent'?'agent':'chat';
    openPanel();
  }

  context.subscriptions.push(status,out,{dispose(){clearInterval(timer);if(pendingChild){try{pendingChild.kill();}catch{}}if(pendingBuild){try{pendingBuild.kill();}catch{}}}},
    vscode.window.onDidChangeActiveTextEditor(editor=>{if(editor)lastEditor=editor;}),
    vscode.commands.registerCommand('nexus.chat',()=>{abrirConModo('chat');}),
    vscode.commands.registerCommand('nexus.agente',()=>{abrirConModo('agent');}),
    vscode.commands.registerCommand('nexus.preguntar',async()=>{
      const editor=vscode.window.activeTextEditor||lastEditor;
      if(editor)lastEditor=editor;
      const selection=editor&&!editor.selection.isEmpty?editor.document.getText(editor.selection).slice(0,2500):'';
      const q=await vscode.window.showInputBox({title:'NEXUS AI local',prompt:selection?'Se incluirán hasta 2500 caracteres de tu selección en el modelo local':'Pregunta al modelo local'});
      if(!q||!q.trim())return;
      pendingAsk={text:q.trim(),context:selection};
      abrirConModo('chat');
    })
  );
};
