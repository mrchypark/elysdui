use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    charts::{GanttChart, Task as GanttTask},
    debug::{
        Breakpoint, BreakpointList, DebugState, DebugToolbar, HexViewer, NetworkInspector, Request,
        ValueKind, Variable, VariablesPanel,
    },
    devtools::{
        ApiRequest, ApiRequestBuilder, Auth, Connection, ConnectionForm, ConnectionManager,
        ConnectionState, Container, ContainerList, ContainerState, DbTable, Direction, Engine,
        Field, GraphQLExplorer, Index, IndexManager, JsonViewer, Method, RedisKey, RedisKeyBrowser,
        RedisValue, RegexTester, Schema, SchemaTree, SchemaType, SocketMessage, SocketState,
        TableStructureEditor, TestState, TypeKind, WebSocketConsole, XmlViewer, YamlViewer,
    },
    documents::{
        Backlink, Backlinks, BlockData, BlockEditor, BlockEvent, BlockKind, Chapter, DocPage,
        DocumentViewer, EpubReader, Favorite, Favorites, Footnote, Margins, MarkdownEditor,
        MarkdownMode, MarkdownRenderer, PageCover, Paper, PrintPreview, PrintSettings,
        RichTextEditor, Template, TemplatePicker, TodoItem, TrashBin, Trashed, Version,
        VersionHistory,
    },
    editor::{
        ActionKind, CodeAction, CodeActionMenu, CodeEditor, CompletionItem, CompletionMenu,
        ConsoleEntry, CursorPosition, DebugConsole, FileHits, FindOptions, FindWidget, Hit,
        Problem, ProblemsPanel, Project, RecentProjects, SearchPanel, Setting, SettingValue,
        SettingsEditor, SymbolKind, WelcomePage,
    },
    files::{
        ArchiveEntry, ArchiveViewer, DownloadManager, DuplicateFinder, Duplicates, FileExplorer,
        FileGrid, FileIcon, FileItem, FileOperation, FileOperationProgress, FilePreview,
        FileSearch, FileView, FoundFile, RecentFile, RecentFiles, Transfer, TransferQueue,
        TransferState,
    },
    forms::{Input, InputEvent, TextInput},
    git::{
        Blame, BlameView, Branch, BranchList, BranchSelector, Changed, ChangesList, DiffLayout,
        DiffViewer, PullRequest, PullRequestCard, PullState, ThreeWayMerge, regions,
    },
    layout::{h_stack, v_stack},
    lists::{DirEntry, GitStatus},
    mail::Label,
    primitives::{IconName, Severity},
    project::{
        DatabaseView, IssueId, LabelManager, Load, MilestoneProgress, Person, PomodoroTimer,
        Priority, Status, StatusSelect, Task, TaskDetailPanel, TaskItem, TimeEntry, TimeTracker,
        WorkloadView,
    },
    tables::{Cell, Column, DataTable, Row, SortKey},
    terminal::Terminal,
    theme::{ActiveTheme, ControlSize, TextSize},
};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, AppContext as _, ImageSource, InteractiveElement, IntoElement, ParentElement,
    SharedString, SharedUri, StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window,
    div, img, px,
};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};

use crate::{
    catalogue::{
        CatalogueView, best_body, best_label, best_title, non_empty_or, prop_bool, prop_disabled,
        prop_f64, prop_str, value_to_f64,
    },
    dashboard::ScreenNode,
};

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
    let el: AnyElement = match kind {
        // ---------------- debug ----------------
        "debug/BreakpointList" => render_breakpoint_list(node, eid, view),
        "debug/DebugToolbar" => render_debug_toolbar(node, eid, state_key, view_state, view),
        "debug/Disassembly" => render_debug_disassembly(node, eid, state_key, view),
        "debug/HexViewer" => render_debug_hex_viewer(node, eid, state_key, view),
        "debug/NetworkInspector" => {
            render_network_inspector(node, eid, state_key, view_state, view)
        }
        "debug/VariablesPanel" => {
            render_variables_panel(node, eid, state_key, view_state, window, cx, view)
        }

        // ---------------- devtools ----------------
        "devtools/ApiRequestBuilder" => render_api_request_builder(node, eid, view),
        "devtools/ConnectionManager" => {
            render_connection_manager(node, eid, state_key, view_state, window, cx, view)
        }
        "devtools/ContainerList" => render_container_list(node, eid, view),
        "devtools/DocumentViewer" => render_devtools_document_viewer(node, eid, window, cx),
        "devtools/JsonViewer" => render_devtools_json_viewer(node, eid, window, cx),
        "devtools/GraphQLExplorer" => {
            render_graphql_explorer(node, eid, state_key, window, cx, view)
        }
        "devtools/RedisKeyBrowser" => {
            render_redis_key_browser(node, eid, state_key, view_state, window, cx, view)
        }
        "devtools/RegexTester" => render_regex_tester(node, eid),
        "devtools/SchemaTree" => render_schema_tree(node, eid, state_key, view_state, view),
        "devtools/TableStructureEditor" => {
            render_table_structure_editor(node, eid, state_key, window, cx, view)
        }
        "devtools/WebSocketConsole" => render_websocket_console(node, eid, window, cx, view),

        // ---------------- documents ----------------
        "documents/Backlinks" => render_backlinks(node, eid, view),
        "documents/BlockEditor" | "documents/Block types" => {
            render_block_editor(kind, node, eid, state_key, window, cx, view)
        }
        "documents/DocumentViewer" => {
            render_documents_viewer(node, eid, state_key, window, cx, view)
        }
        "documents/PDFViewer" | "documents/PageThumbnailList" => {
            render_documents_viewer(node, eid, state_key, window, cx, view)
        }
        "documents/EpubReader" => render_epub_reader(node, eid),
        "documents/Favorites" => render_documents_favorites(node, eid, state_key, view),
        "documents/Pinned" => render_documents_pinned(node, eid, state_key, view),
        "documents/Footnote" => render_footnote(node, eid),
        "documents/MarkdownEditor" => {
            render_markdown_editor(node, eid, state_key, view_state, window, cx, view)
        }
        "documents/MarkdownRenderer" => render_markdown_renderer(node, eid, view),
        "documents/PageCover" => render_page_cover(node, eid, state_key, view_state, view),
        "documents/PrintPreview" => render_print_preview(node, eid, state_key, window, cx, view),
        "documents/RichTextEditor" => {
            render_rich_text_editor(node, eid, state_key, window, cx, view)
        }
        "documents/TemplatePicker" => render_template_picker(node, eid, view),
        "documents/TodoItem" => render_todo_item(node, eid, state_key, view_state, view),
        "documents/TrashBin" => render_trash_bin(node, eid, view),
        "documents/VersionHistory" => {
            render_version_history(node, eid, state_key, view_state, view)
        }

        // ---------------- editor ----------------
        "editor/CodeActionMenu" => render_code_action_menu(node, eid, view),
        "editor/CodeEditor" => render_code_editor(node, eid, window, cx),
        "editor/CompletionMenu" => render_completion_menu(node, eid, view),
        "editor/CursorPosition" => render_cursor_position(node, eid, view),
        "editor/DebugConsole" => render_debug_console(node, eid, window, cx, view),
        "editor/FindWidget" => render_find_widget(node, eid, state_key, window, cx, view),
        "editor/ProblemsPanel" => render_problems_panel(node, eid, view),
        "editor/SearchPanel" => render_search_panel(node, eid, view),
        "editor/SettingsEditor" => render_settings_editor(node, eid, state_key, window, cx, view),
        "editor/WelcomePage" => render_welcome_page(node, eid, state_key, view_state, view),

        // ---------------- files ----------------
        "files/ArchiveViewer" => render_archive_viewer(node, eid, view),
        "files/DownloadManager" => render_download_manager(node, eid, view),
        "files/DuplicateFinder" => render_duplicate_finder(node, eid, view),
        "files/Favorites" => render_files_favorites(node, eid, view),
        "files/FileExplorer" | "files/FileList" => {
            render_file_explorer(node, eid, state_key, view_state, window, cx, view)
        }
        "files/FileGrid" => render_file_grid(node, eid, state_key, view_state, view),
        "files/FileIcon" => render_file_icon(node),
        "files/FileItem" => render_file_item(node, eid),
        "files/FileOperationProgress" => render_file_operation_progress(node, eid, view),
        "files/FilePreview" => render_file_preview(node, eid),
        "files/FileSearch" => render_file_search(node, eid, window, cx, view),
        "files/HexViewer" => render_hex_viewer(node, eid, state_key, view),
        "files/RecentFiles" => render_recent_files(node, eid, view),
        "files/TransferQueue" => render_transfer_queue(node, eid, view),

        // ---------------- git ----------------
        "git/BlameView" => render_blame_view(node, eid, view),
        "git/BranchSelector" => render_branch_selector(node, eid, state_key, window, cx, view),
        "git/ChangesList" => render_changes_list(node, eid, view),
        "git/DiffViewer" => render_diff_viewer(node, eid, state_key, view_state, view),
        "git/PullRequestCard" => render_pull_request_card(node, eid, view),
        "git/ThreeWayMerge" => render_three_way_merge(node, eid, state_key, view),

        // ---------------- project ----------------
        "project/DatabaseView" => render_database_view(
            node,
            eid,
            view_state.control_is_disabled(node, state_key),
            view,
        ),
        "project/GanttChart" => render_gantt_chart(node, eid),
        "project/LabelManager" => render_label_manager(node, eid, view),
        "project/MilestoneProgress" => render_milestone_progress(node, eid),
        "project/Pomodoro Timer" | "project/PomodoroTimer" => {
            render_pomodoro_timer(node, eid, view)
        }
        "project/StatusSelect" => render_status_select(node, eid, state_key, view_state, view),
        "project/TaskDetailPanel" => render_task_detail_panel(node, eid, state_key, view),
        "project/TaskItem" => render_task_item(node, eid, state_key, view),
        "project/TimeTracker" => render_time_tracker(node, eid, view),
        "project/WorkloadView" => render_workload_view(node, eid),

        // ---------------- terminal ----------------
        "terminal/ProcessList" => render_process_list(
            node,
            eid,
            state_key,
            view_state.control_is_disabled(node, state_key),
            window,
            cx,
            view,
        ),
        "terminal/Terminal" => render_terminal(node, eid, window, cx),

        _ => return None,
    };
    Some(el)
}

