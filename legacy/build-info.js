/* The build command stamps this label from the runtime file fingerprint.
   The local server serves the same computed label after source changes. */
(() => {
  const scriptUrl = new URL(document.currentScript?.src || "build-info.js", location.href);
  const displayVersion = "2.3.526+c8a6aa6597d7";
  const version = displayVersion;
  const htmlVersion = scriptUrl.searchParams.get("v");
  window.guruMixedBundle = !!(htmlVersion && htmlVersion !== version);
  const productLabel = "Рабочая версия MVP";
  window.GURU_BUILD_INFO = Object.freeze({
    version,
    displayVersion,
    productLabel
  });
  const label = `${productLabel} · сборка ${displayVersion}`;
  document.querySelectorAll("[data-guru-build-label]").forEach((element) => {
    element.textContent = label;
  });

  let filesOnly = false;
  async function fetchBuildId(startup = false, manual = false) {
    try {
      const response = await fetch(new URL("/__build-id", scriptUrl), {
        cache: "no-store", signal: startup || manual ? AbortSignal.timeout(1500) : undefined,
        headers: startup || manual ? { "X-GURU-Bundle-Startup": "1" } : undefined,
      });
      if (response.ok) {
        if (manual && response.headers.get("X-GURU-Apply-Mode") !== "files-only") return "";
        if (startup) filesOnly = response.headers.get("X-GURU-Apply-Mode") === "files-only";
        return (await response.text()).trim();
      }
      return startup && response.status !== 404 ? null : "";
    } catch (error) {
      return startup ? null : "";
    }
  }
  // Bootstrap only after every deferred asset had time to load. A cold
  // document can retry navigation before the application opens any workspace.
  if (htmlVersion && ["localhost", "127.0.0.1"].includes(scriptUrl.hostname)) {
    window.guruLocalBundleReady = new Promise(resolve => {
      document.addEventListener("DOMContentLoaded", async () => {
        let current = null;
        for (let attempt = 0; attempt < 20 && current === null; attempt++) {
          current = await fetchBuildId(true);
          if (current === null) await new Promise(done => setTimeout(done, 500));
        }
        if (current === null) { resolve(false); return; }
        const mixed = window.guruMixedBundle || !!current && current !== version;
        if (!mixed) {
          try { sessionStorage.removeItem("guru-bundle-startup-retry"); } catch (_) {}
          resolve(true);
          return;
        }
        resolve(false);
        try {
          const key = "guru-bundle-startup-retry", attempt = current || version;
          if (sessionStorage.getItem(key) !== attempt) {
            sessionStorage.setItem(key, attempt);
            location.replace(location.href);
          }
        } catch (_) {}
      }, { once: true });
    });
  }

  // A new build must not reload over a project save that is still running.
  const reload = async options => {
    const update = window.guruReloadAfterSave;
    if (typeof update !== "function" || update.requiresConfirmedCommit !== true) return false;
    return options ? await update(options) : await update();
  };

  const updateNotices = [];
  const explanation = "Доступна новая сборка. Страница обновится после подтверждения сохранения.";
  let updating = false;
  async function manualUpdateAvailable() {
    const current = await fetchBuildId(false, true);
    return /^\d+\.\d+\.\d+\+[a-f0-9]{12}$/.test(current) ? current !== version : null;
  }

  function setManualUpdateAvailable(available) {
    if (available && !updateNotices.length) {
      for (const buildLabel of document.querySelectorAll("[data-guru-build-label]")) {
        const notice = document.createElement("div");
        const message = document.createElement("small");
        message.className = "muted";
        message.setAttribute("role", "status");
        message.textContent = explanation;
        const button = document.createElement("button");
        button.type = "button";
        button.className = "small-btn";
        button.textContent = "Сохранить и обновить";
        button.setAttribute("data-guru-safe-update", "");
        button.addEventListener("click", requestManualUpdate);
        notice.append(message, " ", button);
        buildLabel.after(notice);
        updateNotices.push({ notice, message, button });
      }
    }
    for (const { notice } of updateNotices) notice.hidden = !available;
  }

  function showUpdateStatus(text, disabled) {
    for (const { message, button } of updateNotices) {
      message.textContent = text;
      button.disabled = disabled;
    }
  }

  const manualFailures = {
    active_editor: "Есть активное поле ввода. Завершите редактирование и нажмите кнопку ещё раз.",
    delete_pending: "Идёт удаление данных. Дождитесь завершения операции и повторите.",
    update_busy: "Предыдущая операция ещё выполняется. Дождитесь её завершения и повторите.",
    project_changed: "За время обновления сменился проект. Нажмите кнопку в нужном проекте.",
    save_conflict: "Обнаружена более новая версия проекта в другой вкладке. Не закрывайте эту вкладку. Сохраните копию своих изменений перед сверкой версий.",
    save_busy: "Есть неподтверждённая операция с данными. Дождитесь её завершения и повторите.",
    save_idb_unavailable: "Не удалось открыть IndexedDB или прочитать сохранённый проект. Оставьте вкладку открытой, проверьте доступ браузера к хранилищу и повторите.",
    save_storage_unavailable: "Браузер запретил доступ к локальному хранилищу. Разрешите хранение данных для GURU и повторите, не закрывая вкладку.",
    save_quota: "Хранилище браузера не приняло запись из-за нехватки места. Освободите место, не удаляя данные GURU, и повторите.",
    save_readback: "Записанный снимок не удалось подтвердить чтением. Оставьте вкладку открытой и повторите после проверки хранилища.",
    save_changed: "Во время записи появились новые изменения. Дождитесь окончания сохранения и нажмите ещё раз.",
    save_timeout: "Хранилище не подтвердило запись вовремя. Страница не обновилась. Оставьте вкладку открытой и повторите после завершения сохранения.",
    build_changed: "Новая сборка не подтвердилась после записи. Изменения не сброшены. Повторите после завершения установки.",
    save_failed: "Сохранение не подтверждено. Страница не обновилась. Проверьте локальное хранилище и повторите.",
  };

  async function requestManualUpdate() {
    if (updating) return;
    updating = true;
    let timer, controller, failure = "";
    showUpdateStatus("Проверяем сборку…", true);
    try {
      const current = await fetchBuildId(false, true);
      if (current === version) {
        setManualUpdateAvailable(false);
        showUpdateStatus(explanation, false);
        return;
      }
      if (!/^\d+\.\d+\.\d+\+[a-f0-9]{12}$/.test(current)) {
        showUpdateStatus("Не удалось подтвердить новую сборку. Проверьте, что GURU доступен на localhost:3000, и повторите.", false);
        return;
      }
      if (typeof window.guruReloadAfterSave !== "function" || window.guruReloadAfterSave.requiresConfirmedCommit !== true) {
        showUpdateStatus("Модуль подтверждения записи не загрузился. Оставьте вкладку открытой и повторите после загрузки приложения.", false);
        return;
      }
      showUpdateStatus("Ожидаем подтверждения сохранения…", true);
      controller = new AbortController();
      const timeout = new Promise(resolve => {
        timer = setTimeout(() => {
          failure = "save_timeout";
          controller.abort();
          resolve(false);
        }, 20000);
      });
      const confirmed = await Promise.race([timeout, reload({
        kind: "manual", signal: controller.signal,
        onFailure: code => { if (!controller.signal.aborted) failure = code; },
        confirmBuild: async () => await fetchBuildId(false, true) === current,
      })]);
      if (confirmed) return;
      showUpdateStatus(manualFailures[failure] || manualFailures.save_failed, false);
    } catch (error) {
      showUpdateStatus(manualFailures[failure] || manualFailures.save_failed, false);
    } finally {
      clearTimeout(timer);
      updating = false;
    }
  }

  let checking = false;
  async function checkCurrentDocument() {
    if (checking || updating || window.guruLocalUpdateHolding || document.visibilityState === "hidden") return;
    if (filesOnly) {
      checking = true;
      try {
        const available = await manualUpdateAvailable();
        if (available !== null && !updating) setManualUpdateAvailable(available);
      } finally {
        checking = false;
      }
      return;
    }
    const activeEditor = document.activeElement;
    if (!document.querySelector("[data-g4-reload-build]") &&
        activeEditor?.matches?.("input, textarea, [contenteditable='true']") &&
        (activeEditor.id !== "accessCodeInput" || activeEditor.value)) return;
    checking = true;
    try {
      const currentBuildId = await fetchBuildId();
      if (currentBuildId) {
        if (currentBuildId !== version && !window.guruLocalUpdateJoined) await reload();
        return;
      }
      const response = await fetch(new URL("./", scriptUrl), { cache: "no-store" });
      if (!response.ok) return;
      const html = await response.text();
      const documentVersion = html.match(/<script\b[^>]*\bsrc=["'][^"']*build-info\.js\?v=([^"']+)["']/i)?.[1];
      if (documentVersion && decodeURIComponent(documentVersion) !== version) await reload();
    } catch (error) {
      // Offline tabs keep their current workspace until the server is reachable.
    } finally {
      checking = false;
    }
  }

  window.addEventListener("focus", checkCurrentDocument);
  document.addEventListener("visibilitychange", checkCurrentDocument);
  document.addEventListener("focusout", checkCurrentDocument);
  window.setInterval(checkCurrentDocument, 30000);
})();
