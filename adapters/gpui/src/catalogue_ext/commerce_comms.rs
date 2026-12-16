use std::{collections::BTreeSet, path::Path, time::Duration};

use ely_gpui_component::{
    account::{
        Account, AccountSwitcher, BillingHistory, Invitation, InvitationList, Invoice,
        InvoiceState, LoginForm, MagicLinkForm, Member as AccountMember, ProfileCard,
        Role as AccountRole, Session, SessionList, SignupForm, TeamMemberTable, TwoFactorInput,
    },
    agent::{
        AgentStep, AgentStepList, ArtifactPanel, BrowserPreview, ChangeState, Checkpoint,
        CheckpointList, FileChange, FileChangeCard, McpServer, McpServerList, Memory, MemoryPanel,
        RegisteredTool, SandboxState, SandboxStatus, ServerState, ToolAccess, ToolApprovalDialog,
        ToolCallCard, ToolRegistry,
    },
    buttons::{Button, ButtonVariant},
    chat::{
        Attachment, AttachmentChip, ChatContainer, CitationBadge, CodeBlock, Conversation,
        ConversationList, ErrorMessage, FollowUpSuggestions, ImageMessage, MessageAvatar,
        MessageBubble, MessageHeader, PromptInput, QuoteReply, Role as ChatRole, SearchProgress,
        SharedConversationView, Source, StepState, StreamingText, SuggestionChips, ThinkingBlock,
        WelcomeScreen,
    },
    collab::{
        AccessList, AnnotatedText, Annotation, Comment, CommentSidebar, CommentThread, EditMode,
        InviteInput, LinkAccess, Member as CollabMember, Peer, PresenceAvatars, Reaction,
        Role as CollabRole, ShareDialog, SuggestionMode, Thread,
    },
    data_display::{Avatar, Presence},
    forms::{Choice, FormField, Input, InputEvent, TextInput},
    layout::v_stack,
    mail::{
        Contact, Label as MailLabel, LabelPicker, Mail, MailComposer, MailList, MailReader,
        MailThreadView, Mailbox, MailboxList, Message as MailMessage, ScheduleSend,
        SignatureEditor, SnoozePicker,
    },
    messaging::{
        CallControls, ChannelHeader, ChannelItem, ChannelList, ChatMessage, ChatRow, ClearAfter,
        Delivery, DirectMessageItem, Gif, GifPicker, Gifs, IncomingCallDialog, Member as MsgMember,
        MemberList, MessageThread, OnlineStatus, ParticipantTile, PinnedMessage, PinnedMessages,
        ReadReceipt, ScreenShareView, Status as MsgStatus, StatusSetter, Sticker, StickerPack,
        StickerPicker, ThreadPanel,
    },
    primitives::IconName,
    theme::ControlSize,
    typography::Paragraph,
};
use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Entity, ImageSource, InteractiveElement,
    IntoElement, ParentElement, SharedString, SharedUri, Styled, Subscription, WeakEntity, Window,
    div, px,
};
use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::{
    catalogue::{
        CatalogueView, best_body, best_label, best_title, extract_choices, extract_item_objects,
        non_empty_or, prop_bool, prop_disabled, prop_f64, prop_str, value_to_f64,
    },
    dashboard::ScreenNode,
};

fn image_source(raw: &str) -> ImageSource {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        SharedUri::from(raw.to_owned()).into()
    } else {
        Path::new(raw).into()
    }
}

fn maybe_image(s: Option<&str>) -> Option<ImageSource> {
    s.filter(|raw| raw.contains('/') || raw.contains('.'))
        .map(image_source)
}

fn obj_str(obj: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| {
        obj.get(*k).and_then(|v| match v {
            Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
    })
}

fn obj_bool(obj: &Map<String, Value>, key: &str) -> bool {
    obj.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn attachment_bytes(file: &Map<String, Value>) -> u64 {
    if let Some(bytes) = file.get("bytes").and_then(Value::as_u64) {
        return bytes;
    }
    let Some(raw) = file
        .get("size")
        .or_else(|| file.get("content"))
        .and_then(Value::as_str)
    else {
        return 0;
    };
    let lower = raw.trim().to_ascii_lowercase();
    let number: String = lower
        .chars()
        .take_while(|character| character.is_ascii_digit() || *character == '.')
        .collect();
    let Some(number) = number.parse::<f64>().ok().filter(|value| value.is_finite()) else {
        return 0;
    };
    let multiplier = if lower.contains("gb") {
        1_000_000_000.
    } else if lower.contains("mb") {
        1_000_000.
    } else if lower.contains("kb") {
        1_000.
    } else {
        1.
    };
    (number.max(0.) * multiplier) as u64
}

fn arr_objs(node: &ScreenNode, key: &str) -> Vec<Map<String, Value>> {
    node.props
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| v.as_object().cloned()).collect())
        .unwrap_or_default()
}

