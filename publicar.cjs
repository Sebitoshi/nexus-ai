// Ejecutar desde la raíz con node publicar.cjs [--publicar].
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const assert = require('node:assert/strict');
const {execFileSync} = require('node:child_process');
const {elegir} = require('./actualizar.cjs');
const repo = 'Sebitoshi/nexus-ai';
const api = 'https://api.github.com/repos/'+repo;
const xml = fs.readFileSync('android/AndroidManifest.xml','utf8');
const code = Number(xml.match(/versionCode="(\d+)"/)[1]);
const tag = 'v'+xml.match(/versionName="([\w.-]+)"/)[1];
const setup = 'Nexus-Setup-'+code+'.exe';
const apk = 'Nexus-Mobile-'+code+'.apk';
const assets = [apk,setup,setup+'.sig'];
function run(cmd,...args) {
    execFileSync(cmd,args,{stdio:'inherit',windowsHide:true});
}
function probar() {
    const r = [{assets:assets.map(name=>({name,state:'uploaded'}))}];
    assert.equal(elegir(r,code-1).version,code);
    assert.equal(elegir(r,code),undefined);
    assert.equal(elegir([{draft:true,assets:r[0].assets}],0),undefined);
    assert.equal(elegir([{assets:r[0].assets.slice(0,2)}],0),undefined);
    for (const [,js] of fs.readFileSync('crates/nexus-ui/ui/movil.html','utf8').matchAll(/<script>([\s\S]*?)<\/script>/g))
        new (require('node:vm').Script)(js);
    process.env.NX_OPENSSL = 'C:\\Program Files\\Git\\usr\\bin\\openssl.exe';
    process.env.NX_TOOLS = path.resolve('target/debug/nexus-runtime');
    run('cargo','fmt','--all','--check');
    for (const cmd of ['check','clippy','test']) run('cargo',cmd,'--workspace','--locked','--all-targets');
    run(process.execPath,'crates/nexus-platform/src/red.test.cjs','--pair');
    run('cargo','build','--locked','-p','nexus-app','-p','nexus-editor');
    for (const script of ['android/build.ps1','empaquetar.ps1'])
        run('powershell.exe','-NoProfile','-ExecutionPolicy','Bypass','-File',script);
}
async function publicar() {
    const token = process.env.GH_TOKEN || process.env.GITHUB_TOKEN ||
        execFileSync('gh',['auth','token','--hostname','github.com'],{encoding:'utf8',windowsHide:true}).trim();
    const headers = {Authorization:'Bearer '+token,'User-Agent':'Nexus-Publicador'};
    async function enviar(url,method,body) {
        const bin = Buffer.isBuffer(body);
        const r = await fetch(url,{method,redirect:'error',signal:AbortSignal.timeout(300000),
            headers:{...headers,'Content-Type':bin?'application/octet-stream':'application/json'},
            body:bin?body:JSON.stringify(body)});
        if (!r.ok) throw Error(method+' HTTP '+r.status);
        return r.json();
    }
    const git = (...args)=>execFileSync('git',args,{encoding:'utf8'}).trim();
    const head = git('rev-parse','HEAD');
    assert.equal(git('status','--porcelain'),'','Hay cambios locales sin confirmar.');
    assert.equal((await enviar(api+'/commits/main','GET')).sha,head,'Sincroniza main antes de publicar.');
    const releases = await enviar(api+'/releases?per_page=100','GET');
    assert(!releases.some(r=>r.tag_name===tag || r.assets.some(a=>assets.includes(a.name))),
        'Ya hay una publicación o borrador para esta versión. No se reemplazó.');
    const draft = await enviar(api+'/releases','POST',{tag_name:tag,name:'NEXUS AI · '+tag,
        target_commitish:head,prerelease:tag.includes('-'),draft:true,
        body:'Android ARM64 y Windows x64. Descarga el APK o el instalador EXE. El actualizador de Windows usa el archivo .sig.'});
    for (const file of assets) {
        const data = fs.readFileSync(path.join('target',file));
        const url = 'https://uploads.github.com/repos/'+repo+'/releases/'+draft.id+'/assets?name='+file;
        const obj = await enviar(url,'POST',data);
        assert.equal(obj.size,data.length);
        assert.equal(obj.digest,'sha256:'+crypto.createHash('sha256').update(data).digest('hex'));
    }
    const release = await enviar(api+'/releases/'+draft.id,'PATCH',{draft:false});
    console.log(release.html_url);
}
async function main(){
    probar();
    if(process.argv.includes('--publicar')) await publicar();
    else console.log('Paquetes verificados en target. Sin publicación.');
}
main().catch(e=>{console.error(e.message);process.exitCode=1;});
