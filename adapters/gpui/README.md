# GPUI adapter (`elysdui-gpui`)

`adapters/gpui` is a standalone Rust crate implementing:

1. **Native `profile-v1` decoder, reconciliation state machine, and GPUI renderer** (`elysdui_gpui::profile`):
   - Validates `contracts/native/profile-v1` envelopes (`protocolVersion == "1"`, 1 MiB / 1,000 nodes / depth 32 bounds, duplicate-key preflight, closed `checkbox`/`select` props, and the 10 allowlisted capabilities).
   - Maintains `ProfileState` (`baseline` vs. `drafts`, per-field `editRevisions`, single in-flight save, exact retry payload retention, and stale `requestID`/`sessionID`/`dataVersion` guards).
   - Renders resolved nodes via `ely-gpui-component` (`Form`, `FormField`, `Input`, `Switch`, `Checkbox`, `Select`, `Button`, `Alert`), showing native errors instead of a WebView fallback.
2. **`elysdui` v1 Screen & extensible `DashboardGrid` renderer** (`elysdui_gpui::dashboard`):
   - Validates `sdui` v1 `Screen` documents and Perses-aligned `DashboardSpec` layouts.
   - Provides `WidgetPlugin` and `WidgetRegistry` (`data/StatSummary`, `dashboard/FilterSidebar`, `charts/TimeSeriesChart` by default) so host applications can register domain widgets such as custom map panels without adding domain dependencies to `elysdui`.
3. **Full SDUI catalogue validator and GPUI renderer** (`elysdui_gpui::catalogue`):
   - Loads all 1,361 embedded catalogue contracts (44 chapters, 624 primaries, 1,313 chapter-qualified names, and 48 `basic/*` templates) from `adapters/gohtmx/catalogue_manifest.json.gz`.
   - Uses the generated manifest verbatim, including its shared composition-container metadata, without load-time contract overrides.
   - Validates caller `Screen` nodes strictly against declared property contracts and renders interactive `ely-gpui-component` controls with state updates and events in `CatalogueView`.

## Running contract tests

From `adapters/gpui`:

```sh
cargo +1.99.0 test
```

## Raw SDUI screens and host actions

`CatalogueView::load_screen_with_data(screen, data, window, cx)` resolves the
screen before activation. `resolve::resolve_screen` is also available without a
window. Resolution supports data and parameter bindings, typed template
parameters, conditions, stable-key repetition, named slots and property defaults.
Invalid candidates leave the active tree and drafts intact.
Core `stack` applies its `direction`, `gap` and `align` tokens. Shared composition
containers render compiled children when supplied and preserve their declared
prop-driven content when children are absent.

The registry includes the ten semantic core types alongside the catalogue.
Use `CatalogueRegistry::global().clone()`, `register(contract)` and
`CatalogueView::with_registry(registry)` to add trusted host contracts. Declared
slot children render in a vertical layout. `header` and `leading` precede the
component body. Other slots follow it in name order. A host contract can use a
structural container for a composed component.

Control state uses node IDs. `value(name)` and `set_text(name, ...)` also accept a
field name when exactly one control has that name. Repeated names keep separate
state and appear as repeated values in `ActionRequest.fields`.

Use `on_action` or `drain_actions()` to receive declared actions. Each request
includes its action, target region, typed payload, successful form controls,
screen generation and request ID. The host owns loader execution, transport,
authentication, authorization, CSRF and external services. Load host data before
calling `load_screen_with_data`.

Return server data through `apply_action_data(&request, data, window, cx)`, or
return a resolved region through `apply_action_response`. Both preserve drafts
outside the target region. Newer requests to the same region supersede older
responses. Reloading invalidates pending requests. A response with an invalid
region or schema leaves the active tree intact.

`update_data` resolves a complete new screen and uses server values throughout.
`drain_events()` returns and clears local events. Local event history retains at
most 256 entries. Drain queued actions regularly when using the polling API.
Host actions require declared `events` with a registered event name, a host action
key and an existing region target. Payload extraction uses declared JSON Pointers
and exact JSON types.

`fail_action` displays a current host failure while preserving drafts and the
request identity for a host-managed retry. Server-side ordering and idempotency
remain host responsibilities.

## RenderSurface frames

`rendering/RenderSurface` and its aliases `ShaderView`, `CameraTexture`,
`ZeroCopyTexture`, and `MetalSurface` share one contract. With `field: true`,
the catalogue draws its local contour field and exposes a **Source position**
slider. Its `change` event carries `{ "position": number }`. With
`field: false`, the host supplies the frame through `CatalogueView`:

```rust
use elysdui_gpui::catalogue::{CatalogueView, RenderSurfaceFrame};
use gpui::Task;

let catalogue = CatalogueView::new().on_render_surface(|request, _cx| {
    let pixel_len = usize::try_from(request.width).unwrap()
        * usize::try_from(request.height).unwrap()
        * 4;
    Task::ready(Ok(RenderSurfaceFrame {
        width: request.width,
        height: request.height,
        pixels: vec![0; pixel_len], // row-major RGBA
    }))
});
```

`width` and `height` are physical pixels. A frame must return the same values
and exactly `width * height * 4` RGBA bytes. `revision` is a string supplied by
the screen. A stale request is rejected without changing the current frame; a
current frame with invalid dimensions or byte count is rejected with an error.

