/* Восстановление проекта из экспорта или резервной копии workspace.
   Принимаются: guru-project-content-v1 и *.workspace.json.
   Всегда создаёт новый проект — существующие не затрагивает. */
(function () {
  'use strict';

  // ── Constants ────────────────────────────────────────────────────────────────

  const PR_PROJECTS_KEY = 'guru-platform-projects-v02';
  const PR_WORKSPACE_PREFIX = 'guru-platform-workspace-v02-';
  const PR_IDB_MARKER_PREFIX = 'guru-workspace-idb-v1-';

  // ── Validation ───────────────────────────────────────────────────────────────

  function prParseFile(text) {
    let data;
    try {
      data = JSON.parse(text);
    } catch (_) {
      throw new Error('Файл не является корректным JSON.');
    }
    if (!data || typeof data !== 'object' || Array.isArray(data))
      throw new Error('Файл пустой или повреждён.');

    if (data.format === 'guru-project-content-v1') return prParseExportV1(data);
    if (data.project && Array.isArray(data.gates)) return prParseWorkspace(data);

    throw new Error(
      'Неизвестный формат. Принимаются: «Экспорт всего проекта» (guru-project-content-v1) ' +
      'и файлы *.workspace.json из папки GURU-backups.'
    );
  }

  function prParseExportV1(data) {
    if (!data.workspace || typeof data.workspace !== 'object')
      throw new Error('Экспорт повреждён: отсутствует workspace.');
    if (!data.project || typeof data.project.name !== 'string')
      throw new Error('Экспорт повреждён: отсутствует project.name.');
    if (!Array.isArray(data.gates))
      throw new Error('Экспорт повреждён: отсутствует массив gates.');
    if (typeof data.gateCount !== 'number')
      throw new Error('Экспорт повреждён: отсутствует gateCount.');
    if (data.gateCount !== data.gates.length)
      throw new Error(
        `Экспорт повреждён: gateCount=${data.gateCount}, но gates содержит ${data.gates.length} элементов.`
      );

    const ids = data.gates.map(g => g.exportedGateId || g.id).filter(Boolean);
    if (new Set(ids).size !== ids.length)
      throw new Error('Экспорт повреждён: в gates есть дублирующиеся id.');

    // Validate globalStores match workspace keys where possible
    if (data.globalStores && data.workspace) {
      if (data.globalStores.sharedEvidence !== undefined &&
          data.workspace.sharedEvidence !== undefined) {
        const gsStr = JSON.stringify(data.globalStores.sharedEvidence);
        const wsStr = JSON.stringify(data.workspace.sharedEvidence);
        if (gsStr !== wsStr)
          throw new Error('Экспорт повреждён: globalStores.sharedEvidence не совпадает с workspace.sharedEvidence.');
      }
    }

    const projectName = data.project.name || data.workspace?.project?.name || 'Без названия';
    const cardCount = data.gates.reduce((sum, g) => {
      const cards = g?.structure?.cards;
      return sum + (Array.isArray(cards) ? cards.length : 0);
    }, 0);

    return {
      type: 'export-v1',
      workspace: data.workspace,
      projectName,
      exportedAt: data.exportedAt || null,
      gateCount: data.gateCount,
      cardCount,
      source: 'Экспорт всего проекта (guru-project-content-v1)',
    };
  }

  function prParseWorkspace(data) {
    if (!data.project || typeof data.project !== 'object')
      throw new Error('Файл повреждён: отсутствует объект project.');
    if (!Array.isArray(data.gates) || data.gates.length === 0)
      throw new Error('Файл повреждён: массив gates пуст или отсутствует.');

    const ids = data.gates.map(g => g.id).filter(Boolean);
    if (ids.length !== data.gates.length)
      throw new Error('Файл повреждён: есть Gate без id.');
    if (new Set(ids).size !== ids.length)
      throw new Error('Файл повреждён: в gates есть дублирующиеся id.');

    const projectName = data.project.name || 'Без названия';
    const exportedAt = data.updatedAt || data.project.updatedAt || null;
    const cardCount = data.gates.reduce((sum, g) =>
      sum + (Array.isArray(g.cards) ? g.cards.length : 0), 0);

    return {
      type: 'workspace',
      workspace: data,
      projectName,
      exportedAt,
      gateCount: data.gates.length,
      cardCount,
      source: 'Резервная копия workspace',
    };
  }

  // ── Helpers ──────────────────────────────────────────────────────────────────

  function prRestoredName(projectName) {
    const d = new Date();
    const dd = String(d.getDate()).padStart(2, '0');
    const mm = String(d.getMonth() + 1).padStart(2, '0');
    const yyyy = d.getFullYear();
    return `${projectName} (восстановлено ${dd}.${mm}.${yyyy})`;
  }

  function prFindConflicts(projectName, restoredName) {
    try {
      const saved = localStorage.getItem(PR_PROJECTS_KEY);
      const list = saved ? JSON.parse(saved) : [];
      return (Array.isArray(list) ? list : [])
        .filter(p => p.name === projectName || p.name === restoredName)
        .map(p => p.name);
    } catch (_) { return []; }
  }

  function prFormatDate(iso) {
    if (!iso) return '—';
    try {
      return new Date(iso).toLocaleString('ru-RU', {
        day: '2-digit', month: '2-digit', year: 'numeric',
        hour: '2-digit', minute: '2-digit',
      });
    } catch (_) { return iso; }
  }

  function prFormatSize(text) {
    const bytes = new TextEncoder().encode(text).length;
    if (bytes < 1024) return bytes + ' Б';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' КБ';
    return (bytes / (1024 * 1024)).toFixed(2) + ' МБ';
  }

  // ── Write to storage ─────────────────────────────────────────────────────────

  async function prWriteProject(parsed) {
    const restoredName = prRestoredName(parsed.projectName);
    const newId = 'project-' + Date.now() + '-' + Math.random().toString(16).slice(2, 8);

    // Clone workspace, assign new id and name
    const workspace = JSON.parse(JSON.stringify(parsed.workspace));
    if (!workspace.project) workspace.project = {};
    const origProject = workspace.project;
    workspace.project = {
      ...origProject,
      id: newId,
      name: restoredName,
    };
    workspace.updatedAt = new Date().toISOString();

    const serialized = JSON.stringify(workspace);
    const workspaceKey = PR_WORKSPACE_PREFIX + newId;

    // Re-read registry before write to avoid stale state
    let currentProjects;
    try {
      const saved = localStorage.getItem(PR_PROJECTS_KEY);
      currentProjects = Array.isArray(JSON.parse(saved)) ? JSON.parse(saved) : [];
    } catch (_) { currentProjects = []; }

    const projectMeta = {
      id: newId,
      name: restoredName,
      type: origProject.type || origProject.niche || '',
      niche: origProject.niche || origProject.type || '',
      description: origProject.description || '',
      website: origProject.website || '',
      geography: origProject.geography || '',
      mainCta: origProject.mainCta || '',
      usp: origProject.usp || '',
      offer: origProject.offer || '',
      afterMainCta: origProject.afterMainCta || '',
      afterUsp: origProject.afterUsp || '',
      afterOffer: origProject.afterOffer || '',
      afterDescription: origProject.afterDescription || '',
      icon: origProject.icon ||
        (typeof getProjectIcon === 'function' ? getProjectIcon(restoredName) :
          (restoredName[0] || '?').toUpperCase()),
      archived: false,
      lifecycleStatus: 'active',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };

    // Try localStorage first
    let usedIdb = false;
    try {
      localStorage.setItem(workspaceKey, serialized);
      const readBack = localStorage.getItem(workspaceKey);
      if (readBack !== serialized) throw new Error('Проверка чтением не прошла.');
    } catch (_) {
      // localStorage quota exceeded — try IndexedDB
      if (typeof guruWorkspaceIdbWriteV1 !== 'function')
        throw new Error('Файл слишком большой для localStorage, IndexedDB недоступен.');
      await guruWorkspaceIdbWriteV1(newId, serialized);
      const entry = await guruWorkspaceIdbReadV1(newId);
      if (!entry || entry.serialized !== serialized)
        throw new Error('Проверка IDB-записи не прошла.');
      try {
        localStorage.setItem(PR_IDB_MARKER_PREFIX + newId, `${Date.now()}-${Math.random()}`);
      } catch (_) {}
      usedIdb = true;
    }

    // Write registry
    const updatedProjects = [...currentProjects, projectMeta];
    try {
      localStorage.setItem(PR_PROJECTS_KEY, JSON.stringify(updatedProjects));
    } catch (regErr) {
      // Rollback workspace
      try { localStorage.removeItem(workspaceKey); } catch (_) {}
      if (usedIdb) {
        try { await guruWorkspaceIdbDeleteV1(newId); } catch (_) {}
        try { localStorage.removeItem(PR_IDB_MARKER_PREFIX + newId); } catch (_) {}
      }
      throw new Error('Не удалось сохранить реестр проектов: ' + (regErr.message || regErr));
    }

    return { newId, restoredName };
  }

  // ── Modal ─────────────────────────────────────────────────────────────────────

  let prModal = null;
  let prParsed = null;
  let prFileText = null;
  let prNewId = null;
  let prNewName = null;

  function prOpenModal() {
    if (!prModal) prModal = prBuildModal();
    prReset();
    prModal.hidden = false;
  }

  function prCloseModal() {
    if (prModal) prModal.hidden = true;
    prParsed = null;
    prFileText = null;
  }

  function prEsc(s) {
    return typeof escapeHtml === 'function' ? escapeHtml(s)
      : String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  function prBuildModal() {
    const backdrop = document.createElement('div');
    backdrop.className = 'modal-backdrop';
    backdrop.id = 'projectRestoreModal';
    backdrop.hidden = true;
    backdrop.innerHTML = `
      <div class="modal-card">
        <div class="modal-head">
          <div>
            <div class="eyebrow">Резервная копия</div>
            <h2>Восстановить проект</h2>
          </div>
          <button class="icon-btn" id="prCloseBtn" aria-label="Закрыть">×</button>
        </div>
        <div id="prStep1">
          <p class="pr-lead">Выберите файл резервной копии: <strong>экспорт проекта</strong> (guru-project-content-v1) или <strong>*.workspace.json</strong> из папки GURU-backups.</p>
          <label class="pr-drop-zone" id="prDropZone" tabindex="0">
            <input type="file" id="prFileInput" accept=".json" class="sr-only" />
            <span class="pr-drop-icon">📂</span>
            <span class="pr-drop-text" id="prDropText">Нажмите или перетащите файл .json</span>
          </label>
          <p class="pr-error" id="prError" hidden aria-live="polite"></p>
        </div>
        <div id="prStep2" hidden>
          <div id="prPreview"></div>
          <div class="modal-actions">
            <button class="btn secondary" id="prBackBtn">← Назад</button>
            <button class="btn primary" id="prConfirmBtn">Восстановить проект</button>
          </div>
        </div>
        <div id="prStep3" hidden>
          <div id="prSuccess"></div>
          <div class="modal-actions">
            <button class="btn primary" id="prOpenProjectBtn">Открыть проект</button>
            <button class="btn secondary" id="prCloseSuccessBtn">Закрыть</button>
          </div>
        </div>
      </div>`;
    document.body.appendChild(backdrop);

    // Close
    backdrop.querySelector('#prCloseBtn').addEventListener('click', prCloseModal);
    backdrop.addEventListener('click', e => { if (e.target === backdrop) prCloseModal(); });
    document.addEventListener('keydown', e => {
      if (e.key === 'Escape' && !backdrop.hidden) prCloseModal();
    });

    // File input
    const fileInput = backdrop.querySelector('#prFileInput');
    fileInput.addEventListener('change', e => {
      const file = e.target.files[0];
      if (file) prHandleFile(file);
    });

    // Drag and drop
    const dropZone = backdrop.querySelector('#prDropZone');
    dropZone.addEventListener('dragover', e => { e.preventDefault(); dropZone.classList.add('pr-drag-over'); });
    dropZone.addEventListener('dragleave', () => dropZone.classList.remove('pr-drag-over'));
    dropZone.addEventListener('drop', e => {
      e.preventDefault();
      dropZone.classList.remove('pr-drag-over');
      const file = e.dataTransfer?.files[0];
      if (file) prHandleFile(file);
    });
    dropZone.addEventListener('keydown', e => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); fileInput.click(); }
    });

    // Navigation
    backdrop.querySelector('#prBackBtn').addEventListener('click', prReset);
    backdrop.querySelector('#prConfirmBtn').addEventListener('click', prDoRestore);

    return backdrop;
  }

  function prReset() {
    prParsed = null;
    prFileText = null;
    prNewId = null;
    prNewName = null;
    prModal.querySelector('#prStep1').hidden = false;
    prModal.querySelector('#prStep2').hidden = true;
    prModal.querySelector('#prStep3').hidden = true;
    prModal.querySelector('#prError').hidden = true;
    prModal.querySelector('#prFileInput').value = '';
    prModal.querySelector('#prDropText').textContent = 'Нажмите или перетащите файл .json';
    const btn = prModal.querySelector('#prConfirmBtn');
    btn.disabled = false;
    btn.textContent = 'Восстановить проект';
  }

  function prShowError(msg) {
    const el = prModal.querySelector('#prError');
    el.textContent = msg;
    el.hidden = false;
  }

  function prHandleFile(file) {
    prModal.querySelector('#prError').hidden = true;
    prModal.querySelector('#prDropText').textContent = file.name;

    const reader = new FileReader();
    reader.onload = e => {
      const text = e.target.result;
      try {
        prParsed = prParseFile(text);
        prFileText = text;
        prShowPreview(prParsed, text, file.name);
      } catch (err) {
        prShowError(err.message);
      }
    };
    reader.onerror = () => prShowError('Не удалось прочитать файл.');
    reader.readAsText(file, 'utf-8');
  }

  function prShowPreview(parsed, text, fileName) {
    const restoredName = prRestoredName(parsed.projectName);
    const conflicts = prFindConflicts(parsed.projectName, restoredName);
    const size = prFormatSize(text);

    const conflictHtml = conflicts.length
      ? `<p class="pr-warn">⚠ В хранилище уже есть проект с похожим именем: <strong>${prEsc(conflicts.join(', '))}</strong>. Восстановленный проект будет создан отдельно — дубликаты не удаляются.</p>`
      : '';

    prModal.querySelector('#prPreview').innerHTML = `
      <table class="pr-info-table">
        <tr><th>Исходное имя</th><td>${prEsc(parsed.projectName)}</td></tr>
        <tr><th>Новое имя</th><td><strong>${prEsc(restoredName)}</strong></td></tr>
        <tr><th>Источник</th><td>${prEsc(parsed.source)}</td></tr>
        <tr><th>Файл</th><td>${prEsc(fileName)}</td></tr>
        <tr><th>Дата экспорта</th><td>${prEsc(prFormatDate(parsed.exportedAt))}</td></tr>
        <tr><th>Гейтов</th><td>${parsed.gateCount}</td></tr>
        <tr><th>Карточек</th><td>${parsed.cardCount || '—'}</td></tr>
        <tr><th>Размер файла</th><td>${prEsc(size)}</td></tr>
      </table>
      ${conflictHtml}
      <p class="pr-note">Восстановленный проект получит новый идентификатор и создастся отдельно — существующие проекты не затрагиваются.</p>`;

    prModal.querySelector('#prStep1').hidden = true;
    prModal.querySelector('#prStep2').hidden = false;
  }

  async function prDoRestore() {
    const btn = prModal.querySelector('#prConfirmBtn');
    btn.disabled = true;
    btn.textContent = 'Восстановление…';

    try {
      const { newId, restoredName } = await prWriteProject(prParsed);
      prNewId = newId;
      prNewName = restoredName;

      prModal.querySelector('#prSuccess').innerHTML = `
        <p class="pr-ok">✓ Проект <strong>${prEsc(restoredName)}</strong> успешно восстановлен и добавлен в список.</p>`;
      prModal.querySelector('#prStep2').hidden = true;
      prModal.querySelector('#prStep3').hidden = false;

      prModal.querySelector('#prOpenProjectBtn').onclick = () => {
        prCloseModal();
        prRefreshLauncherAndOpen(newId);
      };
      prModal.querySelector('#prCloseSuccessBtn').onclick = () => {
        prCloseModal();
        prRefreshLauncher();
      };
    } catch (err) {
      btn.disabled = false;
      btn.textContent = 'Восстановить проект';
      prShowError('Ошибка: ' + err.message);
    }
  }

  function prRefreshLauncher() {
    try {
      // projects — let-binding в app.js, доступна в глобальном контексте
      if (typeof loadProjects === 'function') projects = loadProjects();
      if (typeof renderProjectLauncher === 'function') renderProjectLauncher();
    } catch (_) {}
  }

  function prRefreshLauncherAndOpen(projectId) {
    prRefreshLauncher();
    if (typeof openProject === 'function') openProject(projectId);
  }

  // ── Launcher integration ──────────────────────────────────────────────────────

  function prInjectRestoreButton() {
    const launcherActions = document.querySelector('.launcher-actions');
    if (!launcherActions || launcherActions.querySelector('[data-pr-btn]')) return;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'launcher-filter pr-restore-btn';
    btn.setAttribute('data-pr-btn', '1');
    btn.textContent = 'Восстановить из копии';
    btn.addEventListener('click', prOpenModal);
    launcherActions.appendChild(btn);
  }

  // Inject when launcher becomes visible or on page load
  const __prObs = new MutationObserver(() => {
    const launcher = document.getElementById('projectLauncher');
    if (launcher && !launcher.hidden) prInjectRestoreButton();
  });
  __prObs.observe(document.body, { subtree: true, attributes: true, attributeFilter: ['hidden'] });

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', prInjectRestoreButton);
  } else {
    prInjectRestoreButton();
  }

  // Expose for smoke testing
  window._guruProjectRestore = {
    parseFile: prParseFile,
    restoredName: prRestoredName,
    findConflicts: prFindConflicts,
    writeProject: prWriteProject,
    openModal: prOpenModal,
  };
})();
