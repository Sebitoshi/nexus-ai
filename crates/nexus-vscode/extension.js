const vscode=require('vscode'),fs=require('node:fs'),path=require('node:path');
const {execFile}=require('node:child_process');
exports.activate=context=>{
  const exe=path.join(context.extensionPath,'nexus-ai.exe');
  const out=vscode.window.createOutputChannel('NEXUS AI');
  const status=vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right,20);
  const model=path.join(process.env.APPDATA,'nexus-ai','modelos','seleccion.txt');
  const refresh=()=>{status.text=fs.existsSync(model)?'$(comment-discussion) NEXUS AI':'$(warning) NEXUS sin modelo'};
  status.command='nexus.preguntar';status.tooltip='Pregunta local con la selección actual';refresh();status.show();
  const timer=setInterval(refresh,10000);
  let busy=false;
  context.subscriptions.push(status,out,{dispose(){clearInterval(timer)}},vscode.commands.registerCommand(status.command,async()=>{
    if(busy)return;
    const editor=vscode.window.activeTextEditor;
    const selection=editor&&!editor.selection.isEmpty?editor.document.getText(editor.selection):'';
    const q=await vscode.window.showInputBox({title:'NEXUS AI local',prompt:selection?'Se incluirán hasta 2500 caracteres de tu selección en el modelo local':'Pregunta al modelo local'});
    if(!q?.trim()||busy)return;
    busy=true;out.show(true);out.appendLine('Generando…');
    const child=execFile(exe,['--consulta'],{windowsHide:true,timeout:180000,encoding:'utf8'},(error,stdout,stderr)=>{
      busy=false;out.appendLine(error?stderr.trim().split('\n').pop()||'Abre NEXUS y activa un modelo.':stdout.trim());
    });
    child.stdin.on('error',()=>{});child.stdin.end(q+'\n'+selection.slice(0,2500));
  }));
};
