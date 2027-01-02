import { afterEach, expect, it, vi } from "vitest";
import { api } from "../api-client";
import { clearDevicePush, rememberPush, watchDevicePush } from "../device-push";
import { registerServiceWorker, setViewedTask } from "../sw-register";

vi.mock("../api-client", () => ({ api: { get: vi.fn(), post: vi.fn() } }));

function setup() {
  const sub = {
    endpoint: "new", unsubscribe: vi.fn(), toJSON: () => ({ endpoint: "new" }),
  } as unknown as PushSubscription;
  const manager = {
    getSubscription: vi.fn<() => Promise<PushSubscription | null>>().mockResolvedValue(sub),
    subscribe: vi.fn().mockResolvedValue(sub),
  };
  const reg = { pushManager: manager, update: async () => {} };
  const worker = Object.assign(new EventTarget(), {
    getRegistration: async () => reg, ready: Promise.resolve(reg), register: async () => reg,
  });
  vi.stubGlobal("navigator", { serviceWorker: worker });
  vi.stubGlobal("Notification", { permission: "granted" });
  return { sub, manager, worker };
}

let stop: (() => void) | undefined;
afterEach(() => {
  stop?.();
  localStorage.clear();
  vi.restoreAllMocks();
  vi.clearAllMocks();
  vi.unstubAllGlobals();
});

it("replaces a rotated endpoint via the authenticated client", async () => {
  const { sub } = setup();
  rememberPush("a", { endpoint: "old" } as PushSubscription);
  stop = watchDevicePush("a");
  await vi.waitFor(() => expect(api.post).toHaveBeenCalledWith("/api/push/subscribe", sub.toJSON()));
  expect(api.post).toHaveBeenCalledWith("/api/push/unsubscribe", { endpoint: "old" });
});

it("renews on a worker signal only after device opt-in", async () => {
  const { sub, manager, worker } = setup();
  manager.getSubscription.mockResolvedValue(null);
  vi.mocked(api.get).mockResolvedValue({ public_key: "AQID" });
  stop = watchDevicePush("a");
  await vi.waitFor(() => expect(manager.getSubscription).toHaveBeenCalled());
  expect(manager.subscribe).not.toHaveBeenCalled();
  rememberPush("a", sub);
  worker.dispatchEvent(new MessageEvent("message", { data: { type: "frona:push-change" } }));
  await vi.waitFor(() => expect(manager.subscribe).toHaveBeenCalledOnce());
  expect(api.post).toHaveBeenCalledWith("/api/push/subscribe", sub.toJSON());
});

it("unsubscribes locally even when server cleanup fails", async () => {
  const { sub } = setup();
  rememberPush("a", sub);
  vi.mocked(api.post).mockRejectedValueOnce(new Error("offline"));
  await clearDevicePush();
  expect(sub.unsubscribe).toHaveBeenCalledOnce();
  expect(api.post).toHaveBeenCalledWith("/api/push/unsubscribe", { endpoint: "new" });
  expect(localStorage.length).toBe(0);
});

it("does not transfer a known subscription across accounts", async () => {
  const { sub } = setup();
  rememberPush("a", sub);
  stop = watchDevicePush("b");
  await vi.waitFor(() => expect(sub.unsubscribe).toHaveBeenCalledOnce());
  expect(api.post).not.toHaveBeenCalled();
});

it("matches the visible task and its resolved chat only while focused", async () => {
  const { worker } = setup();
  await registerServiceWorker();
  history.replaceState({}, "", "/chat?task=A");
  const focus = vi.spyOn(document, "hasFocus").mockReturnValue(true);
  setViewedTask({ id: "A", chat_id: "chatA" });
  function check(url: string, viewing: boolean) {
    const postMessage = vi.fn();
    worker.dispatchEvent(new MessageEvent("message", {
      data: { type: "frona:foreground-check", url },
      ports: [{ postMessage } as unknown as MessagePort],
    }));
    expect(postMessage).toHaveBeenCalledWith({ viewing });
  }
  check("/chat?task=B", false);
  check("/chat?task=A", true);
  check("/chat?id=chatA", true);
  check("/chat?id=chatB", false);
  focus.mockReturnValue(false);
  check("/chat?task=A", false);
  setViewedTask(null);
});
