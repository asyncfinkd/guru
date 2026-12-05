'use strict';
// macOS's existing encrypted keychain. Nothing is written to a project or a file.
// A write goes over stdin to security's non-verbose interactive mode, never argv.
const { spawn } = require('node:child_process');
const { createHash } = require('node:crypto');
const SERVICE = 'com.guru-platform.yandex-webmaster.oauth.v1';
function fault(code) { return Object.assign(new Error(code), { code }); }
function createKeychain({ run = command, platform = process.platform, keychain = '' } = {}) {
  if (keychain && !/^\/private\/tmp\/[A-Za-z0-9_./-]+$/.test(keychain)) throw fault('vault_configuration');
  const suffix = keychain ? ' ' + keychain : '';
  const account = key => createHash('sha256').update(String(key)).digest('hex');
  function available() { if (platform !== 'darwin') throw fault('vault_unavailable'); }
  async function get(key) {
    available();
    const r = await run(['find-generic-password', '-s', SERVICE, '-a', account(key), '-w', ...(keychain ? [keychain] : [])]);
    if (r.status === 44 && /could not be found|item.*not.*found/i.test(r.stderr)) return null;
    if (r.status !== 0) throw fault('vault_locked_or_unavailable');
    try { return JSON.parse(Buffer.from(r.stdout.trim(), 'base64url').toString('utf8')); }
    catch { throw fault('vault_corrupt'); }
  }
  async function set(key, value) {
    available();
    const encoded = Buffer.from(JSON.stringify(value)).toString('base64url');
    const input = 'add-generic-password -U -s ' + SERVICE + ' -a ' + account(key) + ' -w ' + encoded + suffix + '\n';
    // Apple's interactive parser has a bounded line buffer. Never truncate a token.
    if (Buffer.byteLength(input) > 3800) throw fault('vault_record_too_large');
    const r = await run(['-i'], input);
    if (r.status !== 0 || /returned|SecKeychain.*:|error:/i.test(r.stderr)) throw fault('vault_write_failed');
    if (JSON.stringify(await get(key)) !== JSON.stringify(value)) throw fault('vault_write_failed');
  }
  async function remove(key) {
    available();
    const r = await run(['delete-generic-password', '-s', SERVICE, '-a', account(key), ...(keychain ? [keychain] : [])]);
    if (r.status !== 0 && !(r.status === 44 && /could not be found|item.*not.*found/i.test(r.stderr))) throw fault('vault_write_failed');
  }
  return { get, set, remove };
}
function command(args, input = '') {
  return new Promise((resolve, reject) => {
    const child = spawn('/usr/bin/security', args, { stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '', stderr = '', done = false;
    const fail = () => { if (!done) { done = true; child.kill('SIGTERM'); reject(fault('vault_locked_or_unavailable')); } };
    const timer = setTimeout(fail, 15000);
    child.on('error', fail); child.stdin.on('error', fail);
    child.stdout.on('data', b => { stdout += b; if (stdout.length > 16384) fail(); });
    child.stderr.on('data', b => { stderr += b; if (stderr.length > 16384) fail(); });
    child.on('close', status => { clearTimeout(timer); if (!done) { done = true; resolve({ status, stdout, stderr }); } });
    child.stdin.end(input);
  });
}
module.exports = { createKeychain };