The callback result is delivered automatically. For delayed delivery, retain
the `RenderSurfaceRequest` received by the callback and call
`CatalogueView::apply_render_surface_frame(&request, frame, cx)`. The request's
identity fields are private; do not construct or alter a request. Call
`retry_render_surface(node_id, cx)` to discard the current host frame and queue
one fresh request on the next paint. Render-surface frames are separate from
region action responses; `apply_action_response` keeps its existing behavior.

For Perses documents containing provider extension fields, use `PersesDocument`
and edit its `dashboard` field. Its serializer preserves unmodelled data through
edits. `DashboardSpec::from_perses_json` reports extension fields that its typed
model cannot retain.

Semantic parity fixtures and core contracts are generated from the Go core.
Verify their freshness from the repository root with
`go run scripts/ci/gpui-semantic-fixtures.go -check`.

## Ely and GPUI Kit

Install an asset source that serves Ely before Kit, for example
`ely_gpui_component::Assets::before(gpui_kit::assets::Assets)` with Kit's
`assets` feature. Call `elysdui_gpui::init(cx)?` once before opening a
window. Wrap the view in Kit's component Root. Use
`elysdui_gpui::set_design_mode(mode, cx)` on appearance changes. Each
library keeps its own palette. The host owns touch mode, reduced motion
and system text scaling. See the iOS validation host for the complete setup.

Core buttons use Ely control sizes. Both xs and sm select Sm because Ely
has three control sizes. The default selects Md and lg selects Lg. Ely
still applies its touch minimum.

## Checking upstream API changes

After fetching the locked dependencies, run `sh scripts/check_api.sh`
with the CI Rust toolchain on macOS. The audit uses rustdoc JSON for the
enabled features of Ely, Kit and GPUI Component. Kit reexports component
types. Each type is counted in the crate that defines it.

The report compares public structs implementing Render, RenderOnce,
Element or IntoElement and their public inherent method names. Candidate
contracts use normalized names and primary aliases. Unmatched methods
include constructors, imperative operations and helpers. Review candidates
against the renderer and exercise the relevant behaviors before accepting
a baseline change. Trait extensions, method signatures and platform-only
APIs outside this build need separate review. A name match alone does not
establish behavior.

Review the diff, then copy target/gpui-api.json to scripts/api-baseline.json
when changes are intentional. The integration runner also checks that the
catalogue fixtures avoid the generic family renderer and saves the dispatch
report next to the suite report.

The manual review in `scripts/api-review.json` tracks the original 141 review
candidates, including the types with new native contracts. A direct entry identifies a renderer use.
An alternative identifies a related contract. A part is a supporting
Rust type. An embedded type is created by its parent. Host entries
require an application window, dock or debug context.

The GPUI-only contracts in `src/native_contracts.json` extend registry
lookup. The shared catalogue count and fixture list stay unchanged.
Call `elysdui_gpui::init` before rendering Kit components. Use
`catalogue::host::open_window` for an initialized view and
`catalogue::host::dock_tabs` for separate tab views. Kit owns the drag
preview. The host inspector is available in debug builds.

For example, this node emits `change` with the selected item value.

```json
{
  "id": "section",
  "type": "navigation/BottomNavBar",
  "props": {
    "value": "home",
    "items": [
      {"label": "Home", "value": "home", "icon": "home"},
      {"label": "Files", "value": "files", "icon": "folder"}
    ]
  }
}
```

Transcript times use milliseconds. The canvas reports edits as actions
and keeps the selection in the view. The data owner applies edits to
the shape list. The price ladder emits the side and price of a click.
The host decides how to process that action.

`scripts/check_api.sh` also checks the split renderer guards and writes
`gpui-methods.jsonl` in the Cargo target directory. Each row compares one
method with one candidate contract. Callback candidates come from events.
Other candidates come from properties. The behavior note applies to the
type as a whole. A candidate still requires a check of the value, event
payload and state transition. An empty list can indicate a constructor,
an internal method or a renamed binding.

For a fast local audit after changes to the renderer, run these commands
from the GPUI adapter. Run the complete API check when dependencies change.

```sh
python3 -B scripts/check_review.py > /tmp/gpui-methods.jsonl
python3 -B scripts/semantic_audit.py /tmp/gpui-methods.jsonl \
  --test-log "$FRESH_RUST_TEST_LOG" --output /tmp/gpui-semantic.json
```

Use a successful log from the current checkout. Omit the log for a static
report. The audit indexes source literals once. Literal candidates still
need a behavioral check. Only explicitly mapped Rust paths, contracts
and methods can receive a passing test status. This status covers the
tested inputs only. Constructors and host or supporting types have
separate categories.

Runtime event evidence comes from `tests/declared_event_behavior.rs`
(`SDUI_EVENT_AUDIT_REPORT`) and `tests/declared_event_audit.rs`
(`SDUI_EVENT_A11Y_REPORT`). `change` and `ely:change` are equivalent
because `dispatch_actions` treats them as one binding pair. A display-only
alias, or one whose interaction differs from its primary type, is recorded
as `not_applicable_variant` with the reason instead of a passing result.

Run the complete audit, including generated property cases, catalogue click
and accessibility event observations, and the fail-closed verdict, with:

```sh
python3 -B scripts/run_semantic_audit.py \
  --ios-log /path/to/iphone/actions.log \
  --ios-log /path/to/ipad/actions.log
```

The runner exits non-zero when any row remains `source_backed_static_match`
or `unproven`, and writes every test log, case file and report under
`target/semantic-audit/` by default.
