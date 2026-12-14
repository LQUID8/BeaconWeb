(() => {
  if (window.__BEACONWEB_INIT__) return;
  window.__BEACONWEB_INIT__ = true;

  // Support Ctrl+R / F5 to manually reload the webview.
  window.addEventListener(
    "keydown",
    (event) => {
      const isF5 = event.key === "F5";
      const isCtrlR =
        (event.ctrlKey || event.metaKey) &&
        !event.altKey &&
        event.key.toLowerCase() === "r";

      if (isF5 || isCtrlR) {
        event.preventDefault();
        window.location.reload();
      }
    },
    true
  );

  // Only run WhatsApp Web observers on whatsapp.com hosts.
  if (!window.location.hostname.endsWith("whatsapp.com")) {
    return;
  }

  // --- 1. Unread message count tracking via MutationObserver on document.title ---
  let lastUnreadCount = -1;

  function invokeBackend(cmd, args) {
    try {
      if (window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function") {
        window.__TAURI_INTERNALS__.invoke(cmd, args).catch(() => {});
      } else if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function") {
        window.__TAURI__.core.invoke(cmd, args).catch(() => {});
      }
    } catch (_) {
      // Ignore transient IPC errors during page transitions.
    }
  }

  function parseUnreadCount(title) {
    if (!title) return 0;
    const match = title.match(/^\((\d+)\)/);
    return match ? parseInt(match[1], 10) || 0 : 0;
  }

  function syncUnreadCount() {
    const count = parseUnreadCount(document.title);
    if (count !== lastUnreadCount) {
      lastUnreadCount = count;
      invokeBackend("update_unread_count", { count });
    }
  }

  let titleObserver = null;
  function attachTitleObserver() {
    const titleEl = document.querySelector("title");
    if (!titleEl) return;

    if (titleObserver) {
      titleObserver.disconnect();
    }
    titleObserver = new MutationObserver(() => {
      syncUnreadCount();
    });
    titleObserver.observe(titleEl, {
      subtree: true,
      characterData: true,
      childList: true,
    });
    syncUnreadCount();
  }

  function initObservers() {
    attachTitleObserver();

    // Watch <head> in case WhatsApp replaces the <title> element dynamically.
    if (document.head) {
      const headObserver = new MutationObserver(() => {
        attachTitleObserver();
      });
      headObserver.observe(document.head, { childList: true });
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", initObservers, { once: true });
  } else {
    initObservers();
  }
  window.addEventListener("load", syncUnreadCount, { once: true });

  // --- 2. Auto-reload when navigator.onLine transitions back online while stuck ---
  let wasOffline = !navigator.onLine;
  let reconnectTimer = null;

  window.addEventListener("offline", () => {
    wasOffline = true;
  });

  function isStuckOfflineOrError() {
    const appRoot = document.getElementById("app");
    if (!appRoot || appRoot.childElementCount === 0) {
      return true;
    }

    const bodyText = (document.body && document.body.innerText ? document.body.innerText : "").toLowerCase();
    const errorIndicators = [
      "computer not connected",
      "make sure your computer has an active internet connection",
      "trying to reach phone",
      "unable to connect",
      "something went wrong",
      "unexpected error",
    ];
    return errorIndicators.some((phrase) => bodyText.includes(phrase));
  }

  window.addEventListener("online", () => {
    if (!navigator.onLine) return;
    if (reconnectTimer) clearTimeout(reconnectTimer);

    // Give WhatsApp Web a brief moment to reconnect cleanly; reload if still stuck.
    reconnectTimer = setTimeout(() => {
      if (navigator.onLine && (wasOffline || isStuckOfflineOrError())) {
        if (isStuckOfflineOrError()) {
          window.location.reload();
        }
      }
      wasOffline = false;
    }, 2000);
  });
})();
