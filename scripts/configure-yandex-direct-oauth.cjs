'use strict';
// Run from a local macOS Terminal. The hidden input goes only through a pipe
// in memory to the existing Keychain adapter, not shell arguments or files.
const {spawnSync}=require('node:child_process');
const {createService}=require('../yandex-webmaster.cjs');

async function main(){
  if(process.platform!=='darwin'||!process.stdin.isTTY||!process.stderr.isTTY||process.argv.length!==2){
    throw Error('Запустите без аргументов в локальном Терминале macOS.');
  }
  const input=spawnSync('/bin/bash',['--noprofile','--norc','-c',
    'printf "%s" "Client Secret приложения Директа …ba56e: " >/dev/tty\nIFS= read -r -s direct_input </dev/tty || exit 1\nprintf "\\n" >/dev/tty\nprintf "%s" "$direct_input"'],
    {env:{},stdio:['ignore','pipe','ignore'],maxBuffer:4096,encoding:'utf8'});
  if(input.error||input.status!==0)throw Error('Ввод отменён. Ничего не сохранено.');
  try{await createService().setDirectClientSecret(input.stdout);}
  catch(error){
    if(error.code==='invalid_direct_client_secret')throw Error('Проверьте значение Client Secret и повторите ввод.');
    throw Error('Связка ключей macOS не подтвердила запись. Разблокируйте её и повторите ввод.');
  }
  console.log('Client Secret Директа сохранён в Связке ключей macOS.');
}

main().catch(error=>{console.error(error.message);process.exitCode=1;});