fn parse_money(raw: Option<&str>) -> f64 {
    raw.and_then(|s| {
        let norm = s.replace('\u{2212}', "-");
        value_to_f64(&Value::String(norm))
    })
    .filter(|v| v.is_finite())
    .unwrap_or(0.0)
}

fn parse_presence(raw: Option<&str>) -> Presence {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("away") => Presence::Away,
        Some("busy") | Some("dnd") => Presence::Busy,
        Some("offline") => Presence::Offline,
        _ => Presence::Online,
    }
}

fn parse_step_state(raw: Option<&str>) -> StepState {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("done" | "complete" | "completed" | "success") => StepState::Done,
        Some("working" | "running" | "active" | "in_progress") => StepState::Working,
        Some("failed" | "error") => StepState::Failed,
        _ => StepState::Waiting,
    }
}

fn parse_timestamp(raw: Option<&str>) -> Timestamp {
    raw.and_then(|s| s.parse::<Timestamp>().ok())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

fn parse_collab_role(raw: Option<&str>) -> CollabRole {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("edit" | "editor") => CollabRole::Edit,
        Some("comment" | "commenter") => CollabRole::Comment,
        _ => CollabRole::View,
    }
}

fn collab_role_str(role: CollabRole) -> &'static str {
    match role {
        CollabRole::View => "view",
        CollabRole::Comment => "comment",
        CollabRole::Edit => "edit",
    }
}

fn safe_ratio(val: Option<f64>, fallback: f32) -> f32 {
    val.filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| v as f32)
        .unwrap_or(fallback)
}

fn thread_message(eid: &SharedString, suffix: &str, item: &Map<String, Value>) -> AnyElement {
    let author =
        obj_str(item, &["author", "name", "label", "from"]).unwrap_or_else(|| "User".into());
    let content = obj_str(item, &["content", "text", "body"]).unwrap_or_default();
    let id: SharedString = format!("{eid}-{suffix}").into();
    let mut message = ChatMessage::new(gpui::ElementId::from(id), author, Timestamp::UNIX_EPOCH)
        .child(Paragraph::new(content));
    if let Some(time) = obj_str(item, &["time", "at", "timestamp"]) {
        message = message.time_label(time);
    }
    message.into_any_element()
}

fn keyed_text_input(
    eid: &SharedString,
    suffix: impl Into<SharedString>,
    label: &str,
    placeholder: &str,
    initial: &str,
    multiline: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextInput> {
    let suffix = suffix.into();
    let label = label.to_owned();
    let ph = placeholder.to_owned();
    let init = initial.to_owned();
    window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), suffix),
        cx,
        move |window, cx| {
            let mut ti = TextInput::new(window, cx).placeholder(ph).label(label);
            if multiline {
                ti = ti.multi_line(2, 6);
            }
            if !init.is_empty() {
                ti.set_text(init, cx);
            }
            ti.set_disabled(disabled, cx);
            ti
        },
    )
}

struct ToolRegistryQuery {
    input: Entity<TextInput>,
    query: String,
    subscription: Option<Subscription>,
}

fn tool_registry_query(
    eid: &SharedString,
    placeholder: &str,
    disabled: bool,
    state_key: &str,
    node_type: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ToolRegistryQuery> {
    let placeholder = placeholder.to_owned();
    let state = window.use_keyed_state(
        (gpui::ElementId::from(eid.clone()), "tool-registry-query"),
        cx,
        move |window, cx| ToolRegistryQuery {
            input: cx.new(|cx| {
                TextInput::new(window, cx)
                    .label("Search tools")
                    .placeholder(placeholder)
            }),
            query: String::new(),
            subscription: None,
        },
    );
    let input = state.read(cx).input.clone();
    input.update(cx, |input, cx| input.set_disabled(disabled, cx));
    if state.read(cx).subscription.is_none() {
        let query_state = state.clone();
        let event_view = view.clone();
        let event_key = state_key.to_owned();
        let event_type = node_type.to_owned();
        let subscription = cx.subscribe(&input, move |input, event: &InputEvent, cx| {
            if *event != InputEvent::Changed {
                return;
            }
            let query = input.read(cx).text().to_owned();
            query_state.update(cx, |state, cx| {
                state.query = query.clone();
                cx.notify();
            });
            emit_event(
                &event_view,
                &event_key,
                &event_type,
                "ely:change",
                json!({"name":"tool-filter","value":query,"type":"search"}),
                cx,
            );
        });
        state.update(cx, |state, cx| {
            state.subscription = Some(subscription);
            cx.notify();
        });
    }
    state
}

fn emit_event(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    ntype: &str,
    event: &str,
    val: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, ntype, event, val, cx);
    });
}