fn emit_event(
    view: &WeakEntity<CatalogueView>,
    key: &str,
    node_type: &str,
    event: &str,
    value: Value,
    cx: &mut App,
) {
    let _ = view.update(cx, |this, cx| {
        this.trigger_event(key, node_type, event, value, cx);
    });
}

fn sized_box(height_px: f32, child: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .h(px(height_px))
        .child(child)
        .into_any_element()
}

fn devtools_val<'a>(node: &'a ScreenNode, key: &str) -> Option<&'a Value> {
    node.props
        .get("devtools")
        .and_then(|d| d.get(key))
        .or_else(|| node.props.get(key))
}

fn devtools_str(node: &ScreenNode, key: &str) -> Option<String> {
    devtools_val(node, key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

fn json_str(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| match x {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    })
}

fn parse_ts(s: Option<&str>) -> Timestamp {
    s.and_then(|raw| raw.trim().parse::<Timestamp>().ok())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

fn default_date() -> Date {
    jiff::civil::date(2026, 10, 13)
}

fn parse_date(s: Option<&str>) -> Option<Date> {
    let raw = s?.trim();
    let date_part = raw.split('T').next().unwrap_or(raw);
    date_part.parse::<Date>().ok()
}

fn parse_human_bytes(v: Option<&Value>) -> u64 {
    let Some(v) = v else {
        return 0;
    };
    if let Some(n) = v.as_u64() {
        return n;
    }
    if let Some(f) = v.as_f64().filter(|f| f.is_finite() && *f >= 0.0) {
        return f as u64;
    }
    let Some(raw) = v.as_str() else {
        return 0;
    };
    let s = raw.trim();
    let mut num_end = 0;
    for (idx, ch) in s.char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            num_end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    let num = s[..num_end].parse::<f64>().ok().filter(|f| f.is_finite());
    let Some(num) = num else {
        return 0;
    };
    let unit = s[num_end..].trim().to_ascii_lowercase();
    let mult = match unit.as_str() {
        "kb" | "k" => 1_000.0,
        "kib" => 1_024.0,
        "mb" | "m" => 1_000_000.0,
        "mib" => 1_048_576.0,
        "gb" | "g" => 1_000_000_000.0,
        "gib" => 1_073_741_824.0,
        _ => 1.0,
    };
    (num.max(0.0) * mult) as u64
}

fn parse_severity(s: Option<&str>) -> Severity {
    match s.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "error" | "danger" | "critical" | "fatal" => Severity::Danger,
        "warn" | "warning" => Severity::Warning,
        "ok" | "success" | "pass" | "passed" => Severity::Success,
        _ => Severity::Info,
    }
}

fn image_source(raw: &str) -> ImageSource {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        SharedUri::from(raw.to_owned()).into()
    } else {
        PathBuf::from(raw).into()
    }
}

