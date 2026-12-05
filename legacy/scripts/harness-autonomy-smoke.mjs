// Только синтетические копии Harness. Без модели, браузера и реальных данных.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import assert from 'node:assert/strict';
import { spawnSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const helper = '.agents/skills/guru-deliver/scripts/harness.cjs';
const box = fs.mkdtempSync(path.join(os.tmpdir(), 'guru-autonomy-test-'));
const results = [];
const write = (dir, rel, value) => {
  fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
  fs.writeFileSync(path.join(dir, rel), value);
};
const load = (dir, rel) => fs.readFileSync(path.join(dir, rel), 'utf8');
const json = (dir, rel) => JSON.parse(load(dir, rel));
const ok = (label, test) => { assert.ok(test, label); results.push(label); console.log('PASS ' + label); };
const cli = (dir, args, expected = 0, env = {}) => {
  const r = spawnSync(process.execPath, [helper, ...args], {
    cwd: dir, encoding: 'utf8', timeout: 60000, env: { ...process.env, ...env, LIVE_RELOAD: '0' },
  });
  assert.equal(r.status, expected, `${args.join(' ')}\n${r.stdout}${r.stderr}\nEvidence: ${box}`);
  return r;
};
const original = `// Previous uncommitted user work must survive.
module.exports = (state, price) => {
  const next = structuredClone(state);
  next.gate0.products[0].price = price;
  for (const gate of [next.gate1, next.gate8]) {
    const item = gate.items.find(x => x.product_id === next.gate0.products[0].id);
    item.price = 10;
  }
  return next;
};
`;
const probe = `import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import fs from 'node:fs';
const require = createRequire(import.meta.url);
const propagate = require('../flow.cjs');
const state = {
  id: 'workspace-1', custom: { manual: 'keep' },
  gate0: { products: [{ id: 'p1', name: 'Same', price: 10 }, { id: 'p2', name: 'Same', price: 99 }] },
  gate1: { items: [{ id: 'row1', product_id: 'p1', price: 10, manual: 'text' }, { id: 'row2', product_id: 'p2', price: 99 }], dependsOn: ['gate0'] },
  gate8: { items: [{ id: 'unit1', product_id: 'p1', price: 10, manual: 7 }, { id: 'unit2', product_id: 'p2', price: 99 }], dependsOn: ['gate1'] }
};
const saved = structuredClone(state);
let actual = state;
for (const price of [20, 20, 35]) {
  actual = propagate(actual, price);
  const expected = structuredClone(saved);
  expected.gate0.products[0].price = price;
  expected.gate1.items[0].price = price;
  expected.gate8.items[0].price = price;
  assert.deepEqual(actual, expected);
}
assert.deepEqual(state, saved);
const counter = new URL('../.guru-baseline/runs', import.meta.url);
const count = fs.existsSync(counter) ? Number(fs.readFileSync(counter)) : 0;
fs.writeFileSync(counter, String(count + 1));
console.log('PASS synthetic Gate0 -> Gate1 -> Gate8: IDs, links, manual fields, repeat, immutable input');
`;
const seed = (name, files = ['flow.cjs'], before) => {
  const dir = path.join(box, name);
  for (const rel of [helper, '.claude/hooks/baseline.cjs', '.claude/hooks/quick-checks.cjs',
    'AGENTS.md', 'CLAUDE.md', '.agents/skills/guru-deliver/SKILL.md',
    'docs/agent/TASK.md', 'docs/agent/STATE.md', 'docs/agent/BACKLOG.md']) write(dir, rel, fs.readFileSync(path.join(root, rel)));
  write(dir, 'flow.cjs', original);
  write(dir, 'view.cjs', "// Previous view work\nmodule.exports = 'before';\n");
  write(dir, 'foreign.cjs', '// unrelated uncommitted content\n');
  write(dir, 'local-dev-server.js', "require('node:http').createServer((q,s)=>s.end('synthetic')).listen(0,'127.0.0.1',()=>console.log('ready'));\n");
  write(dir, 'scripts/probe-smoke.mjs', probe);
  write(dir, 'scripts/check-interface-color-policy.mjs', "console.log('PASS synthetic color policy');\n");
  write(dir, 'package.json', '{"name":"synthetic-harness-fixture","private":true}\n');
  for (const rel of ['.env.synthetic', 'workspace-export.json', 'projects.json', 'scripts/private.json', 'data/private.json', 'artifacts/private.json', '.guru-backups/private.json', 'node_modules/private.json']) write(dir, rel, 'SYNTHETIC excluded sentinel\n');
  before?.(dir);
  cli(dir, ['stage', name, ...files]);
  const stage = json(dir, `.guru-baseline/${name}/stage`).box;
  return { dir, stage, name, files };
};
const fix = (c) => write(c.stage, 'flow.cjs', original.replace('item.price = 10', 'item.price = price'));
const check = (c, status = 0) => cli(c.stage, ['check', c.name, ...c.files, '--test=scripts/probe-smoke.mjs'], status);
// Hermetic default origin: a real server on localhost:3000 must not decide synthetic cases.
const closedOrigin = await (async () => { const s = (await import('node:net')).createServer();
  await new Promise(r => s.listen(0, '127.0.0.1', r)); const port = s.address().port; await new Promise(r => s.close(r));
  return 'http://127.0.0.1:' + port; })();
const apply = (c, status = 0, env) => cli(c.dir, ['apply', c.name, '--runtime-origin=' + closedOrigin], status, env);
const unchanged = (c) => load(c.dir, 'flow.cjs') === original;

try {

  const require=createRequire(import.meta.url),runtime=require(path.join(root,helper));
  ok('both allowed origin aliases of the same GURU server are held',runtime.runtimeTargetMatches({type:'page',url:'http://localhost:3000/'},'http://127.0.0.1:3000')&&runtime.runtimeTargetMatches({type:'page',url:'http://127.0.0.1:3000/'},'http://localhost:3000')&&!runtime.runtimeTargetMatches({type:'page',url:'http://localhost:3001/'},'http://localhost:3000'));
  const owner={origin:'http://localhost:3000',projectId:'same-project',target:{browserContextId:'one'}};
  assert.throws(()=>runtime.assertDistinctRuntimeProjects([owner,owner]),/нескольких вкладках/);
  runtime.assertDistinctRuntimeProjects([owner,{...owner,target:{browserContextId:'two'}}]);
  ok('duplicate project ownership is rejected before any save, separate browser storage stays independent',true);
  runtime.assertDistinctRuntimeProjects([{origin:'http://localhost:3000',projectId:null,target:{}}]);
  ok('launcher requires no invented active project',true);
  const nativeMain='/Applications/Claude.app/Contents/MacOS/Claude';
  ok('known unrelated native main is recognized without trusting cwd alone',runtime.unrelatedNativeHost(nativeMain,[],false));
  ok('Code Helper embedded Node/eval and target-port/native source runners cannot bypass runtime guard',!runtime.unrelatedNativeHost('/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Plugin).app/Contents/MacOS/Code Helper (Plugin) -e server',[],false)&&!runtime.unrelatedNativeHost(nativeMain+' -e server',[],false)&&!runtime.unrelatedNativeHost(nativeMain,[],true)&&!runtime.unrelatedNativeHost(nativeMain,[path.join(root,'app.js')],false));
  const claudeCli=path.join(os.homedir(),'Library/Application Support/Claude/claude-code/2.1.325/75357a815060/claude.app/Contents/MacOS/claude');
  ok('installed Claude Code CLI with cwd in root is not a GURU runtime unless it holds the GURU port',
    runtime.claudeCodeHost(claudeCli+' --output-format stream-json --add-dir '+root,false)&&runtime.claudeCodeHost(claudeCli,false)&&
    !runtime.claudeCodeHost(claudeCli,true)&&!runtime.claudeCodeHost(claudeCli+'-shim',false)&&
    !runtime.claudeCodeHost(path.join(os.homedir(),'Library/Application Support/Claude/claude-code/2.1.325/node')+' local-dev-server.js',false)&&
    !runtime.claudeCodeHost('/usr/local/bin/node '+claudeCli,false)&&!runtime.claudeCodeHost('/tmp/Library/Application Support/Claude/claude-code/2.1.325/75357a815060/claude.app/Contents/MacOS/claude',false)&&!runtime.claudeCodeHost(path.join(os.homedir(),'Library/Application Support/Claude/claude-code/2.1.325/claude'),false));
  const contract=runtime.runtimeContract();
  const managed=fs.readFileSync(path.join(root,'scripts/workspace-managed-reload-smoke.mjs'),'utf8');
  const environmentSource=managed.slice(managed.indexOf('const app='),managed.indexOf('let checks=0;')).replace("new URL('../app.js',import.meta.url)",JSON.stringify(path.join(root,'app.js')));
  const environment=vm.runInNewContext(environmentSource+';environment',{fs,vm,assert,process,URL,Date,Promise,setTimeout,clearTimeout,console});
  const liveEnvironment=big=>{const e=environment(false);if(big){e.run('guruWorkspaceIdbMode.add(activeProjectId)');e.store.set('db:synthetic',JSON.stringify(e.ctx.state));}e.ctx.GURU_BUILD_INFO={version:contract.build};return e;};
  const tick=async()=>{for(let n=0;n<40;n++)await Promise.resolve();};
  const launcher=liveEnvironment(false);launcher.ctx.activeProjectId=null;launcher.ctx.state=null;const launcherLease=await launcher.run(runtime.runtimeExpression(contract));ok('clean launcher is admitted without writing or closing',launcherLease.check()&&launcher.ctx.reloads===0);launcher.ctx._guruTabDirty=true;assert.equal(launcherLease.check(),false);await assert.rejects(launcher.run(runtime.runtimeExpression(contract)),/незавершённую запись/);
  const durable=liveEnvironment(false);durable.edit('last');
  const session=await durable.run(runtime.runtimeExpression(contract));
  ok('live apply uses production queue and confirms durable latest snapshot before admitting open tab',session.check()&&JSON.parse(durable.store.get('workspace:synthetic')).note==='last'&&durable.ctx.reloads===0);
  durable.ctx.state.note='new-without-dirty-flag';
  ok('unchanged dirty flag cannot preserve stale confirmation',!session.check());session.release();
  ok('runtime lease releases only update mutex without closing or reloading page',durable.run('guruReloadAfterSavePending')===false&&durable.ctx.reloads===0);
  const lost=liveEnvironment(false);lost.edit('not-written');lost.ctx._guruTabDirty=false;lost.ctx.localStorage.setItem=()=>{};
  await assert.rejects(lost.run(runtime.runtimeExpression(contract)),/durable snapshot/);
  ok('false dirty plus successful-looking queue without durable bytes is rejected',lost.run('guruReloadAfterSavePending')===false&&JSON.parse(lost.store.get('workspace:synthetic')).note==='old');
  const pending=liveEnvironment(true);pending.edit('latest-idb');pending.ctx._guruTabDirty=false;
  let admitted=false;const admission=pending.run(runtime.runtimeExpression(contract)).then(s=>{admitted=true;return s;});await tick();
  ok('open project with false dirty still waits for unfinished latest IndexedDB write',!admitted&&pending.pending.length>0);
  while(pending.pending.length){pending.pending.shift()();await tick();}
  const committed=await admission;ok('completed latest IndexedDB transaction and readback admit open project',committed.check()&&JSON.parse(pending.store.get('db:synthetic')).note==='latest-idb');committed.release();
  const newer=liveEnvironment(true);newer.edit('earlier');const stale=newer.run(runtime.runtimeExpression(contract));await tick();newer.edit('newest');
  while(newer.pending.length){newer.pending.shift()();await tick();}
  await assert.rejects(stale,/запись не подтверждена/);ok('new edit invalidates in-flight commit admission and releases mutex',newer.run('guruReloadAfterSavePending')===false&&newer.ctx.reloads===0);
  const outdated=liveEnvironment(false);outdated.ctx.GURU_BUILD_INFO.version='other';await assert.rejects(outdated.run(runtime.runtimeExpression(contract)),/другую сборку/);
  const spoof=liveEnvironment(false);spoof.ctx.guruQueueWorkspaceSave=async()=>true;await assert.rejects(spoof.run(runtime.runtimeExpression(contract)),/save contract отличается/);
  ok('outdated build and replaced save implementation cannot approve apply',true);
  const legacy = cli(root, ['selftest']);
  ok('existing baseline/restore/selftest retained: 15 PASS', legacy.stdout.includes('15 PASS, 0 FAIL'));

  const c = seed('full-cycle');
  ok('stage omits arbitrary JSON/exports, secrets, user data, backups, artifacts and dependencies',
    ['.env.synthetic', 'workspace-export.json', 'projects.json', 'scripts/private.json', 'data', 'artifacts', '.guru-backups', 'node_modules'].every((f) => !fs.existsSync(path.join(c.stage, f))) && fs.existsSync(path.join(c.stage, 'package.json')));
  check(c, 1); apply(c, 1);
  ok('defect -> failing semantic check -> apply refused without writes', unchanged(c));
  fix(c); check(c);
  const cached = check(c);
  ok('identical inputs reuse PASS without rerunning tests', /PASS reused/.test(cached.stdout) && load(c.stage, '.guru-baseline/runs') === '1');
  apply(c);
  ok('verified code applied to working fixture with IDs and dependent Gates preserved',
    load(c.dir, 'flow.cjs') === load(c.stage, 'flow.cjs') && /PASS reused/.test(cli(c.dir, ['check', c.name, ...c.files, '--test=scripts/probe-smoke.mjs']).stdout));
  ok('original dirty content and unrelated work preserved',
    load(c.dir, 'foreign.cjs') === '// unrelated uncommitted content\n' &&
    json(c.dir, `.guru-baseline/${c.name}/manifest`).files['flow.cjs'].existed);

  for (const [name, mutate, recheck = false] of [
    ['working-conflict', (t) => write(t.dir, 'flow.cjs', '// independent later edit\n')],
    ['working-dependency', (t) => write(t.dir, 'foreign.cjs', '// changed dependency\n')],
    ['working-new-source', (t) => write(t.dir, 'new.cjs', '// later source\n')],
    ['stale-candidate', (t) => write(t.stage, 'flow.cjs', load(t.stage, 'flow.cjs') + '// after PASS\n')],
    ['stale-test', (t) => write(t.stage, 'scripts/probe-smoke.mjs', probe + '// after PASS\n')],
    ['extra-stage-edit', (t) => write(t.stage, 'foreign.cjs', '// extra edit\n'), true],
    ['candidate-symlink', (t) => { fs.unlinkSync(path.join(t.stage, 'flow.cjs')); fs.symlinkSync(path.join(t.dir, 'flow.cjs'), path.join(t.stage, 'flow.cjs')); }],
    ['working-symlink', (t) => { fs.unlinkSync(path.join(t.dir, 'flow.cjs')); fs.symlinkSync(path.join(t.dir, 'foreign.cjs'), path.join(t.dir, 'flow.cjs')); }],
  ]) {
    const t = seed(name); fix(t); check(t); mutate(t);
    if (recheck) check(t);
    const before = load(t.dir, 'flow.cjs');
    apply(t, 1);
    ok(`${name} blocks transfer before writes`, load(t.dir, 'flow.cjs') === before);
  }

  const syntax = seed('syntax-only'); fix(syntax);
  cli(syntax.stage, ['check', syntax.name, ...syntax.files]); apply(syntax, 1);
  ok('syntax-only success cannot authorize automatic application', unchanged(syntax));
  const envCase = seed('env-failure'); fix(envCase);
  write(envCase.stage, 'scripts/probe-smoke.mjs', "throw new Error('ECONNREFUSED synthetic');\n");
  check(envCase, 1); apply(envCase, 1);
  ok('environment failure is recorded as failed verification', json(envCase.stage, `.guru-baseline/${envCase.name}/verification`).status === 'fail' && unchanged(envCase));
  const mutation = seed('test-mutates-source'); fix(mutation);
  write(mutation.stage, 'scripts/probe-smoke.mjs', probe + "fs.writeFileSync(new URL('../foreign.cjs', import.meta.url), '// mutated by test\\n');\n");
  check(mutation, 1); apply(mutation, 1);
  ok('test side effect on dependency invalidates PASS', unchanged(mutation));

  const missing = seed('missing-required', ['app.js']); fix(missing);
  write(missing.stage, 'app.js', '// synthetic runtime\n');
  const missingCheck = check(missing, 1); apply(missing, 1);
  ok('missing mandatory selected tests fail instead of disappearing', /MODULE_NOT_FOUND/.test(missingCheck.stdout) && unchanged(missing));
  const bootstrap = seed('baseline-bootstrap', ['.claude/hooks/baseline.cjs']);
  const refusedBootstrap = apply(bootstrap, 1);
  ok('baseline restore engine cannot overwrite itself through apply', /baseline\/restore/.test(refusedBootstrap.stderr));

  for (const [name, conflict] of [['write-failure', false], ['rollback-conflict', true]]) {
    const t = seed(name, ['flow.cjs', 'view.cjs']); fix(t);
    write(t.stage, 'view.cjs', "// Previous view work\nmodule.exports = 'after';\n"); check(t);
    const fault = path.join(t.dir, '.guru-baseline/fault.cjs');
    write(t.dir, '.guru-baseline/fault.cjs', `const fs = require('node:fs'); const rename = fs.renameSync;
fs.renameSync = function(a,b) {
  if (b.endsWith('/view.cjs')) {
    ${conflict ? `fs.writeFileSync(${JSON.stringify(path.join(t.dir, 'flow.cjs'))}, '// independent during failure\\n');` : ''}
    throw new Error('synthetic rename failure');
  }
  return rename.apply(this, arguments);
};\n`);
    apply(t, 1, { NODE_OPTIONS: `--require=${fault}` });
    const report = json(t.dir, `.guru-baseline/${t.name}/application`);
    ok(`${name}: verified rollback restores only own version and preserves independent edit`,
      load(t.dir, 'flow.cjs') === (conflict ? '// independent during failure\n' : original) &&
      load(t.dir, 'view.cjs').includes("'before'") && report.recovery[0].status === (conflict ? 'blocked' : 'restored-or-new-preserved'));
  }
  const prep = seed('prepare-failure', ['flow.cjs', 'view.cjs']); fix(prep);
  write(prep.stage, 'view.cjs', '// updated\n'); check(prep);
  write(prep.dir, 'view.cjs.guru-pending', 'earlier independent temporary file\n'); apply(prep, 1);
  ok('failure preparing second file leaves both originals and earlier temp intact', unchanged(prep) && load(prep.dir, 'view.cjs').includes("'before'") && load(prep.dir, 'view.cjs.guru-pending').startsWith('earlier independent'));

  const live = seed('live-server', ['flow.cjs', 'ui.js']); fix(live);
  write(live.stage, 'ui.js', '// new synthetic runtime\n'); check(live);
  for (const mode of ['working cwd', 'relative argv from parent cwd', 'renamed symlink', 'unidentified inline Node']) {
    const cwd = mode === 'working cwd' ? live.dir : path.dirname(live.dir);
    let script = path.relative(cwd, path.join(live.dir, 'local-dev-server.js'));
    if (mode === 'renamed symlink') {
      script = path.join(cwd, 'renamed-guru.cjs');
      fs.symlinkSync(path.join(live.dir, 'local-dev-server.js'), script);
    }
    const args = mode === 'unidentified inline Node'
      ? ['-e', "require('node:http').createServer((q,s)=>s.end('synthetic')).listen(0,'127.0.0.1',()=>console.log('ready'))"] : [script];
    const server = spawn(process.execPath, args, { cwd, stdio: ['ignore', 'pipe', 'pipe'] });
    let serverError = '';
    server.stderr.on('data', (chunk) => { serverError += chunk; });
    try {
      await Promise.race([once(server.stdout, 'data'), once(server, 'exit').then(([code]) => { throw new Error('synthetic listener failed: ' + code + '\n' + serverError); })]);
      const blocked = apply(live, 1);
      ok(`actual listener ${mode} blocks all runtime writes without stopping it`,
        (mode === 'unidentified inline Node' ? /Node-runtime.*не идентифицирован/.test(blocked.stderr) : /активный рабочий сервер/.test(blocked.stderr)) && unchanged(live) && server.exitCode === null);
    } finally { if (server.exitCode === null && server.signalCode === null) { server.kill(); await once(server, 'exit'); } }
  }
  { // A server of another root on the target origin (the real :3000 case) is never treated as absent.
    write(box, 'foreign-root/server.cjs', "const s=require('node:http').createServer((q,r)=>r.end('foreign'));s.listen(0,'127.0.0.1',()=>console.log(s.address().port));\n");
    const foreign = spawn(process.execPath, [path.join(box, 'foreign-root/server.cjs')], { cwd: path.join(box, 'foreign-root'), stdio: ['ignore', 'pipe', 'inherit'] });
    try { const [port] = await once(foreign.stdout, 'data');
      const blocked = cli(live.dir, ['apply', live.name, '--runtime-origin=http://127.0.0.1:' + String(port).trim()], 1);
      ok('foreign server answering on target origin blocks all writes', /listener не виден|процесса \d+ не доказано/.test(blocked.stderr) && unchanged(live) && !fs.existsSync(path.join(live.dir, 'ui.js')));
    } finally { if (foreign.exitCode === null) { foreign.kill(); await once(foreign, 'exit'); } }
  }
  apply(live);
  ok('runtime apply succeeds after test-owned server stops; new file registered', fs.existsSync(path.join(live.dir, 'ui.js')) && json(live.dir, `.guru-baseline/${live.name}/manifest`).files['ui.js'].existed === false);

  const lifecycle=seed('server-lifecycle');const net=await import('node:net');const reserve=net.createServer();await new Promise(r=>reserve.listen(0,'127.0.0.1',r));const port=reserve.address().port;await new Promise(r=>reserve.close(r));
  write(lifecycle.dir,'scripts/build-version.cjs',"exports.currentBuildVersion=()=> 'synthetic-build';\n");
  write(lifecycle.dir,'local-dev-server.js',"require('node:http').createServer((q,s)=>s.end('synthetic-build')).listen(Number(process.env.PORT),'127.0.0.1');\n");
  const life=createRequire(import.meta.url)(path.join(lifecycle.dir,helper));let lifePid;
  try{const one=await life.ensureServer(path.join(lifecycle.dir,'.guru-baseline',lifecycle.name),'http://127.0.0.1:'+port);lifePid=Number(spawnSync('lsof',['-tiTCP:'+port,'-sTCP:LISTEN'],{encoding:'utf8'}).stdout.trim());const two=await life.ensureServer(path.join(lifecycle.dir,'.guru-baseline',lifecycle.name),'http://127.0.0.1:'+port);ok('stopped existing server is restored once and active server is reused',one.restarted&&!two.restarted&&lifePid>0);process.kill(lifePid);await new Promise(r=>setTimeout(r,150));const three=await life.ensureServer(path.join(lifecycle.dir,'.guru-baseline',lifecycle.name),'http://127.0.0.1:'+port);lifePid=Number(spawnSync('lsof',['-tiTCP:'+port,'-sTCP:LISTEN'],{encoding:'utf8'}).stdout.trim());ok('unexpected server stop is recovered without changing its source',three.restarted&&three.build==='synthetic-build');}finally{if(lifePid)process.kill(lifePid);}
  { // Sandboxed lsof hides foreign listeners: a responding origin is never "absent".
    const bin=path.join(box,'hidden-lsof-bin');fs.mkdirSync(bin,{recursive:true});fs.writeFileSync(path.join(bin,'lsof'),'#!/bin/sh\nexit 1\n',{mode:0o755});
    // Separate process: the CLI below runs through spawnSync and blocks this event loop.
    const hiddenServer=spawn(process.execPath,['-e',"const s=require('node:http').createServer((q,r)=>{if(q.url==='/__guru-update'){r.statusCode=404;return r.end('{}');}r.end('synthetic-build');});s.listen(0,'127.0.0.1',()=>console.log(s.address().port))"],{stdio:['ignore','pipe','inherit']});
    const [hiddenPort]=await once(hiddenServer.stdout,'data');
    const hiddenOrigin='http://127.0.0.1:'+String(hiddenPort).trim(),savedPath=process.env.PATH;
    try{process.env.PATH=bin+path.delimiter+savedPath;const seen=await life.ensureServer(path.join(lifecycle.dir,'.guru-baseline',lifecycle.name),hiddenOrigin);process.env.PATH=savedPath;
      ok('hidden listener is reused, never duplicated or reported as restarted',seen.hidden===true&&seen.restarted===false&&seen.build==='synthetic-build');
      const hid=seed('hidden-listener',['flow.cjs','ui.js']);fix(hid);write(hid.stage,'ui.js','// hidden listener runtime\n');check(hid);
      const blocked=cli(hid.dir,['apply',hid.name,'--runtime-origin='+hiddenOrigin],1,{PATH:bin+path.delimiter+savedPath});
      ok('hidden responding origin without token channel blocks all writes',/listener не виден/.test(blocked.stderr)&&unchanged(hid)&&!fs.existsSync(path.join(hid.dir,'ui.js')));
      const old=seed('hidden-old-server',['flow.cjs','ui.js'],d=>write(d,'scripts/build-version.cjs',"exports.currentBuildVersion=()=>'synthetic-build';\n"));
      fix(old);write(old.stage,'ui.js','// hidden old server\n');check(old);
      const refused=cli(old.dir,['apply',old.name,'--runtime-origin='+hiddenOrigin],1,{PATH:bin+path.delimiter+savedPath});
      ok('hidden previous-version server (no update route) is coordinated, not bypassed',/сервер прежней версии/.test(refused.stderr)&&unchanged(old)&&!fs.existsSync(path.join(old.dir,'ui.js'))&&!fs.existsSync(path.join(old.dir,'.guru-baseline/apply-lock')));
      process.env.PATH=bin+path.delimiter+savedPath;let hung=null;const stall=(await import('node:http')).createServer(()=>{});await new Promise(r=>stall.listen(0,'127.0.0.1',r));
      try{await life.ensureServer(path.join(lifecycle.dir,'.guru-baseline',lifecycle.name),'http://127.0.0.1:'+stall.address().port);}catch(e){hung=e.message;}finally{process.env.PATH=savedPath;stall.closeAllConnections?.();await new Promise(r=>stall.close(r));}
      ok('hung hidden origin is unknown, never treated as absent',/не доказано/.test(hung||''));
    }finally{process.env.PATH=savedPath;if(hiddenServer.exitCode===null){hiddenServer.kill();await once(hiddenServer,'exit');}}
  }
  const fakeReady=cli(c.dir,['finish',c.name,'--test=scripts/probe-smoke.mjs'],1);ok('applied plus green Node test cannot claim ready',/working browser|browser mode|адресный/.test(fakeReady.stderr));
  // Use the same route and authorization as the working server.
  const { createWorkspaceUpdate } = require(path.join(root, 'workspace-update.cjs'));
  const { randomUUID, randomBytes } = await import('node:crypto');
  const http = await import('node:http');
  const dir = path.join(box, 'coordination');
  fs.mkdirSync(path.join(dir, '.guru-baseline/apply-lock'), { recursive: true });
  let token = randomBytes(32).toString('hex');
  write(dir, '.guru-baseline/apply-lock/runtime', token);
  const builds = ['2.3.526+111111111111', '2.3.526+222222222222', '2.3.526+333333333333'];
  let build = builds[0];
  const sendJson = (res, code, data) => {
    res.writeHead(code, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify(data));
  };
  let bridge = createWorkspaceUpdate(dir, () => build, sendJson);
  const server = http.createServer((req, res) => void bridge.handle(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const origin = 'http://127.0.0.1:' + server.address().port;
  const post = async (body, headers) => {
    const r = await fetch(origin, { method: 'POST', headers: { 'Content-Type': 'application/json', ...headers }, body: JSON.stringify(body) });
    return { code: r.status, ...await r.json() };
  };
  const control = (action, values) => post({ action, ...values }, { 'X-GURU-Update-Control': token });
  const tabs = [randomUUID(), randomUUID()];
  const tab = (id, options = {}, headers = {}) => post(
    { id, documentId: id, build, ack: null, loaded: null, state: 'idle', dirty: false, pending: false, durable: false, ...options },
    { Origin: origin, 'Sec-Fetch-Site': 'same-origin', 'X-GURU-Update': '1', ...headers });
  try {
    assert.equal((await tab(tabs[0], {}, { Origin: 'http://foreign.invalid' })).code, 403);
    assert.equal((await post({ action: 'begin' }, { 'X-GURU-Update-Control': 'wrong' })).code, 403);
    assert.equal((await control('begin', { from: build, to: builds[1] })).code, 409);
    for (const id of tabs) assert.equal((await tab(id)).protocol, 1);

    for (const next of builds.slice(1)) {
      const from = build;
      const { ticket } = await control('begin', { from, to: next });
      assert(ticket);
      assert.equal((await control('enter', { ticket })).code, 409);
      for (const id of tabs) await tab(id, { ack: ticket, state: 'locked' });
      assert.equal((await control('advance', { ticket })).phase, 'save');
      await tab(tabs[0], { ack: ticket, state: 'waiting', dirty: true, pending: true });
      await tab(tabs[1], { ack: ticket, state: 'saved', durable: true });
      assert.equal((await control('advance', { ticket })).code, 409);
      await tab(tabs[0], { ack: randomUUID(), state: 'saved', durable: true });
      assert.equal((await control('advance', { ticket })).code, 409);
      await tab(tabs[0], { ack: ticket, state: 'error' });
      assert.equal((await control('status', { ticket })).failed, true);
      await tab(tabs[0], { ack: ticket, state: 'saved', durable: true });
      assert.equal((await control('advance', { ticket })).phase, 'seal');
      for (const id of tabs) await tab(id, { ack: ticket, state: 'sealed', durable: true });
      await tab(tabs[0], { ack: ticket, state: 'stale', dirty: true });
      assert.equal((await control('enter', { ticket })).code, 409);
      await tab(tabs[0], { ack: ticket, state: 'sealed', durable: true });
      assert.equal((await control('enter', { ticket })).phase, 'applying');
      assert(bridge.applying());
      assert.equal((await tab(randomUUID())).code, 409);
      assert.equal((await control('publish', { ticket })).code, 409);
      build = next;
      await tab(tabs[0], { build: from, ack: ticket, state: 'stale', dirty: true });
      assert.equal((await control('publish', { ticket })).code, 409);
      await tab(tabs[0], { build: from, ack: ticket, state: 'sealed', durable: true });
      assert.equal(bridge.visibleBuild(), from);
      assert.equal((await control('publish', { ticket })).phase, 'published');
      assert(bridge.superseded(from));
      assert(!bridge.superseded(next));
      assert.equal((await control('status', { ticket })).loaded, false);
      for (const id of tabs) await tab(id, { loaded: ticket });
      assert.equal((await control('status', { ticket })).loaded, true);
    }
    ok('coordinator rejects missing/stale/failed confirmations and publishes two builds only after all tabs acknowledge', true);
    bridge = createWorkspaceUpdate(dir, () => build, sendJson, { sourceOnly: true });
    build = builds[0];
    const failed = await control('begin', { from: build, to: builds[1] });
    assert.equal((await control('publish', { ticket: failed.ticket })).code, 409);
    assert.equal((await control('abort', { ticket: failed.ticket })).phase, 'idle');
    for (const next of builds.slice(1)) {
      const from = build;
      const { ticket } = await control('begin', { from, to: next });
      assert(ticket);
      assert.equal((await control('begin', { from, to: next })).code, 409);
      assert.deepEqual(await tab(tabs[0], { state: 'error', dirty: true, pending: true }),
        { code: 200, protocol: 1, ticket: null, phase: 'idle', build: null });
      assert(bridge.applying());
      build = next;
      assert.equal(bridge.visibleBuild(), from);
      assert.equal((await control('publish', { ticket })).phase, 'idle');
      assert(!bridge.applying());
      assert.equal(bridge.visibleBuild(), next);
      assert(bridge.superseded(from));
      assert(!bridge.superseded(next));
    }
    ok('file installs use the serving barrier and never issue a reload ticket, even with pending or failed browser saves', bridge.generation() === 3);
    await control('begin', { from: build, to: builds[0] });
    fs.unlinkSync(path.join(dir, '.guru-baseline/apply-lock/runtime'));
    assert.equal(bridge.visibleBuild(), build);
    assert(!bridge.applying(), 'lost begin response plus original build releases barrier');
    write(dir, '.guru-baseline/apply-lock/runtime', token);
    const lostPublish = await control('begin', { from: build, to: builds[0] });
    assert(lostPublish.ticket);
    build = builds[0];
    token = randomBytes(32).toString('hex');
    write(dir, '.guru-baseline/apply-lock/runtime', token);
    assert.equal(bridge.visibleBuild(), build, 'new Harness lock does not preserve an earlier barrier');
    const afterLoss = await control('begin', { from: build, to: builds[1] });
    assert(afterLoss.ticket);
    assert.equal((await control('abort', { ticket: afterLoss.ticket })).phase, 'idle');
  } finally { await new Promise(resolve => server.close(resolve)); }

  const bad = seed('unsafe-path');
  cli(bad.dir, ['stage', 'secret', '.env.synthetic'], 1);
  cli(bad.dir, ['stage', 'export', 'workspace-export.json'], 1);
  cli(bad.dir, ['stage', 'unsafe', '../outside.cjs'], 1);
  ok('secret/outside paths cannot become transfer targets', !fs.existsSync(path.join(bad.dir, '.guru-baseline/secret/stage')));
  write(box, 'report', JSON.stringify({ results, failures: 0, limitations: ['synthetic mechanics; no model loop or real browser storage'] }, null, 2) + '\n');
  console.log(`\n${results.length} PASS, 0 FAIL\nEvidence: ${box}/report`);
} catch (e) { console.error(`${e.stack}\nEvidence: ${box}`); process.exitCode = 1; }
