import { api } from "./api-client";

export function urlBase64ToUint8Array(base64String: string): Uint8Array {
  const padding = "=".repeat((4 - (base64String.length % 4)) % 4);
  const base64 = (base64String + padding).replace(/-/g, "+").replace(/_/g, "/");
  const rawData = atob(base64);
  const outputArray = new Uint8Array(rawData.length);
  for (let i = 0; i < rawData.length; ++i) {
    outputArray[i] = rawData.charCodeAt(i);
  }
  return outputArray;
}

const ownerKey = "frona.push.owner";
const endpointKey = "frona.push.endpoint";

export function rememberPush(userId: string, sub: PushSubscription) {
  localStorage.setItem(ownerKey, userId);
  localStorage.setItem(endpointKey, sub.endpoint);
}

export function forgetPush() {
  localStorage.removeItem(ownerKey);
  localStorage.removeItem(endpointKey);
}

async function reconcile(userId: string, force: boolean, cancelled: () => boolean) {
  const reg = await navigator.serviceWorker.ready;
  if (!reg.pushManager || cancelled()) return;
  let sub = await reg.pushManager.getSubscription();
  if (cancelled()) return;
  const owner = localStorage.getItem(ownerKey);
  const previous = localStorage.getItem(endpointKey);
  if (owner && owner !== userId) {
    await sub?.unsubscribe();
    forgetPush();
    return;
  }
  // Adopt existing installations, but never opt in a device without consent.
  if (!sub) {
    if (!owner || Notification.permission !== "granted") return;
    const { public_key } = await api.get<{ public_key: string | null }>(
      "/api/push/vapid-public-key",
    );
    if (!public_key || cancelled() || localStorage.getItem(ownerKey) !== userId) return;
    sub = await reg.pushManager.subscribe({
      userVisibleOnly: true,
      applicationServerKey: urlBase64ToUint8Array(public_key) as BufferSource,
    });
    if (localStorage.getItem(ownerKey) !== userId) {
      await sub.unsubscribe();
      return;
    }
  }
  if (cancelled() || (!force && previous === sub.endpoint)) return;
  if (previous && previous !== sub.endpoint) {
    await api.post("/api/push/unsubscribe", { endpoint: previous });
  }
  if (cancelled()) return;
  await api.post("/api/push/subscribe", sub.toJSON());
  if (!cancelled()) rememberPush(userId, sub);
}

let stopWatching: (() => void) | undefined;

export function watchDevicePush(userId: string) {
  if (!navigator.serviceWorker) return;
  stopWatching?.();
  let stopped = false;
  let needsRetry = false;
  let pending = Promise.resolve();
  function sync(force: boolean) {
    pending = pending.then(async () => {
      try {
        await reconcile(userId, force || needsRetry, () => stopped);
        needsRetry = false;
      } catch (err) {
        needsRetry = true;
        console.warn("[push] Could not sync subscription", err);
      }
    });
  }
  function changed(event: MessageEvent) {
    if (event.data?.type === "frona:push-change") sync(true);
  }
  function resume() {
    if (document.visibilityState === "visible") sync(false);
  }
  navigator.serviceWorker.addEventListener("message", changed);
  document.addEventListener("visibilitychange", resume);
  sync(true);
  stopWatching = () => {
    stopped = true;
    navigator.serviceWorker.removeEventListener("message", changed);
    document.removeEventListener("visibilitychange", resume);
  };
  return stopWatching;
}

export async function clearDevicePush() {
  stopWatching?.();
  const previous = localStorage.getItem(endpointKey);
  forgetPush();
  const reg = await navigator.serviceWorker?.getRegistration();
  const sub = await reg?.pushManager?.getSubscription();
  const endpoint = sub?.endpoint ?? previous;
  await Promise.allSettled([
    sub?.unsubscribe(),
    endpoint && api.post("/api/push/unsubscribe", { endpoint }),
    reg?.getNotifications?.().then((items) => items.forEach((item) => item.close())),
  ]);
}