fn keyed_text_input(
    eid: &SharedString,
    suffix: &str,
    placeholder: &str,
    initial: &str,
    multiline: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<TextInput> {
    let placeholder = placeholder.to_owned();
    let initial = initial.to_owned();
    window.use_keyed_state(
        SharedString::from(format!("{eid}-{suffix}")),
        cx,
        |window, cx| {
            let mut ti = TextInput::new(window, cx).placeholder(placeholder);
            if multiline {
                ti = ti.multi_line(4, 12);
            }
            if !initial.is_empty() {
                ti.set_text(initial, cx);
            }
            ti
        },
    )
}

struct HeldDocumentInput {
    field: gpui::Entity<TextInput>,
    _subscription: Subscription,
}

fn document_text_input(
    eid: &SharedString,
    suffix: &str,
    placeholder: &str,
    initial: &str,
    multiline: bool,
    state_key: &str,
    node_type: &str,
    field_name: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<TextInput> {
    let (initial, placeholder, sk, nt, v) = (
        initial.to_owned(),
        placeholder.to_owned(),
        state_key.to_owned(),
        node_type.to_owned(),
        view.clone(),
    );
    let field_name = field_name.to_owned();
    let held = window.use_keyed_state(
        SharedString::from(format!("{eid}-{suffix}")),
        cx,
        move |window, cx| {
            let field = cx.new(|cx| {
                let mut input = TextInput::new(window, cx)
                    .placeholder(placeholder)
                    .highlighter(ely_gpui_component::documents::markdown_highlights);
                if multiline {
                    input = input.multi_line(4, 12);
                }
                if !initial.is_empty() {
                    input.set_text(initial, cx);
                }
                input
            });
            let sub = cx.subscribe(&field, move |_, input, event: &InputEvent, cx| {
                if *event == InputEvent::Changed {
                    let text = input.read(cx).text().to_owned();
                    let _ = v.update(cx, |view, cx| {
                        view.set_value(format!("{sk}:{field_name}"), json!(text), cx);
                        view.trigger_event(
                            &sk,
                            &nt,
                            "ely:change",
                            json!({"name": field_name, "value": text}),
                            cx,
                        );
                    });
                }
            });
            HeldDocumentInput {
                field,
                _subscription: sub,
            }
        },
    );
    held.read(cx).field.clone()
}

fn keyed_code_editor(
    eid: &SharedString,
    suffix: &str,
    initial: &str,
    language: &str,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<CodeEditor> {
    let initial = initial.to_owned();
    let language = language.to_owned();
    window.use_keyed_state(
        SharedString::from(format!("{eid}-{suffix}")),
        cx,
        |window, cx| {
            let mut ed = CodeEditor::new(initial, window, cx);
            if !language.is_empty() {
                ed = ed.language(language);
            }
            ed
        },
    )
}

fn parse_var(
    item: &Value,
    path: &str,
    open: &mut Vec<SharedString>,
    changed: &mut Vec<SharedString>,
) -> Variable {
    let name = json_str(item, "name").unwrap_or_else(|| "var".into());
    let key: SharedString = json_str(item, "key")
        .unwrap_or_else(|| format!("{path}/{name}"))
        .into();
    if item.get("open").and_then(Value::as_bool) == Some(true) {
        open.push(key.clone());
    }
    if item.get("changed").and_then(Value::as_bool) == Some(true) {
        changed.push(key.clone());
    }
    let kind = match json_str(item, "kind")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "number" | "int" | "float" => ValueKind::Number,
        "bool" | "boolean" => ValueKind::Bool,
        "null" | "nil" => ValueKind::Null,
        "object" | "struct" | "map" => ValueKind::Object,
        "list" | "array" | "slice" => ValueKind::List,
        "function" | "fn" => ValueKind::Function,
        _ => ValueKind::Text,
    };
    let children = item
        .get("children")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|c| parse_var(c, &key, open, changed))
                .collect()
        })
        .unwrap_or_default();
    Variable {
        name: name.into(),
        value: json_str(item, "value").unwrap_or_default().into(),
        kind,
        type_name: json_str(item, "type").map(Into::into),
        children,
    }
}

// ============================================================================
// devtools
// ============================================================================

fn parse_method(s: Option<&str>) -> Method {
    match s.unwrap_or("GET").trim().to_ascii_uppercase().as_str() {
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "PATCH" => Method::Patch,
        "DELETE" => Method::Delete,
        "HEAD" => Method::Head,
        "OPTIONS" => Method::Options,
        _ => Method::Get,
    }
}

fn parse_engine(s: Option<&str>) -> Engine {
    match s.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "mysql" => Engine::MySql,
        "sqlite" => Engine::Sqlite,
        "redis" => Engine::Redis,
        "mongodb" | "mongo" => Engine::MongoDb,
        _ => Engine::Postgres,
    }
}

#[derive(Clone)]
struct ConnectionManagerState {
    selected: Option<SharedString>,
    editing: Connection,
    revision: u64,
    serial: u64,
}

fn connection_from_value(value: &Value, fallback_key: impl Into<String>) -> Connection {
    let engine = parse_engine(json_str(value, "engine").as_deref());
    let key = json_str(value, "key").unwrap_or_else(|| fallback_key.into());
    let name = json_str(value, "name").unwrap_or_else(|| key.clone());
    let mut connection = Connection::new(key, name, engine);
    if let Some(host) = json_str(value, "host") {
        connection.host = host.into();
    }
    connection.port = value
        .get("port")
        .and_then(Value::as_u64)
        .and_then(|port| u16::try_from(port).ok())
        .or_else(|| engine.port());
    connection.database = json_str(value, "database").unwrap_or_default().into();
    connection.user = json_str(value, "user").unwrap_or_default().into();
    connection.password = json_str(value, "password").unwrap_or_default().into();
    connection.tls = value.get("tls").and_then(Value::as_bool).unwrap_or(false);
    connection.state = match json_str(value, "state")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "connected" => ConnectionState::Connected,
        "failed" => ConnectionState::Failed(
            json_str(value, "error")
                .unwrap_or_else(|| "Connection failed".into())
                .into(),
        ),
        _ => ConnectionState::Idle,
    };
    connection
}

fn new_connection(revision: u64) -> Connection {
    let mut connection = Connection::new(
        if revision == 0 {
            "new".into()
        } else {
            format!("local-{revision}")
        },
        "",
        Engine::Postgres,
    );
    connection.host = "localhost".into();
    connection
}

fn connection_test_state(node: &ScreenNode) -> Option<TestState> {
    let test = devtools_val(node, "test")?;
    let state = test.get("state").and_then(Value::as_str)?;
    match state {
        "testing" => Some(TestState::Testing),
        "passed" => Some(TestState::Passed(
            test.get("ms")
                .and_then(Value::as_f64)
                .filter(|ms| ms.is_finite())
                .unwrap_or_default(),
        )),
        _ => Some(TestState::Failed(
            json_str(test, "error")
                .unwrap_or_else(|| "Connection failed".into())
                .into(),
        )),
    }
}

fn connection_payload(connection: &Connection) -> Value {
    json!({
        "key": connection.key.to_string(),
        "name": connection.name.to_string(),
        "engine": connection.engine.name(),
        "host": connection.host.to_string(),
        "port": connection.port,
        "database": connection.database.to_string(),
        "user": connection.user.to_string(),
        "password": connection.password.to_string(),
        "tls": connection.tls,
    })
}

fn parse_db_field(f: &Value, ix: usize) -> Field {
    let name = json_str(f, "name").unwrap_or_else(|| format!("col_{ix}"));
    let ty = json_str(f, "type").unwrap_or_else(|| "text".into());
    let mut field = Field::new(name, ty);
    if f.get("nullable").and_then(Value::as_bool) == Some(true) {
        field = field.nullable();
    }
    if f.get("primary").and_then(Value::as_bool) == Some(true) {
        field = field.primary();
    } else if let Some(r) = f.get("ref") {
        let table = json_str(r, "table").unwrap_or_default();
        let col = json_str(r, "field").unwrap_or_default();
        if !table.is_empty() {
            field = field.refers(table, col);
        }
    }
    if let Some(def) = json_str(f, "default") {
        field = field.default_value(def);
    }
    field
}

fn table_structure_field_payload(field: &Field, source: Option<&Value>) -> Value {
    let mut value = source
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    value.insert("name".into(), json!(field.name.as_ref()));
    value.insert("type".into(), json!(field.ty.as_ref()));
    if field.nullable
        || source.and_then(|field| field.get("nullable")).is_some()
        || source.is_none()
    {
        value.insert("nullable".into(), json!(field.nullable));
    }
    match &field.key {
        Some(ely_gpui_component::devtools::FieldKey::Primary) => {
            value.insert("primary".into(), json!(true));
        }
        Some(ely_gpui_component::devtools::FieldKey::Foreign { table, field }) => {
            value.insert(
                "ref".into(),
                json!({"table": table.as_ref(), "field": field.as_ref()}),
            );
        }
        None if value.contains_key("primary") => {
            value.insert("primary".into(), json!(false));
        }
        None => {}
    }
    match &field.default {
        Some(default) => {
            value.insert("default".into(), json!(default.as_ref()));
        }
        None if source
            .and_then(|field| field.get("default"))
            .and_then(Value::as_str)
            .is_some() =>
        {
            value.insert("default".into(), json!(""));
        }
        None => {}
    }
    Value::Object(value)
}

