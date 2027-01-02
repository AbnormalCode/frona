"use client";

import {
  createContext,
  useContext,
  useState,
  useEffect,
  useCallback,
  createElement,
} from "react";
import { setViewedTask } from "./sw-register";
import { useSearchParams } from "next/navigation";
import { api, getTask } from "./api-client";
import { sseBus, type GlobalSSEEvent } from "./sse-event-bus";
import { useNavigation, useSystemAgent } from "./navigation-context";
import { useNotifications } from "./notification-context";
import type { Attachment, ChatResponse, CreateChatRequest, TaskResponse } from "./types";


interface PendingMessage {
  content: string;
  attachments?: Attachment[];
}

const sessionStore = {
  activeTaskId: null as string | null,
  activeChatId: null as string | null,
  pendingMessage: null as PendingMessage | null,
};


interface SessionContextValue {
  activeChatId: string | null;
  activeChat: ChatResponse | null;
  setActiveChat: (chat: ChatResponse | null) => void;
  activeTaskId: string | null;
  activeTask: TaskResponse | null;
  agentId: string | null;
  createChat: (req: CreateChatRequest) => Promise<ChatResponse>;
  setPendingMessage: (message: string, attachments?: Attachment[]) => void;
  getPendingMessage: () => PendingMessage | null;
}

const SessionContext = createContext<SessionContextValue | null>(null);

