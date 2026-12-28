'use strict';
const assert=require('node:assert/strict'),https=require('node:https');
process.env.NX_MODULE='test';
process.env.NX_TEST='1';
process.env.NX_WEB='0';
const n=require('./red.cjs');
const local='127.0.0.1';
async function test(){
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