fn parse_db_index(index: &Value, ix: usize) -> Index {
    Index {
        name: json_str(index, "name")
            .unwrap_or_else(|| format!("index_{ix}"))
            .into(),
        fields: index
            .get("fields")
            .and_then(Value::as_array)
            .map(|fields| {
                fields
                    .iter()
                    .filter_map(Value::as_str)
                    .map(Into::into)
                    .collect()
            })
            .unwrap_or_default(),
        unique: index
            .get("unique")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        method: json_str(index, "method")
            .unwrap_or_else(|| "btree".into())
            .into(),
    }
}

fn table_structure_index_payload(index: Index) -> Value {
    json!({
        "name": index.name.as_ref(),
        "fields": index.fields.iter().map(SharedString::as_ref).collect::<Vec<_>>(),
        "unique": index.unique,
        "method": index.method.as_ref(),
    })
}

struct TableStructureDraft {
    fields: Vec<Field>,
    sources: Vec<Value>,
    indexes: Vec<Index>,
    state: Value,
}

fn table_structure_sources(previous: &[Field], sources: &[Value], updated: &[Field]) -> Vec<Value> {
    updated
        .iter()
        .enumerate()
        .map(|(ix, field)| {
            previous
                .iter()
                .position(|previous| previous.name == field.name)
                .and_then(|ix| sources.get(ix))
                .or_else(|| sources.get(ix))
                .cloned()
                .unwrap_or(Value::Null)
        })
        .collect()
}

fn table_structure_state_fields(draft: &mut TableStructureDraft) -> (Vec<Value>, Value) {
    let fields: Vec<Value> = draft
        .fields
        .iter()
        .zip(&draft.sources)
        .map(|(field, source)| {
            table_structure_field_payload(field, (!source.is_null()).then_some(source))
        })
        .collect();
    if let Some(state) = draft.state.as_object_mut() {
        state.insert("fields".into(), Value::Array(fields.clone()));
    }
    (fields, draft.state.clone())
}

fn table_structure_state_indexes(draft: &mut TableStructureDraft) {
    let indexes = draft
        .indexes
        .iter()
        .cloned()
        .map(table_structure_index_payload)
        .collect();
    if let Some(state) = draft.state.as_object_mut() {
        state.insert("indexes".into(), Value::Array(indexes));
    }
}

struct HeldBlockEditor {
    entity: gpui::Entity<BlockEditor>,
    _sub: Subscription,
}

fn with_block_metadata(mut data: BlockData, block: &Value) -> BlockData {
    if let Some(id) = json_str(block, "id") {
        data = data.id(id);
    }
    if let Some(label) = json_str(block, "label") {
        data = data.label(label);
    }
    data
}

fn block_data(block: &Value) -> BlockData {
    let text = json_str(block, "text").unwrap_or_default();
    let kind = match json_str(block, "type")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "heading" | "h1" => BlockKind::Heading(1),
        "h2" => BlockKind::Heading(2),
        "h3" => BlockKind::Heading(3),
        "bullet" => BlockKind::Bullet,
        "numbered" => BlockKind::Numbered,
        "todo" => BlockKind::Todo(
            block
                .get("checked")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        ),
        "quote" => BlockKind::Quote,
        "callout" => BlockKind::Callout,
        "toggle" => BlockKind::Toggle(block.get("open").and_then(Value::as_bool).unwrap_or(true)),
        "code" => BlockKind::Code,
        "math" => BlockKind::Math,
        "diagram" => BlockKind::Diagram,
        "divider" => {
            return with_block_metadata(
                BlockData::new(BlockKind::Divider, Vec::<String>::new()),
                block,
            );
        }
        "table" => {
            let rows: Vec<Vec<String>> = block
                .get("rows")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(Value::as_array)
                        .map(|row| {
                            row.iter()
                                .filter_map(|cell| cell.as_str().map(str::to_owned))
                                .collect()
                        })
                        .collect()
                })
                .unwrap_or_default();
            let columns = rows.first().map(Vec::len).unwrap_or(0);
            if columns >= 1 && !rows.is_empty() && rows.iter().all(|row| row.len() == columns) {
                return with_block_metadata(
                    BlockData::new(
                        BlockKind::Table {
                            columns,
                            merged: Vec::new(),
                        },
                        rows.into_iter().flatten(),
                    ),
                    block,
                );
            }
            BlockKind::Paragraph
        }
        "image" => BlockKind::Image(
            ely_gpui_component::documents::Media::new(json_str(block, "url").unwrap_or_default())
                .alt(json_str(block, "alt").unwrap_or_default()),
        ),
        "video" => BlockKind::Video(ely_gpui_component::documents::Media::new(
            json_str(block, "url").unwrap_or_default(),
        )),
        "embed" => BlockKind::Embed(ely_gpui_component::documents::Media::new(
            json_str(block, "url").unwrap_or_default(),
        )),
        "columns" => {
            let columns: Vec<String> = block
                .get("columns")
                .and_then(Value::as_array)
                .map(|columns| {
                    columns
                        .iter()
                        .filter_map(|column| column.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            if !columns.is_empty() {
                return with_block_metadata(
                    BlockData::new(BlockKind::Columns(columns.len()), columns),
                    block,
                );
            }
            BlockKind::Paragraph
        }
        "synced" => BlockKind::Synced(json_str(block, "syncID").unwrap_or_default().into()),
        _ => BlockKind::Paragraph,
    };
    with_block_metadata(BlockData::new(kind, [text]), block)
}

fn block_value(block: BlockData) -> Value {
    let BlockData {
        id,
        label,
        kind,
        texts,
    } = block;
    let mut value = match kind {
        BlockKind::Paragraph => json!({"type": "paragraph", "text": texts[0]}),
        BlockKind::Heading(level) => json!({"type": format!("h{level}"), "text": texts[0]}),
        BlockKind::Bullet => json!({"type": "bullet", "text": texts[0]}),
        BlockKind::Numbered => json!({"type": "numbered", "text": texts[0]}),
        BlockKind::Todo(checked) => json!({"type": "todo", "text": texts[0], "checked": checked}),
        BlockKind::Quote => json!({"type": "quote", "text": texts[0]}),
        BlockKind::Callout => json!({"type": "callout", "text": texts[0]}),
        BlockKind::Toggle(open) => json!({"type": "toggle", "text": texts[0], "open": open}),
        BlockKind::Code => json!({"type": "code", "text": texts[0]}),
        BlockKind::Math => json!({"type": "math", "text": texts[0]}),
        BlockKind::Diagram => json!({"type": "diagram", "text": texts[0]}),
        BlockKind::Divider => json!({"type": "divider"}),
        BlockKind::Table { columns, .. } => {
            json!({"type": "table", "rows": texts.chunks(columns).collect::<Vec<_>>() })
        }
        BlockKind::Image(media) => {
            let mut image = json!({"type": "image", "url": media.source, "text": texts[0]});
            if !media.alt.is_empty() {
                image["alt"] = Value::String(media.alt.to_string());
            }
            image
        }
        BlockKind::Video(media) => json!({"type": "video", "url": media.source, "text": texts[0]}),
        BlockKind::Embed(media) => json!({"type": "embed", "url": media.source, "text": texts[0]}),
        BlockKind::Columns(_) => json!({"type": "columns", "columns": texts}),
        BlockKind::Synced(sync_id) => {
            json!({"type": "synced", "syncID": sync_id, "text": texts[0]})
        }
    };
    if let Some(id) = id {
        value["id"] = Value::String(id.to_string());
    }
    if let Some(label) = label {
        value["label"] = Value::String(label.to_string());
    }
    value
}

fn extract_doc_pages(node: &ScreenNode) -> Vec<DocPage> {
    let pages: Vec<DocPage> = node
        .props
        .get("pages")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|p| DocPage {
                    source: json_str(p, "source")
                        .or_else(|| json_str(p, "imageURL"))
                        .unwrap_or_default()
                        .into(),
                    width: p
                        .get("width")
                        .and_then(value_to_f64)
                        .filter(|w| w.is_finite() && *w > 0.0)
                        .unwrap_or(612.0) as f32,
                    height: p
                        .get("height")
                        .and_then(value_to_f64)
                        .filter(|h| h.is_finite() && *h > 0.0)
                        .unwrap_or(792.0) as f32,
                })
                .collect()
        })
        .unwrap_or_default();
    if pages.is_empty() {
        vec![DocPage {
            source: "".into(),
            width: 612.0,
            height: 792.0,
        }]
    } else {
        pages
    }
}