export function SessionProvider({ children }: { children: React.ReactNode }) {
  const searchParams = useSearchParams();
  const chatIdParam = searchParams.get("id");
  const taskIdParam = searchParams.get("task");
  const agentParam = searchParams.get("agent");
  const [activeTask, setActiveTask] = useState<TaskResponse | null>(null);
  const activeChatId = chatIdParam ?? activeTask?.chat_id ?? null;
  const activeTaskId = taskIdParam;
  useEffect(() => {
    setViewedTask(activeTask);
    return () => setViewedTask(null);
  }, [activeTask]);
  const [activeChat, setActiveChat] = useState<ChatResponse | null>(null);
  const systemAgent = useSystemAgent();
  const agentId = activeChat?.agent_id ?? agentParam ?? systemAgent.id;
  const { updateChatTitle, updateAgent, addChatById, updateTaskInList, setActiveTab, standaloneChats, spaces, archivedChats } = useNavigation();
  const { addNotification } = useNotifications();

  const [prevActiveChatId, setPrevActiveChatId] = useState(activeChatId);
  const [prevAgentParam, setPrevAgentParam] = useState(agentParam);
  if (activeChatId !== prevActiveChatId) {
    setPrevActiveChatId(activeChatId);
    if (!activeChatId) {
      setActiveChat(null);
    } else {
      const found = standaloneChats.find(c => c.id === activeChatId)
        ?? spaces.flatMap(s => s.chats).find(c => c.id === activeChatId)
        ?? archivedChats.find(c => c.id === activeChatId)
        ?? null;
      setActiveChat(found);
    }
  }
  if (agentParam !== prevAgentParam) {
    setPrevAgentParam(agentParam);
    if (!agentParam && !activeChatId) {
      setActiveChat(null);
    }
  }

  const [prevTaskId, setPrevTaskId] = useState(taskIdParam);
  if (taskIdParam !== prevTaskId) {
    setPrevTaskId(taskIdParam);
    if (!taskIdParam) {
      setActiveTask(null);
    }
  }

  useEffect(() => {
    sessionStore.activeTaskId = taskIdParam;
  }, [taskIdParam]);

  useEffect(() => {
    sessionStore.activeChatId = activeChatId;
  }, [activeChatId]);

  useEffect(() => {
    if (taskIdParam) {
      setActiveTab("tasks");
    }
  }, [taskIdParam, setActiveTab]);

  useEffect(() => {
    if (!taskIdParam) return;
    let cancelled = false;
    getTask(taskIdParam)
      .then((t) => { if (!cancelled) setActiveTask(t); })
      .catch(() => { if (!cancelled) setActiveTask(null); });
    return () => { cancelled = true; };
  }, [taskIdParam]);

  // Fallback for deep-links not yet resolved from navigation context.
  useEffect(() => {
    if (!activeChatId || activeChat?.id === activeChatId) return;
    let cancelled = false;
    api.get<ChatResponse>(`/api/chats/${activeChatId}`)
      .then((chat) => { if (!cancelled) setActiveChat(chat); })
      .catch(() => { if (!cancelled) setActiveChat(null); });
    return () => { cancelled = true; };
  }, [activeChatId, activeChat]);

  useEffect(() => {
    const controller = new AbortController();
    sseBus.connect(controller.signal);

    const unsubscribe = sseBus.onGlobal((event: GlobalSSEEvent) => {
      switch (event.type) {
        case "title":
          setActiveChat((prev) =>
            prev && prev.id === event.chatId ? { ...prev, title: event.title } : prev,
          );
          updateChatTitle(event.chatId, event.title);
          break;
        case "entity_updated":
          if (event.table === "agent") {
            updateAgent(event.recordId, event.fields);
          } else if (event.table === "chat" && event.action === "created") {
            // Chats the server creates on its own — an inbound call an agent
            // answered, a message arriving on a channel — would otherwise
            // show up in the sidebar only after a full reload.
            addChatById(event.recordId);
          } else if (
            event.table === "chat" &&
            event.action === "updated" &&
            event.recordId === sessionStore.activeChatId
          ) {
            // Covers a live call transfer flipping this chat's agent_id
            // (and anything else that changes it) while it's open — refetch
            // so the header's shown agent updates without a reload. Uses
            // sessionStore rather than the closed-over activeChatId: this
            // handler is set up once on mount, so the destructured value
            // would be stale on every navigation after the first.
            api.get<ChatResponse>(`/api/chats/${event.recordId}`)
              .then((chat) => setActiveChat(chat))
              .catch(() => {});
          }
          break;
        case "task_update":
          updateTaskInList(event.taskId, {
            status: event.status,
            title: event.title,
            chat_id: event.chatId,
            result_summary: event.resultSummary,
          });
          if (event.taskId && sessionStore.activeTaskId && event.taskId === sessionStore.activeTaskId) {
            getTask(event.taskId)
              .then((t) => setActiveTask(t))
              .catch(() => {});
          }
          break;
        case "inference_count":
        case "activity_changed":
          break;
        case "notification": {
          const notif = event.notification;
          // Suppress the bell entry when the user is already actively viewing
          // the chat it's for (window focused/visible). Mark it read server-
          // side so it doesn't resurface as unread on reload, and skip adding
          // it to the feed. Everything else (other chat, unfocused, non-Agent)
          // still notifies.
          const viewingActiveChat =
            notif.data?.type === "Agent" &&
            notif.data.chat_id === sessionStore.activeChatId &&
            typeof document !== "undefined" &&
            (document.visibilityState === "visible" || document.hasFocus());
          if (viewingActiveChat) {
            api.post(`/api/notifications/${notif.id}/read`, {}).catch(() => {});
          } else {
            addNotification(notif);
          }
          break;
        }
      }
    });

    return () => {
      unsubscribe();
      controller.abort();
    };
  }, [updateChatTitle, updateAgent, addChatById, updateTaskInList, addNotification]);

  const setPendingMessage = useCallback((message: string, attachments?: Attachment[]) => {
    sessionStore.pendingMessage = { content: message, attachments };
  }, []);

  const getPendingMessage = useCallback(() => {
    const msg = sessionStore.pendingMessage;
    sessionStore.pendingMessage = null;
    return msg;
  }, []);

  const createChat = useCallback(async (req: CreateChatRequest) => {
    return await api.post<ChatResponse>("/api/chats", req);
  }, []);

  return createElement(
    SessionContext.Provider,
    {
      value: {
        activeChatId,
        activeChat,
        setActiveChat,
        activeTaskId,
        activeTask,
        agentId,
        createChat,
        setPendingMessage,
        getPendingMessage,
      },
    },
    children,
  );
}

export function useSession(): SessionContextValue {
  const ctx = useContext(SessionContext);
  if (!ctx) throw new Error("useSession must be used within SessionProvider");
  return ctx;
}
