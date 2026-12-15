//! Native profile and dashboard scenes for the iOS validation host.

use std::collections::BTreeMap;

use ely_gpui_component::dashboard::Tile;
use elysdui_gpui::{
    dashboard::{DashboardRenderer, DashboardSpec, Screen, WidgetRegistry},
    profile::{PendingKind, ProfileState, ProfileView},
};
use gpui::{AnyElement, App, AppContext, Context, Entity, IntoElement, Render, Window};
use serde_json::{json, Value};

const PROFILE_CONTROLS_READY: &[u8] =
    include_bytes!("../../../../contracts/native/profile-v1/fixtures/profile-controls-ready.json");

const DASHBOARD_FIXTURE: &str = r##"
{
  "kind": "Dashboard",
  "metadata": {"name": "native-validation"},
  "spec": {
    "display": {"name": "Native validation"},
    "variables": [{"kind": "Text", "spec": {"name": "environment", "label": "Environment", "value": "simulator"}}],
    "panels": {
      "summary": {
        "kind": "Panel",
        "spec": {
          "display": {"name": "Validation summary"},
          "plugin": {"kind": "StatChart", "spec": {"metrics": [{"label": "Scenes", "value": 2, "decimals": 0}]}}
        }
      },
      "health": {
        "kind": "Panel",
        "spec": {
          "display": {"name": "Validation health"},
          "plugin": {"kind": "StatChart", "spec": {"metrics": [{"label": "Checks", "value": 2, "decimals": 0}]}}
        }
      }
    },
    "layouts": [{
      "kind": "Grid",
      "spec": {
        "columns": 12,
        "items": [
          {"x": 0, "y": 0, "width": 6, "height": 3, "content": {"$ref": "#/spec/panels/summary"}},
          {"x": 6, "y": 0, "width": 6, "height": 3, "content": {"$ref": "#/spec/panels/health"}}
        ]
      }
    }],
    "duration": "1h",
    "timezone": "UTC"
  }
}
"##;

/// A native scene that the parent host can render beside the catalogue view.
pub enum NativeScene {
    Profile(Entity<ProfileView>),
    Dashboard(Entity<DashboardScene>),
}

/// Real dashboard state rendered by `DashboardRenderer`.
pub struct DashboardScene {
    screen: Screen,
    tiles: Vec<Tile>,
    variables: BTreeMap<String, Option<String>>,
    registry: WidgetRegistry,
    changes: Vec<Value>,
}

/// Create a scene for the requested validation mode.
pub fn create(mode: &str, window: &mut Window, cx: &mut App) -> Option<NativeScene> {
    match mode {
        "profile" => create_profile(window, cx).map(NativeScene::Profile),
        "dashboard" => create_dashboard(cx).map(NativeScene::Dashboard),
        _ => None,
    }
}

impl NativeScene {
    /// Return the entity as a native GPUI element.
    pub fn element(&self) -> AnyElement {
        match self {
            Self::Profile(scene) => scene.clone().into_any_element(),
            Self::Dashboard(scene) => scene.clone().into_any_element(),
        }
    }

    /// Return public, host-safe state for the validation report.
    pub fn snapshot(&self, cx: &App) -> Value {
        match self {
            Self::Profile(scene) => profile_snapshot(scene.read(cx), cx),
            Self::Dashboard(scene) => scene.read(cx).snapshot(),
        }
    }
}

impl DashboardScene {
    fn snapshot(&self) -> Value {
        json!({
            "kind": "dashboard",
            "screenID": self.screen.id,
            "tiles": tiles_value(&self.tiles),
            "variables": self.variables,
            "changes": self.changes,
        })
    }
}

impl Render for DashboardScene {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        DashboardRenderer::render_grid(
            "native-validation-dashboard",
            &self.screen,
            self.tiles.clone(),
            &self.registry,
            &self.variables,
            move |tiles, _, app| {
                let _ = weak.update(app, |scene, cx| {
                    scene.tiles = tiles;
                    let change =
                        json!({"kind": "dashboard-change", "tiles": tiles_value(&scene.tiles)});
                    scene.changes.push(change.clone());
                    super::report(change);
                    cx.notify();
                });
            },
            window,
            cx,
        )
    }
}

fn create_profile(window: &mut Window, cx: &mut App) -> Option<Entity<ProfileView>> {
    let profile = cx.new(|_| {
        ProfileView::new().on_request(|request, _, _| {
            let body = request
                .body
                .as_deref()
                .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
                .unwrap_or(Value::Null);
            super::report(json!({
                "kind": "profile-request",
                "requestID": request.request_id,
                "requestKind": pending_kind_value(&request.kind),
                "body": body,
            }));
        })
    });
    profile
        .update(cx, |view, cx| {
            let envelope = elysdui_gpui::profile::decode_envelope(PROFILE_CONTROLS_READY)?;
            view.begin_load(false, envelope.request_id.clone())?;
            view.apply_response_bytes(PROFILE_CONTROLS_READY, window, cx)?;
            Ok::<(), elysdui_gpui::profile::ProtocolFailure>(())
        })
        .ok()?;
    Some(profile)
}

fn create_dashboard(cx: &mut App) -> Option<Entity<DashboardScene>> {
    let spec = DashboardSpec::from_perses_json(DASHBOARD_FIXTURE).ok()?;
    let tiles = spec.tiles(false);
    let variables = spec.variable_map();
    let screen = spec.to_elysdui_screen("native-validation-dashboard");
    DashboardRenderer::validate_grid(&screen, &tiles).expect("valid native dashboard grid");
    Some(cx.new(|_| DashboardScene {
        screen,
        tiles,
        variables,
        registry: WidgetRegistry::with_defaults(),
        changes: Vec::new(),
    }))
}

fn profile_snapshot(view: &ProfileView, _cx: &App) -> Value {
    let state: &ProfileState = view.state();
    json!({
        "kind": "profile",
        "drafts": state.drafts(),
        "baseline": state.baseline(),
        "errors": state.field_errors(),
        "status": state.status_message(),
        "phase": format!("{:?}", state.phase()),
        "pending": state.pending().map(|request| json!({
            "requestID": request.request_id,
            "kind": pending_kind_value(&request.kind),
            "body": request.body.as_deref().and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok()),
        })),
        "failure": state.failure_message(),
        "decodeError": view.decode_error(),
        "hasUnsavedChanges": state.has_unsaved_changes(),
    })
}

fn pending_kind_value(kind: &PendingKind) -> Value {
    match kind {
        PendingKind::Load => json!({"type": "load"}),
        PendingKind::Save(request) => json!({"type": "save", "request": request}),
    }
}

fn tiles_value(tiles: &[Tile]) -> Value {
    Value::Array(
        tiles
            .iter()
            .map(|tile| {
                json!({
                    "key": tile.key.to_string(),
                    "x": tile.x,
                    "y": tile.y,
                    "width": tile.w,
                    "height": tile.h,
                })
            })
            .collect(),
    )
}