#[derive(Clone)]
struct CatalogueDocumentPage {
    title: String,
    content: String,
    source: Option<String>,
}

fn catalogue_document_pages(node: &ScreenNode) -> Vec<CatalogueDocumentPage> {
    let pages = node
        .props
        .get("pages")
        .and_then(Value::as_array)
        .or_else(|| node.props.get("chapters").and_then(Value::as_array));
    pages
        .map(|pages| {
            pages
                .iter()
                .enumerate()
                .map(|(ix, page)| CatalogueDocumentPage {
                    title: json_str(page, "title").unwrap_or_else(|| format!("Page {}", ix + 1)),
                    content: json_str(page, "content").unwrap_or_default(),
                    source: json_str(page, "source")
                        .or_else(|| json_str(page, "imageURL"))
                        .filter(|source| !source.is_empty()),
                })
                .collect()
        })
        .unwrap_or_else(|| {
            vec![CatalogueDocumentPage {
                title: prop_str(node, "title").unwrap_or_else(|| "Document".into()),
                content: prop_str(node, "content").unwrap_or_default(),
                source: None,
            }]
        })
}

fn document_image_source(source: &str) -> ImageSource {
    if source.starts_with("http://") || source.starts_with("https://") {
        SharedUri::from(source.to_owned()).into()
    } else {
        std::path::Path::new(source).into()
    }
}

fn document_links(
    node: &ScreenNode,
    eid: &SharedString,
    field: &str,
    selector: &'static str,
    event: &'static str,
    state_key: &str,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    let disabled = prop_disabled(node);
    let links = node
        .props
        .get(field)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let mut list = div().flex().flex_col().gap_1().p_2();
    for (ix, link) in links.iter().enumerate() {
        let value = json_str(link, "value")
            .or_else(|| json_str(link, "key"))
            .unwrap_or_else(|| format!("{field}-{ix}"));
        let label = json_str(link, "label")
            .or_else(|| json_str(link, "title"))
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| value.clone());
        let v = view.clone();
        let key = state_key.to_owned();
        let kind = node.node_type.clone();
        let value_for_event = value.clone();
        list = list.child(
            Button::new(
                gpui::ElementId::from(SharedString::from(format!("{eid}-{field}-{ix}"))),
                label,
            )
            .icon(IconName::FileText)
            .debug_selector(move || format!("{selector}-{ix}"))
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .full_width()
            .disabled(disabled)
            .when(!disabled, move |button| {
                button.on_click(move |_, _, cx| {
                    let value = if event == "ely:action" {
                        json!({"action": "open-favorite", "value": value_for_event})
                    } else {
                        json!(value_for_event)
                    };
                    emit_event(&v, &key, &kind, event, value, cx);
                })
            }),
        );
    }
    list.into_any_element()
}

struct HeldDocumentSaveValidation {
    validation: gpui::Entity<Option<String>>,
    _subscription: Subscription,
}

fn document_save_footer(
    editor: AnyElement,
    node: &ScreenNode,
    eid: &SharedString,
    state_key: &str,
    field: &gpui::Entity<TextInput>,
    disabled: bool,
    default_action: &str,
    default_label: &str,
    default_name: &str,
    save_selector: &'static str,
    validation_selector: &'static str,
    window: &mut Window,
    cx: &mut App,
    view: &WeakEntity<CatalogueView>,
) -> AnyElement {
    const REQUIRED_CONTENT: &str = "Enter content before submitting.";
    let required = prop_bool(node, "required");
    let subscribed_field = field.clone();
    let validation = window
        .use_keyed_state(
            SharedString::from(format!("{eid}-save-validation")),
            cx,
            move |_, cx| {
                let validation = cx.new(|_| None::<String>);
                let subscribed_validation = validation.clone();
                let sub = cx.subscribe(
                    &subscribed_field,
                    move |_, input, event: &InputEvent, cx| {
                        if *event == InputEvent::Changed
                            && subscribed_validation.read(cx).is_some()
                            && !input.read(cx).text().trim().is_empty()
                        {
                            subscribed_validation.update(cx, |validation, cx| {
                                *validation = None;
                                cx.notify();
                            });
                        }
                    },
                );
                HeldDocumentSaveValidation {
                    validation,
                    _subscription: sub,
                }
            },
        )
        .read(cx)
        .validation
        .clone();
    let action = prop_str(node, "action").unwrap_or_else(|| default_action.into());
    let label = prop_str(node, "actionLabel").unwrap_or_else(|| default_label.into());
    let name = prop_str(node, "name").unwrap_or_else(|| default_name.into());
    let submitter = prop_str(node, "actionValue").unwrap_or_default();
    let save_field = field.clone();
    let save_validation = validation.clone();
    let save_view = view.clone();
    let save_key = state_key.to_owned();
    let save_type = node.node_type.clone();
    let save = Button::new(SharedString::from(format!("{eid}-save")), label)
        .debug_selector(move || save_selector.into())
        .primary()
        .full_width()
        .disabled(disabled)
        .on_click(move |_, _, cx| {
            let text = save_field.read(cx).text().to_string();
            if required && text.trim().is_empty() {
                save_validation.update(cx, |validation, cx| {
                    *validation = Some(REQUIRED_CONTENT.into());
                    cx.notify();
                });
                return;
            }
            save_validation.update(cx, |validation, cx| {
                *validation = None;
                cx.notify();
            });
            let cached_text = text.clone();
            let mut fields = serde_json::Map::new();
            fields.insert(name.clone(), Value::String(text));
            let form_data = Value::Object(fields.clone());
            let values = Value::Object(fields);
            let payload = json!({
                "action": action.clone(),
                "formData": form_data,
                "values": values,
                "submitter": submitter.clone(),
            });
            let _ = save_view.update(cx, |this, cx| {
                this.set_value(format!("{save_key}:{name}"), Value::String(cached_text), cx);
                this.trigger_event(&save_key, &save_type, "ely:action", payload, cx);
            });
        });
    let error = validation.read(cx).clone();
    v_stack()
        .gap_2()
        .child(editor)
        .when_some(error, |layout, error| {
            layout.child(
                div()
                    .id((gpui::ElementId::from(eid.clone()), "save-validation"))
                    .debug_selector(move || validation_selector.into())
                    .role(gpui::Role::Alert)
                    .aria_label(error.clone())
                    .child(error),
            )
        })
        .child(save)
        .into_any_element()
}

struct HeldSettingsInput {
    field: gpui::Entity<TextInput>,
    _subscription: Subscription,
}

