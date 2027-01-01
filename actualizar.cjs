'use strict';
const fs = require('node:fs'), path = require('node:path'), crypto = require('node:crypto');
const {execFileSync} = require('node:child_process');
const repo = 'Sebitoshi/nexus-ai';
const base = path.dirname(__dirname);
const clave = 'CLAVE_PUBLICA';
function verificar(binario, firma, version) {
  const datos = Buffer.concat([Buffer.from('NEXUS-WINDOWS-' + version + '\n'), binario]);
  return crypto.verify(null, datos, clave, firma);
}
function elegir(releases, actual) {
  let candidato;
  for (const r of releases) {
    if (r.draft) continue;
    for (const a of r.assets) {
      const m = /^Nexus-Setup-([1-9]\d{0,8})\.exe$/.exec(a.name);
      if (!m || +m[1] <= actual || a.state !== 'uploaded') continue;
      const firma = r.assets.find(b=>b.name === a.name+'.sig' && b.state === 'uploaded');
      if (firma) { actual = +m[1]; candidato = {a,firma,version:actual}; }
    }
  }
  return candidato;
}
async function descargar(a, limite) {
  if (!a.browser_download_url.startsWith('https://github.com/'+repo+'/releases/download/') ||
      a.size > limite || a.size < 1) throw Error('asset');
  const r = await fetch(a.browser_download_url,{signal:AbortSignal.timeout(180000)});
  if (!r.ok) throw Error('descarga');
  const data = Buffer.from(await r.arrayBuffer());
  if (data.length !== a.size) throw Error('longitud');
  return data;
}
async function actualizar() {
  const lock = path.join(base,'consulta');
  if (fs.existsSync(lock) && Date.now()-fs.statSync(lock).mtimeMs < 6*3600000) return;
  fs.writeFileSync(lock,'');
  const r = await fetch('https://api.github.com/repos/'+repo+'/releases?per_page=30',
    {signal:AbortSignal.timeout(15000),headers:{'User-Agent':'Nexus-PC'}});
  if (!r.ok) throw Error('catalogo');
  const item = elegir(await r.json(), Number(process.argv[2]));
  if (!item) return;
  const firma = await descargar(item.firma,64);
  const data = await descargar(item.a, 350*1024*1024);
  if (!verificar(data,firma,item.version)) throw Error('firma');
  const fichero = path.join(base,crypto.randomUUID()+'.exe');
  fs.writeFileSync(fichero,data,{flag:'wx'});
  try { execFileSync(fichero,['--actualizar'], {windowsHide:true}); }
  finally {fs.unlinkSync(fichero);}
}
if (require.main === module) actualizar().catch(e=>{
  fs.appendFileSync(path.join(base,'actualizaciones.log'),new Date().toISOString()+' '+(/^(asset|descarga|longitud|catalogo|firma)$/.test(e.message)?e.message:'red o instalacion')+'\n');
});
module.exports = {elegir,verificar};
