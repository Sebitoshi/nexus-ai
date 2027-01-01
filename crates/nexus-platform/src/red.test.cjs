'use strict';
const assert=require('node:assert/strict'),https=require('node:https');
process.env.NX_MODULE='test';
process.env.NX_TEST='1';
process.env.NX_WEB='0';
const fs=require('node:fs'),os=require('node:os'),path=require('node:path');
process.env.NX_TEST_STORE=fs.mkdtempSync(path.join(os.tmpdir(),'nexus-pair-test-'));
process.on('exit',()=>fs.rmSync(process.env.NX_TEST_STORE,{force:true,recursive:true}));
const n=require('./red.cjs');
const local='127.0.0.1';
async function pairing(){
  // Dos mensajes de arranque no deben abortar el puente antes del diagnóstico.
  const bridge=require('node:child_process').spawnSync(process.execPath,[require.resolve('./red.cjs')],{
    env:{...process.env,NX_MODULE:'',NX_REMOTE:local,NX_REMOTE_KEY:'demo',NX_REMOTE_PIN:''},
    input:'\n\0\n\0',encoding:'utf8',timeout:5000
  });
  assert.equal(bridge.status,0,bridge.stderr);
  assert.match(bridge.stdout,/huella/);
  const host=await n.serve(local,0,__filename,[], '');
  const port=host.server.address().port;
  const pin=new (require('node:crypto').X509Certificate)(host.cert).fingerprint256.replaceAll(':','');
  const pair=id=>n.remoteRequest(local,port,pin,'/pair',{'X-Nexus-Id':id});
  const id=n.digest('a'.repeat(24));
  try{
    assert.equal((await pair('invalid')).status,400);
    assert.equal((await pair(id)).status,202);
    assert.equal((await pair(n.digest('b'))).status,429);
    host.decide('allow','wrong');
    assert.equal((await pair(id)).status,202);
    host.decide('deny',n.digest(pin+id).slice(0,10));
    assert.equal((await pair(id)).status,403);
    await assert.rejects(n.remoteRequest(local,port,'wrong','/chat',{},{}));
    await assert.rejects(n.connectPeer(local,port,()=>{},true),/Sin permiso/);
    const denied=[];
    await assert.rejects(n.connectPeer(local,port,line=>{
      denied.push(line);
      host.decide('deny',line.match(/código ([0-9A-F]{10})/)[1]);
    }),/rechazó/);
    assert.equal(denied.length,1);
    const notifications=[];
    const pending=n.connectPeer(local,port,line=>notifications.push(line));
    while(!notifications.length)await new Promise(r=>setTimeout(r,10));
    assert.match(notifications[0],/Acepta en el equipo anfitrión/);
    const code=notifications[0].match(/código ([0-9A-F]{10})/)[1];
    const timer=setInterval(()=>host.decide('allow',code),50);
    const peer=await pending.finally(()=>clearInterval(timer));
    assert(notifications.at(-1).includes(path.basename(__filename)));
    host.motor.ask=async()=>({text:'demo'});
    assert.equal((await peer.chat({q:'hola',history:[]})).text,'demo');
    const direct=await n.connectKey(local,port,pin,host.code,()=>{});
    assert.equal((await direct.chat({q:'hola',history:[]})).text,'demo');
    await assert.rejects(n.connectKey(local,port,'0'.repeat(64),host.code,()=>{}),/huella/);
    await assert.rejects(n.connectKey(local,port,pin,'x'.repeat(24),()=>{}),/Clave/);
    const stored=fs.readFileSync(path.join(process.env.NX_TEST_STORE,pin+'.token'),'utf8');
    assert(!n.permissions(pin,()=>{}).valid('Bearer '+stored));
    const again=[];
    const waiting=n.connectPeer(local,port,line=>again.push(line));
    while(!again.length)await new Promise(r=>setTimeout(r,10));
    const next=again[0].match(/código ([0-9A-F]{10})/)[1];
    assert.notEqual(next,code);
    const grant=setInterval(()=>host.decide('allow',next),50);
    const second=await waiting.finally(()=>clearInterval(grant));
    assert.match((await peer.chat({q:'hola',history:[]})).error,/retirado/);
    assert.equal((await second.chat({q:'hola',history:[]})).text,'demo');
    const startup=[];
    const auto=await n.connectPeer(local,port,line=>startup.push(line),true);
    assert.equal(startup.length,1);
    assert.match(startup[0],/^READY\|/);
    assert.equal((await auto.chat({q:'hola',history:[]})).text,'demo');
    host.decide('revoke');
    await assert.rejects(n.connectPeer(local,port,()=>{},true),/Permiso retirado/);
    assert(!n.permissions(pin,()=>{}).valid('Bearer '+stored));
    assert.match((await second.chat({q:'hola',history:[]})).error,/retirado/);
    console.log('OK: HTTPS, rechazo, aceptación, chat simulado, reconexión y revocación');
  }finally{host.server.close();}
}
async function test(){
  if(process.argv[2]==='--pair')return pairing();
  const h=n.messages({q:'2',history:[['1','uno']]},[]);
  assert.equal(h[1].content,'1');
  assert.equal(n.messages({q:'2',history:[]},[]).length,2);
  const server=await n.worker(local,0);
  const worker=[...n.children][0];
  const host=await n.serve(local,0,process.argv[2],[server.pairing],'<p>NEXUS</p>');
  function query(key){
    return new Promise((resolve,reject)=>{
      const req=https.request({hostname:local,port:host.server.address().port,path:'/chat',method:'POST',ca:host.cert,headers:{authorization:'Bearer '+key}},r=>{
        let text='';r.on('data',c=>text+=c);r.on('end',()=>resolve([r.statusCode,JSON.parse(text)]));
      });
      req.on('error',reject);
      req.end(JSON.stringify({q:'Once upon a time',history:[]}));
    });
  }
  assert.equal((await query('denegado'))[0],403);
  const a=await query(host.code);
  console.log('primera',a[0],a[1].distributed,a[1].error);
  assert.equal(a[1].distributed,true);
  worker.kill();
  await new Promise(r=>setTimeout(r,500));
  const b=await query(host.code);
  console.log('recuperación',b[0],b[1].recovered,b[1].error);
  assert.equal(b[1].recovered,true);
}
test().then(()=>n.stop()).catch(e=>{console.error(e);for(const c of n.children)c.kill();process.exit(1)});