fn settings_search_input(
    eid: &SharedString,
    filter: &gpui::Entity<String>,
    disabled: bool,
    state_key: &str,
    node_type: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<TextInput> {
    let filter_state = filter.clone();
    let v = view.clone();
    let sk = state_key.to_owned();
    let nt = node_type.to_owned();
    let held = window.use_keyed_state(
        SharedString::from(format!("{eid}-search")),
        cx,
        |window, cx| {
            let field = cx.new(|cx| TextInput::new(window, cx).placeholder("Search settings"));
            let subscription = cx.subscribe_in(
                &field,
                window,
                move |_, input, event: &InputEvent, _, cx| {
                    if *event == InputEvent::Changed {
                        let text = input.read(cx).text().to_owned();
                        filter_state.update(cx, |filter, cx| {
                            *filter = text.clone();
                            cx.notify();
                        });
                        emit_event(
                            &v,
                            &sk,
                            &nt,
                            "change",
                            json!({ "name": "settingsFilter", "value": text }),
                            cx,
                        );
                    }
                },
            );
            HeldSettingsInput {
                field,
                _subscription: subscription,
            }
        },
    );
    let field = held.read(cx).field.clone();
    if field.read(cx).is_disabled() != disabled {
        field.update(cx, |field, cx| field.set_disabled(disabled, cx));
    }
    field
}

fn settings_values(node: &ScreenNode) -> BTreeMap<String, Value> {
    settings_validation_source(node)
        .into_iter()
        .filter_map(|setting| {
            json_str(setting, "key").map(|key| {
                (
                    key,
                    setting
                        .get("value")
                        .cloned()
                        .unwrap_or(Value::String(String::new())),
                )
            })
        })
        .collect()
}

/// Browser form controls submit named strings; an unchecked checkbox has no entry.
fn settings_form_data(
    node: &ScreenNode,
    values: &BTreeMap<String, Value>,
) -> serde_json::Map<String, Value> {
    settings_source(node)
        .into_iter()
        .filter_map(|setting| {
            let name = json_str(setting, "key")?;
            let value = values.get(&name)?;
            let checkbox =
                json_str(setting, "type").is_some_and(|kind| kind.eq_ignore_ascii_case("checkbox"));
            if checkbox && !value.as_bool().unwrap_or(false) {
                return None;
            }
            let text = match value {
                Value::String(text) => text.clone(),
                Value::Number(number) => number
                    .as_f64()
                    .map(settings_number_string)
                    .unwrap_or_else(|| number.to_string()),
                Value::Bool(_) if checkbox => "on".into(),
                Value::Bool(value) => value.to_string(),
                Value::Null => String::new(),
                other => other.to_string(),
            };
            Some((name, Value::String(text)))
        })
        .collect()
}

fn settings_source(node: &ScreenNode) -> Vec<&Value> {
    if let Some(groups) = node.props.get("groups").and_then(Value::as_array) {
        groups
            .iter()
            .flat_map(|group| {
                group
                    .get("settings")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
            })
            .collect()
    } else {
        node.props
            .get("settings")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .collect()
    }
}

/// Groups replace same-key flat settings for rendering and submission. Flat-only settings still
/// participate in validation so an ignored invalid input cannot be saved unnoticed.
fn settings_validation_source(node: &ScreenNode) -> Vec<&Value> {
    let flat = node
        .props
        .get("settings")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let grouped = node
        .props
        .get("groups")
        .and_then(Value::as_array)
        .into_iter()
        .flat_map(|groups| {
            groups.iter().flat_map(|group| {
                group
                    .get("settings")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
            })
        })
        .collect::<Vec<_>>();
    if grouped.is_empty() {
        return flat.iter().collect();
    }
    let mut settings = flat
        .iter()
        .filter(|flat_setting| {
            let flat_key = json_str(flat_setting, "key");
            !grouped
                .iter()
                .any(|grouped_setting| json_str(grouped_setting, "key") == flat_key)
        })
        .collect::<Vec<_>>();
    settings.extend(grouped);
    settings
}

fn settings_groups(
    node: &ScreenNode,
    values: &BTreeMap<String, Value>,
    filter: &str,
) -> Vec<(SharedString, Vec<Setting>)> {
    let query = filter.to_lowercase();
    let make_group = |title: String, source: &[Value]| {
        let settings = source
            .iter()
            .enumerate()
            .filter_map(|(ix, setting)| {
                let key = json_str(setting, "key").unwrap_or_else(|| format!("setting-{ix}"));
                let label = json_str(setting, "label").unwrap_or_else(|| key.clone());
                let description = json_str(setting, "description").unwrap_or_default();
                if !query.is_empty()
                    && ![&key, &label, &description]
                        .iter()
                        .any(|text| text.to_lowercase().contains(&query))
                {
                    return None;
                }
                let default = setting_value(setting, setting.get("value")).unwrap_or_else(|| {
                    SettingValue::Text {
                        value: SharedString::default(),
                        required: setting
                            .get("required")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    }
                });
                let value =
                    setting_value(setting, values.get(&key)).unwrap_or_else(|| default.clone());
                Some(Setting {
                    key: key.into(),
                    title: label.into(),
                    description: description.into(),
                    default,
                    value,
                })
            })
            .collect();
        (title.into(), settings)
    };
    let mut groups: Vec<_> = node
        .props
        .get("groups")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(ix, group)| {
            make_group(
                json_str(group, "label").unwrap_or_else(|| format!("Group {}", ix + 1)),
                group
                    .get("settings")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            )
        })
        .collect();
    if !node.props.contains_key("groups") {
        if let Some(settings) = node.props.get("settings").and_then(Value::as_array) {
            groups.push(make_group("General".into(), settings));
        }
    }
    if groups.is_empty() {
        groups.push(("General".into(), Vec::new()));
    }
    groups
}

fn settings_change_value(value: &SettingValue) -> Value {
    match value {
        SettingValue::Number { value, .. } => Value::String(settings_number_string(*value)),
        _ => value.json(),
    }
}

