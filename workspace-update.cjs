// Coordination for the existing loopback development server. Workspaces stay in the browser.
const fs = require('node:fs');
const path = require('node:path');
const { randomUUID, timingSafeEqual } = require('node:crypto');

const route = '/__guru-update';
const protocol = 1;
const idPattern = /^[a-f0-9-]{36}$/;
const buildPattern = /^\d+\.\d+\.\d+\+[a-f0-9]{12}$/;
const states = new Set(['idle', 'editing', 'locked', 'waiting', 'saved', 'sealed', 'error', 'stale']);
const freshMs = 12000;
const fields = new Set(["id", "documentId", "build", "ack", "loaded", "state", "dirty", "pending", "durable", "retire"]);

function createWorkspaceUpdate(root, getBuild, sendJson, { sourceOnly = false } = {}) {
  const sessions = new Map();
  const supersededBuilds = new Set();
  let update = null, generation = 0;
  const runtimeToken = path.join(root, '.guru-baseline/apply-lock/runtime');
  const readRuntimeToken = () => fs.readFileSync(runtimeToken, { flag: fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW }).toString();

  function authorized(req) {
    try {
      const token = readRuntimeToken();
      const supplied = req.headers['x-guru-update-control'];
      return /^[a-f0-9]{64}$/.test(token) && typeof supplied === 'string' &&
        supplied.length === token.length && timingSafeEqual(Buffer.from(token), Buffer.from(supplied));
    } catch (_) { return false; }
  }

  function closeSource(published) {
    if (published && update.from !== update.to) {
      supersededBuilds.add(update.from);
      supersededBuilds.delete(update.to);
    }
    generation++;
    update = null;
  }

  function cleanStatus() {
    if (sourceOnly && update) {
      try { if (readRuntimeToken() === update.token) return; }
      catch (error) { if (error.code !== 'ENOENT') return; }
      const build = getBuild();
      // A lost response can leave the barrier set. Only a complete version
      // and the release of the Harness lock allow serving to resume.
      if (build === update.from || build === update.to) closeSource(build === update.to);
    }
    if (update && ['lock', 'save', 'seal'].includes(update.phase) && Date.now() >= update.deadline)
      update = null;
  }

  function progress() {
    const peers = update ? [...update.peers].map(id => sessions.get(id)) : [];
    const valid = (peer, state) => peer && Date.now() - peer.seen < freshMs &&
      peer.build === update.from && peer.ack === update.id && peer.state === state &&
      (state === 'locked' || (peer.durable && !peer.pending && !peer.dirty));
    const phaseState = { lock: 'locked', save: 'saved', seal: 'sealed', applying: 'sealed' }[update?.phase];
    const stable = peers.length === sessions.size && peers.length > 0;
    const ready = stable && !!phaseState && peers.every(peer => valid(peer, phaseState));
    return {
      phase: update?.phase || 'idle',
      ready,
      count: peers.length,
      failed: stable ? peers.some(peer => peer?.ack === update.id && ['error', 'stale'].includes(peer.state))
        : Boolean(update && update.phase !== 'published'),
      loaded: update?.phase === 'published' && peers.every(peer =>
        peer?.build === update.to && peer.loaded === update.id && Date.now() - peer.seen < freshMs),
    };
  }

  // File installation keeps the existing atomic serving barrier. In manual
  // mode no control command is ever sent to any open browser document.
  function controlSource(body, token) {
    cleanStatus();
    if (body.action === 'begin') {
      if (update) return { error: 'Уже выполняется перенос файлов' };
      if (!buildPattern.test(body.from) || !buildPattern.test(body.to) || getBuild() !== body.from)
        return { error: 'Версия исходников не совпадает с запросом' };
      update = { id: randomUUID(), phase: 'applying', from: body.from, to: body.to, token };
      return { ticket: update.id };
    }
    if (!update || body.ticket !== update.id) return { error: 'Запрос переноса устарел' };
    const expected = { publish: update.to, abort: update.from }[body.action];
    if (!expected || getBuild() !== expected) return { error: 'Снимок исходников требует проверки' };
    closeSource(body.action === 'publish');
    return { phase: 'idle' };
  }

  function control(body) {
    cleanStatus();
    const { action, ticket } = body;
    if (action === 'begin') {
      if (update?.phase === 'published' && progress().loaded) update = null;
      if (update || !sessions.size || [...sessions.values()].some(peer =>
        Date.now() - peer.seen >= freshMs || peer.build !== body.from))
        return { error: 'Состав вкладок или текущая сборка не подтверждены' };
      if (!buildPattern.test(body.from) || !buildPattern.test(body.to) || body.from === body.to || getBuild() !== body.from)
        return { error: 'Версия исходников не совпадает с запросом' };
      update = {
        id: randomUUID(), phase: 'lock', from: body.from, to: body.to,
        peers: new Set(sessions.keys()), deadline: Date.now() + 90000,
      };
      return { ticket: update.id };
    }
    if (!update || ticket !== update.id) return { error: 'Запрос готовности устарел' };
    if (action === 'abort') {
      if (getBuild() !== update.from) return { error: 'Снимок исходников требует восстановления' };
      update = null;
      return { aborted: true };
    }
    const current = progress();
    if (action === 'advance' && current.ready && ['lock', 'save'].includes(update.phase)) {
      update.phase = update.phase === 'lock' ? 'save' : 'seal';
    } else if (action === 'enter' && update.phase === 'seal' && current.ready) {
      update.phase = 'applying';
    } else if (action === 'publish' && update.phase === 'applying') {
      if (!current.ready || current.failed) return { error: 'Подтверждение вкладки отозвано до публикации' };
      if (getBuild() !== update.to) return { error: 'Установленная сборка отличается от кандидата' };
      update.phase = 'published';
      supersededBuilds.add(update.from);
      supersededBuilds.delete(update.to);
      generation++;
    } else if (action === 'publish' && update.phase === 'published') {
      return current;
    } else if (action !== 'status') return { error: 'Вкладки ещё не подтвердили этот шаг' };
    return progress();
  }

  function browser(body) {
    cleanStatus();
    const { id, documentId, build, ack, loaded, state, dirty, pending, durable } = body;
    if (Object.keys(body).some(key => !fields.has(key)) || !idPattern.test(id) || !idPattern.test(documentId) || !buildPattern.test(build) || !states.has(state) ||
        [dirty, pending, durable].some(value => typeof value !== 'boolean') ||
        (ack !== null && !idPattern.test(ack)) || (loaded !== null && !idPattern.test(loaded)))
      return { error: 'Некорректное техническое состояние' };
    if (body.retire === true) {
      if (sessions.get(id)?.documentId === documentId && (!update || progress().loaded) && durable && !dirty && !pending) {
        if (update) update.peers.delete(id);
        sessions.delete(id);
      }
      return { retired: !sessions.has(id) };
    }
    if (!sessions.has(id) && update?.phase === 'applying')
      return { error: 'Идёт установка сборки' };
    if (!sessions.has(id) && sessions.size >= 64) return { error: 'Слишком много вкладок' };
    const previous = sessions.get(id);
    if (previous && previous.build !== build &&
        !(update?.phase === 'published' && loaded === update.id && build === update.to))
      return { error: 'Смена сборки не связана с запросом обновления' };
    sessions.set(id, { documentId, seen: Date.now(), build, state, ack, loaded, dirty, pending, durable });
    return {
      protocol,
      ticket: update?.peers.has(id) ? update.id : null,
      phase: update?.peers.has(id) ? update.phase : 'idle',
      build: update?.to || null,
    };
  }

  async function handle(req, res) {
    res.setHeader('Cache-Control', 'no-store');
    if (req.method !== 'POST') return sendJson(res, 405, { error: 'Method not allowed' });
    const isControl = req.headers['x-guru-update-control'] !== undefined;
    const sameOrigin = req.headers.origin === 'http://' + req.headers.host &&
      req.headers['sec-fetch-site'] === 'same-origin';
    if (isControl ? (!authorized(req) || req.headers.origin) : (!sameOrigin || req.headers['x-guru-update'] !== '1'))
      return sendJson(res, 403, { error: 'Forbidden' });
    try {
      let raw = '';
      for await (const chunk of req) {
        raw += chunk;
        if (raw.length > 2048) return sendJson(res, 413, { error: 'Payload too large' });
      }
      const body = JSON.parse(raw);
      const result = sourceOnly
        ? (isControl ? controlSource(body, req.headers['x-guru-update-control']) : { protocol, ticket: null, phase: 'idle', build: null })
        : (isControl ? control(body) : browser(body));
      sendJson(res, result.error ? 409 : 200, result);
    } catch (_) { sendJson(res, 400, { error: 'Invalid request' }); }
  }

  return {
    handle,
    // Block new asset loads while the validated bundle is being replaced.
    generation: () => generation,
    superseded: version => supersededBuilds.has(version),
    applying: () => { cleanStatus(); return update?.phase === 'applying'; },
    visibleBuild: () => { cleanStatus(); return update?.phase === 'applying' ? update.from : getBuild(); },
  };
}

module.exports = { createWorkspaceUpdate, route };
