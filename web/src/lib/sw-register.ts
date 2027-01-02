"use client";

let viewedTask: { id: string; chat_id: string | null } | null = null;

export function setViewedTask(task: typeof viewedTask) {
  viewedTask = task;
}

let reloadingForSw = false;
let foregroundResponderInstalled = false;
let navigateHandler: ((path: string) => void) | null = null;

/**
 * Route used when a notification tap asks this window to show a page. Set by
 * the app shell to the Next router so the switch is client-side; without one
 * the page does a full load.
 */
export function setNotificationNavigator(handler: ((path: string) => void) | null) {
  navigateHandler = handler;
}

/**
 * Answer the service worker's "are you looking at this?" checks.
 *
 * The worker suppresses a push notification only when a page confirms it is
 * foregrounded on the page the push links to. It cannot determine that itself:
 * `WindowClient.visibilityState` stays "visible" on Android when the screen is
 * locked or the app is behind another one, which silently swallowed every push
 * that arrived while the phone was idle. The page can answer accurately, so it
 * does — and if it is backgrounded or frozen this handler simply does not run
 * in time, which the worker reads as "not viewing" and notifies.
 */
function installForegroundResponder() {
  if (foregroundResponderInstalled) return;
  foregroundResponderInstalled = true;

  navigator.serviceWorker.addEventListener("message", (event) => {
    const data = event.data as { type?: string; url?: string } | undefined;
    const port = event.ports?.[0];
    if (data?.type === "frona:foreground-check") {
      port?.postMessage({ viewing: isViewing(data.url ?? "/") });
    } else if (data?.type === "frona:navigate") {
      port?.postMessage({ ok: navigateTo(data.url ?? "/") });
    }
  });
}

/**
 * Show `targetUrl` in this window in response to a notification tap. The
 * service worker asks rather than calling `WindowClient.navigate()` itself,
 * because that throws for a window it does not control — common on Android —
 * and left taps doing nothing.
 */
function navigateTo(targetUrl: string): boolean {
  try {
    const target = new URL(targetUrl, window.location.origin);
    if (target.origin !== window.location.origin) return false;
    const path = target.pathname + target.search + target.hash;
    if (navigateHandler) {
      navigateHandler(path);
    } else {
      window.location.assign(path);
    }
    return true;
  } catch {
    return false;
  }
}

/** True when this window is focused, visible, and already on `targetUrl`. */
function isViewing(targetUrl: string): boolean {
  try {
    if (document.visibilityState !== "visible") return false;
    if (!document.hasFocus()) return false;

    const target = new URL(targetUrl, window.location.origin);
    if (window.location.pathname !== target.pathname) return false;
    // Chat deep-links identify the conversation by `?id=`; a different chat is
    // a different page as far as notifications are concerned.
    const current = new URLSearchParams(window.location.search);
    const task = current.get("task");
    const targetTask = target.searchParams.get("task");
    if (targetTask) return targetTask === task;
    const chat = current.get("id") ??
      (task && viewedTask?.id === task ? viewedTask.chat_id : null);
    const targetChat = target.searchParams.get("id");
    return targetChat ? targetChat === chat : !task && !chat;
  } catch {
    return false;
  }
}

export async function registerServiceWorker(): Promise<ServiceWorkerRegistration | null> {
  if (typeof window === "undefined") return null;
  if (!("serviceWorker" in navigator)) return null;

  installForegroundResponder();

  // When an UPDATED worker takes control (via skipWaiting + clients.claim),
  // reload once so the page is driven by the up-to-date worker. Skip the
  // first-ever install (no prior controller) to avoid a needless reload, and
  // guard against loops.
  const hadController = !!navigator.serviceWorker.controller;
  navigator.serviceWorker.addEventListener("controllerchange", () => {
    if (reloadingForSw || !hadController) return;
    reloadingForSw = true;
    window.location.reload();
  });

  try {
    const registration = await navigator.serviceWorker.register("/sw.js", {
      scope: "/",
    });
    console.log("[sw] Service Worker registered:", registration.scope);

    // Proactively check for an updated worker on load, rather than waiting for
    // the browser's periodic (~24h) check — otherwise SW behaviour changes can
    // linger for a day.
    registration.update().catch(() => {});

    return registration;
  } catch (err) {
    console.error("[sw] Service Worker registration failed:", err);
    return null;
  }
}