fn settings_number_string(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn settings_validation(node: &ScreenNode, values: &BTreeMap<String, Value>) -> Option<String> {
    settings_validation_source(node)
        .into_iter()
        .find_map(|setting| {
            let key = json_str(setting, "key")?;
            let value = values.get(&key)?;
            if setting
                .get("required")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                && value.as_str().is_some_and(str::is_empty)
            {
                return Some(format!("{key} is required"));
            }
            let number = value_to_f64(value)?;
            let below = setting
                .get("min")
                .and_then(value_to_f64)
                .is_some_and(|min| number < min);
            let above = setting
                .get("max")
                .and_then(value_to_f64)
                .is_some_and(|max| number > max);
            (below || above).then(|| format!("{key} is out of range"))
        })
}

fn setting_value(setting: &Value, raw: Option<&Value>) -> Option<SettingValue> {
    let raw = raw?;
    let kind = json_str(setting, "type")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let choices: Vec<SharedString> = setting
        .get("choices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(Into::into)
        .collect();
    if !choices.is_empty() {
        return Some(SettingValue::Choice {
            value: raw.as_str().unwrap_or_default().into(),
            choices,
        });
    }
    if kind == "checkbox" || raw.is_boolean() {
        return raw.as_bool().map(SettingValue::Bool);
    }
    if kind == "number" || raw.is_number() {
        let value = value_to_f64(raw)?
            .is_finite()
            .then(|| value_to_f64(raw))
            .flatten()?;
        let min = setting
            .get("min")
            .and_then(value_to_f64)
            .filter(|value| value.is_finite())
            .unwrap_or(f64::MIN / 2.);
        let max = setting
            .get("max")
            .and_then(value_to_f64)
            .filter(|value| value.is_finite())
            .unwrap_or(f64::MAX / 2.);
        return Some(SettingValue::Number {
            value,
            min: min.min(max),
            max: min.max(max),
            step: 1.,
        });
    }
    Some(SettingValue::Text {
        value: raw
            .as_str()
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| raw.to_string())
            .into(),
        required: setting
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

// ============================================================================
// files
// ============================================================================

fn parse_dir_entry(item: &Value, ix: usize) -> DirEntry {
    let name = json_str(item, "name").unwrap_or_else(|| format!("entry_{ix}"));
    let modified = json_str(item, "modified").unwrap_or_default();
    let modified_sort_key = item.get("modifiedUnix").and_then(Value::as_i64);
    let ts = item
        .get("modifiedUnix")
        .and_then(Value::as_i64)
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .unwrap_or_else(|| parse_ts(Some(&modified)));
    let folder = item.get("folder").and_then(Value::as_bool) == Some(true);
    let mut entry = if folder {
        DirEntry::folder(name, ts)
    } else {
        let size = item
            .get("bytes")
            .and_then(Value::as_u64)
            .unwrap_or_else(|| parse_human_bytes(item.get("size")));
        DirEntry::file(name, size, ts)
    };
    if !folder {
        if let Some(size_label) = json_str(item, "size").or_else(|| json_str(item, "detail")) {
            entry = entry.size_label(size_label);
        }
    }
    if let Some(key) = modified_sort_key {
        entry = entry.modified_sort_key(key);
    }
    entry.modified_label(modified)
}

fn parse_file_explorer_entry(item: &Value, ix: usize) -> DirEntry {
    if let Some(name) = item.as_str() {
        return parse_file_explorer_entry(&json!({"name": name, "value": name}), ix);
    }
    let text = |key| json_str(item, key).filter(|value| !value.is_empty());
    let name = text("name")
        .or_else(|| text("label"))
        .or_else(|| text("value"))
        .or_else(|| text("path"))
        .unwrap_or_else(|| format!("entry_{ix}"));
    let raw = text("path")
        .or_else(|| text("value"))
        .unwrap_or_else(|| name.clone());
    let mut normalized = item.clone();
    if let Some(entry) = normalized.as_object_mut() {
        entry.insert("name".into(), json!(name));
        if item
            .get("children")
            .and_then(Value::as_array)
            .is_some_and(|children| !children.is_empty())
        {
            entry.insert("folder".into(), json!(true));
        }
    }
    parse_dir_entry(&normalized, ix).value(raw)
}

#[derive(Clone)]
struct FileExplorerUiState {
    view: FileView,
    path: Vec<(String, String)>,
    selected: Option<SharedString>,
    requested_folder: bool,
}

fn parse_transfer(item: &Value, ix: usize, force_download: bool) -> Transfer {
    let key = json_str(item, "id")
        .or_else(|| json_str(item, "key"))
        .unwrap_or_else(|| format!("tr-{ix}"));
    let name = json_str(item, "name").unwrap_or_else(|| key.clone());
    let moved = item.get("moved").and_then(Value::as_u64).unwrap_or(0);
    let total = item.get("total").and_then(Value::as_u64).unwrap_or(moved);
    let rate = item.get("rate").and_then(Value::as_u64).unwrap_or(0);
    let state = match json_str(item, "state")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "moving" | "active" | "running" => TransferState::Moving { rate },
        "paused" => TransferState::Paused,
        "done" | "completed" => TransferState::Done,
        "failed" | "error" => TransferState::Failed(
            json_str(item, "error")
                .unwrap_or_else(|| "Transfer failed".into())
                .into(),
        ),
        _ => TransferState::Queued,
    };
    Transfer {
        key: key.into(),
        name: name.into(),
        upload: if force_download {
            false
        } else {
            item.get("upload").and_then(Value::as_bool).unwrap_or(false)
        },
        moved,
        total,
        state,
    }
}

fn file_explorer_enabled(view: &CatalogueView, node_id: &str) -> bool {
    view.screen()
        .and_then(|screen| crate::runtime::find_node(&screen.root, node_id))
        .is_some_and(|node| !view.control_is_disabled(node, node_id))
}

fn file_explorer_event(
    view: &mut CatalogueView,
    node_id: &str,
    kind: &str,
    event: &str,
    detail: Value,
    cx: &mut gpui::Context<CatalogueView>,
) {
    if !file_explorer_enabled(view, node_id) {
        return;
    }
    view.push_event(crate::catalogue::CatalogueEvent {
        node_id: node_id.to_owned(),
        component_type: kind.to_owned(),
        event: event.to_owned(),
        value: detail.clone(),
    });
    view.dispatch_actions(node_id, event, &detail, cx);
    cx.notify();
}

fn parse_git_status(s: Option<&str>) -> GitStatus {
    match s.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "added" | "a" => GitStatus::Added,
        "deleted" | "d" => GitStatus::Deleted,
        "untracked" | "u" => GitStatus::Untracked,
        "renamed" | "r" => GitStatus::Renamed,
        "conflicted" | "!" => GitStatus::Conflicted,
        _ => GitStatus::Modified,
    }
}

fn parse_changed_list(v: Option<&Value>) -> Vec<Changed> {
    v.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(ix, c)| Changed {
                    path: json_str(c, "path")
                        .unwrap_or_else(|| format!("file_{ix}"))
                        .into(),
                    status: parse_git_status(json_str(c, "status").as_deref()),
                    lines: None,
                })
                .collect()
        })
        .unwrap_or_default()
}

// ============================================================================
// project
// ============================================================================

fn parse_project_status(s: Option<&str>) -> Status {
    match s.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "backlog" => Status::Backlog,
        "in progress" | "in-progress" | "inprogress" | "ready" => Status::InProgress,
        "in review" | "in-review" | "inreview" => Status::InReview,
        "done" | "completed" => Status::Done,
        "canceled" | "cancelled" => Status::Canceled,
        _ => Status::Todo,
    }
}

fn parse_project_priority(s: Option<&str>) -> Priority {
    match s.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "urgent" => Priority::Urgent,
        "high" => Priority::High,
        "medium" => Priority::Medium,
        "low" => Priority::Low,
        _ => Priority::None,
    }
}

fn parse_issue_id(raw: &str) -> Option<IssueId> {
    let (team, num_str) = raw.trim().split_once('-')?;
    let valid_team = (1..=5).contains(&team.len()) && team.chars().all(|c| c.is_ascii_uppercase());
    let number = num_str.parse::<u32>().ok().filter(|n| *n > 0)?;
    valid_team.then(|| IssueId::new(team.to_owned(), number))
}

fn parse_person_opt(
    name: Option<String>,
    key: Option<String>,
    fallback_ix: usize,
) -> Option<Person> {
    let name = name?;
    if name.trim().is_empty() {
        return None;
    }
    let k = key
        .filter(|k| !k.trim().is_empty())
        .unwrap_or_else(|| format!("p-{fallback_ix}"));
    Some(Person::new(k, name))
}