fn dialog_open(view_state: &CatalogueView, state_key: &str, node: &ScreenNode) -> bool {
    view_state
        .value(state_key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| prop_bool(node, "open"))
}

fn close_dialog_and_emit(
    view: &WeakEntity<CatalogueView>,
    state_key: &str,
    nid: &str,
    ntype: &str,
    val: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.set_value(state_key, Value::Bool(false), cx);
        this.trigger_event(nid, ntype, "ely:action", val, cx);
    });
}

fn extract_account_roles(node: &ScreenNode) -> Vec<AccountRole> {
    let opts = node
        .props
        .get("options")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| {
            arr_objs(node, "fields")
                .into_iter()
                .find_map(|f| f.get("options").and_then(Value::as_array).cloned())
        })
        .unwrap_or_default();
    let mut roles: Vec<AccountRole> = opts
        .into_iter()
        .enumerate()
        .filter_map(|(ix, opt)| {
            let obj = opt.as_object()?;
            let name = obj_str(obj, &["label", "title", "name", "value"])
                .unwrap_or_else(|| format!("Role {}", ix + 1));
            let key =
                obj_str(obj, &["value", "id", "name"]).unwrap_or_else(|| name.to_ascii_lowercase());
            let description = obj_str(obj, &["text", "hint"]).unwrap_or_default();
            Some(AccountRole {
                key: key.into(),
                name: name.into(),
                description: description.into(),
            })
        })
        .collect();
    if roles.is_empty() {
        roles.push(AccountRole {
            key: "member".into(),
            name: "Member".into(),
            description: "".into(),
        });
    }
    roles
}

fn resolve_role_key(
    roles: &[AccountRole],
    raw: Option<&str>,
    default_key: &SharedString,
) -> SharedString {
    let Some(raw) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return default_key.clone();
    };
    roles
        .iter()
        .find(|r| {
            r.key.as_ref().eq_ignore_ascii_case(raw) || r.name.as_ref().eq_ignore_ascii_case(raw)
        })
        .map(|r| r.key.clone())
        .unwrap_or_else(|| default_key.clone())
}

fn render_message_bubbles(node: &ScreenNode, eid: &SharedString) -> AnyElement {
    let items = extract_item_objects(node);
    let mut col = v_stack().gap_3();
    if items.is_empty() {
        if let Some(body) = best_body(node) {
            let mut bubble = MessageBubble::new(ChatRole::Assistant);
            bubble = bubble.child(Paragraph::new(body));
            col = col.child(bubble);
        }
        return col.into_any_element();
    }
    for (ix, item) in items.iter().enumerate() {
        let role = match obj_str(item, &["role"]).as_deref() {
            Some("user") => ChatRole::User,
            Some("system") => ChatRole::System,
            Some("error") => ChatRole::Error,
            _ => ChatRole::Assistant,
        };
        let author = obj_str(item, &["author", "label"]).unwrap_or_else(|| match role {
            ChatRole::User => "User".into(),
            ChatRole::System => "System".into(),
            ChatRole::Error => "Error".into(),
            ChatRole::Assistant => "Assistant".into(),
        });
        let content = obj_str(item, &["content", "text", "body"]).unwrap_or_default();
        let mut bubble = MessageBubble::new(role)
            .avatar(MessageAvatar::new(
                (gpui::ElementId::from(eid.clone()), format!("av-{ix}")),
                role,
                author.clone(),
            ))
            .header(MessageHeader::new(
                (gpui::ElementId::from(eid.clone()), format!("hd-{ix}")),
                author,
            ));
        bubble = bubble.child(Paragraph::new(content));
        col = col.child(bubble);
    }
    col.into_any_element()
}

pub(crate) fn render(
    kind: &str,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    view_state: &CatalogueView,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> Option<AnyElement> {
    accounts::render(kind, node, eid, state_key, view_state, window, cx, view)
        .or_else(|| agents::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| chat::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| collaboration::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| mail::render(kind, node, eid, state_key, view_state, window, cx, view))
        .or_else(|| messaging::render(kind, node, eid, state_key, view_state, window, cx, view))
}

mod accounts;
mod agents;
mod chat;
mod collaboration;
mod mail;
mod messaging;
