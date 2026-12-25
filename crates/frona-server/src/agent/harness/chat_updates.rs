//! Publish committed chat lifecycle changes through the existing Frona event stream.
use crate::{
    chat::{
        broadcast::{BroadcastEventKind, EventSender},
        message::models::MessageResponse,
        service::ChatService,
    },
    core::error::AppError,
    inference::tool_loop::{InferenceEvent, InferenceEventKind as Kind, PauseReason},
};
use frona_harness::{
    harness::hooks::{HarnessHook, *},
    session::SessionHistory,
};
use std::{collections::HashMap, sync::Weak};

use super::Harness;

pub(super) struct ChatUpdates {
    task_chat: bool,
    harness: Weak<Harness>,
    chat: String,
    service: ChatService,
    user: String,
    events: EventSender,
    assistants: HashMap<String, String>,
}

impl ChatUpdates {
    pub(super) fn new(
        task_chat: bool,
        harness: Weak<Harness>,
        chat: String,
        service: ChatService,
        user: String,
        events: EventSender,
        history: &SessionHistory,
    ) -> Self {
        let assistants = history
            .turns
            .iter()
            .filter_map(|t| Some((t.id.clone(), t.assistant_message_id.clone()?)))
            .collect();
        Self {
            task_chat,
            harness,
            chat,
            service,
            user,
            events,
            assistants,
        }
    }
    fn changed(&self, id: &EventId) {
        if self.task_chat {
            return;
        }
        self.events.send_kind(BroadcastEventKind::SessionChanged {
            session: id.session,
            cursor: id.sequence + 1,
        });
    }
    async fn message(&self, id: &str) -> Result<MessageResponse, AppError> {
        self.service.session_message_response(&self.user, id).await
    }
    /// Web Push for a finished reply, and approval notifications for a paused
    /// one. Task chats are surfaced by the task executor instead.
    async fn notify(&self, message_id: &str, paused: bool) {
        if self.task_chat {
            return;
        }
        if !paused {
            self.service
                .notify_session_reply(&self.user, message_id)
                .await;
            return;
        }
        let Some(harness) = self.harness.upgrade() else {
            return;
        };
        match self.message(message_id).await {
            Ok(message) => {
                harness
                    .surface_pending_hitls(
                        &self.user,
                        &self.chat,
                        message.agent_id.as_deref(),
                        &message.tool_calls,
                    )
                    .await
            }
            Err(error) => tracing::warn!(%error, "Could not surface pending approval"),
        }
    }
    fn send(&self, kind: Kind) {
        self.events.send(InferenceEvent { kind })
    }
}

#[async_trait::async_trait]
impl HarnessHook for ChatUpdates {
    async fn on_input(&mut self, event: &Event<InputEvent>) -> HookResult {
        self.changed(&event.id);
        if let InputEvent::Delivered { message_id, .. } = &event.data {
            if self.task_chat && self.service.find_message(message_id).await?.is_none() {
                return Ok(());
            }
            self.events.send_kind(BroadcastEventKind::ChatMessage {
                message: self.message(message_id).await?,
            });
        }
        Ok(())
    }
    async fn on_hitl(&mut self, event: &Event<HitlEvent>) -> HookResult {
        self.changed(&event.id);
        Ok(())
    }
    async fn on_host_reply(&mut self, event: &Event<HostReply>) -> HookResult {
        self.send(Kind::Done {
            message: self.message(&event.data.message_id).await?,
        });
        Ok(())
    }
    async fn on_turn(&mut self, event: &Event<TurnEvent>) -> HookResult {
        self.changed(&event.id);
        let Some(turn) = event.turn.as_ref() else {
            return Ok(());
        };
        if let TurnEvent::Started {
            assistant_message_id,
            ..
        } = &event.data
        {
            self.assistants
                .insert(turn.clone(), assistant_message_id.clone());
            self.send(Kind::Start);
            return Ok(());
        }
        let id = self.assistants.get(turn);
        let kind = match &event.data {
            TurnEvent::Suspended { .. } if id.is_some() => Kind::Paused {
                reason: PauseReason::Hitl,
                message: self.message(id.unwrap()).await?,
            },
            TurnEvent::Resumed if id.is_some() => Kind::Resume {
                message: self.message(id.unwrap()).await?,
            },
            TurnEvent::Completed { .. } | TurnEvent::Handoff { .. } if id.is_some() => Kind::Done {
                message: self.message(id.unwrap()).await?,
            },
            TurnEvent::Failed { reason } => Kind::Failed {
                error: crate::chat::message::error::MessageError::from(&AppError::Internal(
                    reason.clone(),
                )),
                message_id: id.cloned().unwrap_or_default(),
            },
            TurnEvent::Cancelled | TurnEvent::CommandHandled { .. } => Kind::Cancelled {
                reason: "Turn ended".into(),
            },
            _ => return Ok(()),
        };
        self.send(kind);
        match (&event.data, id) {
            (TurnEvent::Suspended { .. }, Some(id)) => self.notify(id, true).await,
            (TurnEvent::Completed { .. }, Some(id)) => self.notify(id, false).await,
            _ => {}
        }
        Ok(())
    }
    async fn on_tool_call(&mut self, event: &Event<ToolStarted>) -> HookResult {
        let call = self
            .service
            .get_tool_call(&event.data.call.id)
            .await?
            .ok_or("missing committed tool call")?;
        self.send(Kind::ToolCall {
            id: call.id,
            provider_call_id: call.provider_call_id,
            name: call.name,
            arguments: call.arguments,
            description: call.description,
        });
        Ok(())
    }
    async fn on_tool_result(&mut self, event: &Event<ToolObservation>) -> HookResult {
        let call = self
            .service
            .get_tool_call(&event.data.call.id)
            .await?
            .ok_or("missing committed tool result")?;
        self.send(Kind::ToolResult {
            id: call.id,
            name: call.name,
            result: call.result,
            success: call.success,
        });
        Ok(())
    }
}