fn parse_task(item: &Value, ix: usize) -> Task {
    let key = json_str(item, "value")
        .or_else(|| json_str(item, "id"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("task-{ix}"));
    let title = json_str(item, "title")
        .or_else(|| json_str(item, "label"))
        .unwrap_or_else(|| format!("Task {}", ix + 1));
    let mut task = Task::new(key, title)
        .status(parse_project_status(json_str(item, "status").as_deref()))
        .priority(parse_project_priority(
            json_str(item, "priority").as_deref(),
        ));
    if item.get("done").and_then(Value::as_bool) == Some(true) {
        task = task.status(Status::Done);
    }
    if let Some(issue) = json_str(item, "issue").and_then(|s| parse_issue_id(&s)) {
        task = task.issue(issue);
    }
    if let Some(start) = parse_date(json_str(item, "start").as_deref()) {
        task = task.starts(start);
    }
    if let Some(due) = parse_date(json_str(item, "due").as_deref()) {
        task = task.due(due);
    }
    if let Some(person) = parse_person_opt(
        json_str(item, "assignee"),
        json_str(item, "assigneeValue"),
        ix,
    ) {
        task = task.assignee(person);
    }
    task
}

#[derive(Clone, Default)]
struct ProcessListState {
    query: String,
    selected: Vec<SharedString>,
    sorts: Vec<SortKey>,
    sort_directions: BTreeMap<String, bool>,
}

struct HeldProcessListInput {
    field: gpui::Entity<TextInput>,
    _subscription: Subscription,
}

fn held_process_list_input(
    eid: &SharedString,
    state: &gpui::Entity<ProcessListState>,
    disabled: bool,
    node_id: &str,
    node_type: &str,
    view: &WeakEntity<CatalogueView>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<TextInput> {
    let initial_query = state.read(cx).query.clone();
    let state = state.clone();
    let view = view.clone();
    let node_id = node_id.to_owned();
    let node_type = node_type.to_owned();
    let held = window.use_keyed_state(
        SharedString::from(format!("{eid}-process-filter")),
        cx,
        |window, cx| {
            let field = cx.new(|cx| {
                let mut input = TextInput::new(window, cx)
                    .placeholder("Find a process")
                    .label("Find a process");
                if !initial_query.is_empty() {
                    input.set_text(initial_query, cx);
                }
                input
            });
            let subscription = cx.subscribe_in(
                &field,
                window,
                move |_, input, event: &InputEvent, _, cx| {
                    if *event != InputEvent::Changed {
                        return;
                    }
                    let query = input.read(cx).text().to_owned();
                    let _ = view.update(cx, |view, cx| {
                        if !process_list_enabled(view, &node_id, &node_type) {
                            return;
                        }
                        state.update(cx, |state, cx| {
                            state.query = query.clone();
                            cx.notify();
                        });
                        process_list_event(
                            view,
                            &node_id,
                            &node_type,
                            "ely:change",
                            json!({"name":"processFilter","value":query}),
                            cx,
                        );
                    });
                },
            );
            HeldProcessListInput {
                field,
                _subscription: subscription,
            }
        },
    );
    let field = held.read(cx).field.clone();
    if field.read(cx).is_disabled() != disabled {
        field.update(cx, |field, cx| field.set_disabled(disabled, cx));
    }
    field
}

fn process_list_enabled(view: &CatalogueView, node_id: &str, node_type: &str) -> bool {
    view.screen()
        .and_then(|screen| crate::runtime::find_node(&screen.root, node_id))
        .is_some_and(|node| node.node_type == node_type && !view.control_is_disabled(node, node_id))
}

fn process_list_event(
    view: &mut CatalogueView,
    node_id: &str,
    node_type: &str,
    event: &str,
    detail: Value,
    cx: &mut gpui::Context<CatalogueView>,
) {
    if !process_list_enabled(view, node_id, node_type) {
        return;
    }
    view.push_event(crate::catalogue::CatalogueEvent {
        node_id: node_id.to_owned(),
        component_type: node_type.to_owned(),
        event: event.to_owned(),
        value: detail.clone(),
    });
    view.dispatch_actions(node_id, event, &detail, cx);
    cx.notify();
}

fn process_list_end_payload(pids: Vec<String>) -> Value {
    json!({"action":"terminate-processes", "value":"", "formData":null, "values":[], "pids":pids})
}

fn process_value_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => value.clone(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => String::new(),
    }
}

fn process_row_keys(processes: &[(String, Vec<Cell>)]) -> Vec<String> {
    let mut seen = BTreeMap::<String, usize>::new();
    let mut used = HashSet::new();
    processes
        .iter()
        .map(|(pid, _)| {
            let count = seen.entry(pid.clone()).or_default();
            let mut key = if *count == 0 {
                pid.clone()
            } else {
                format!("{pid}-{count}")
            };
            while !used.insert(key.clone()) {
                *count += 1;
                key = format!("{pid}-{count}");
            }
            *count += 1;
            key
        })
        .collect()
}

fn process_selection_pids(
    selected: &[SharedString],
    sorted_order: &[String],
    raw_pids: &BTreeMap<String, String>,
) -> Vec<String> {
    // Match primary checked rows in the table's current sorted order, including filtered rows.
    sorted_order
        .iter()
        .filter(|key| {
            selected
                .iter()
                .any(|selected_key| selected_key.as_ref() == key.as_str())
        })
        .filter_map(|key| raw_pids.get(key).cloned())
        .collect()
}

fn process_column_index(column: &SharedString) -> usize {
    match column.as_ref() {
        "pid" => 1,
        "name" => 2,
        "user" => 3,
        "cpu" => 4,
        "memory" => 5,
        _ => 0,
    }
}

fn next_process_sorts(
    state: &ProcessListState,
    column: &SharedString,
    join: bool,
) -> (Vec<SortKey>, bool) {
    let descending = !state
        .sort_directions
        .get(column.as_ref())
        .copied()
        .unwrap_or(false);
    let mut sorts = if join {
        state.sorts.clone()
    } else {
        Vec::new()
    };
    sorts.retain(|sort| sort.column != *column);
    sorts.push(SortKey {
        column: column.clone(),
        rising: !descending,
    });
    (sorts, descending)
}

mod debugging;
use debugging::{
    render_breakpoint_list, render_debug_disassembly, render_debug_hex_viewer,
    render_debug_toolbar, render_network_inspector, render_variables_panel,
};
mod services;
use services::{
    render_api_request_builder, render_connection_manager, render_container_list,
    render_devtools_document_viewer, render_devtools_json_viewer, render_graphql_explorer,
    render_redis_key_browser, render_regex_tester,
};
mod schemas;
use schemas::{render_schema_tree, render_table_structure_editor, render_websocket_console};
mod documents;
use documents::{
    render_backlinks, render_block_editor, render_documents_favorites, render_documents_pinned,
    render_documents_viewer, render_epub_reader, render_footnote, render_text_document_pages,
};
mod writing;
use writing::{
    render_markdown_editor, render_markdown_renderer, render_page_cover, render_print_preview,
    render_rich_text_editor, render_template_picker, render_todo_item, render_trash_bin,
    render_version_history,
};
mod editor;
use editor::{
    render_code_action_menu, render_code_editor, render_completion_menu, render_cursor_position,
    render_debug_console, render_find_widget, render_problems_panel, render_search_panel,
    render_settings_editor, render_welcome_page,
};
mod files;
use files::{
    render_archive_viewer, render_download_manager, render_duplicate_finder, render_file_explorer,
    render_file_grid, render_file_icon, render_file_item, render_file_operation_progress,
    render_file_preview, render_file_search, render_files_favorites, render_hex_viewer,
    render_recent_files, render_transfer_queue,
};
mod git;
use git::{
    render_blame_view, render_branch_selector, render_changes_list, render_diff_viewer,
    render_pull_request_card, render_three_way_merge,
};
mod project;
use project::{
    render_database_view, render_gantt_chart, render_label_manager, render_milestone_progress,
    render_pomodoro_timer, render_status_select, render_task_detail_panel, render_task_item,
    render_time_tracker, render_workload_view,
};
mod processes;
use processes::{render_process_list, render_terminal};
