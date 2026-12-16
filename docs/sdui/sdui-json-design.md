# SDUI JSON contract and renderer boundaries

This document defines the shared authoring contract for version `"1"` SDUI
screens. The same screen document is rendered by the Go/htmx web adapter and
the GPUI adapter. The bounded native profile is projected from the shared
semantic plan into its capability-negotiated envelope. Renderers may differ in
widget implementation and transport, while the semantic JSON, component names,
property contracts, actions and composition rules remain shared.

## Implementation layers

| Layer | Location | Responsibility |
| --- | --- | --- |
| Ely web UI | `ui/gohtmx` | Trusted HTML templates, styles, assets and component inventory. It has no SDUI dependency. |
| Web SDUI adapter | `adapters/gohtmx` | Binds SDUI contracts to the Ely web renderer, renders HTML regions and owns HTTP actions. |
| Semantic core | `sdui` | Decodes, validates, compiles, resolves and bounds the renderer-neutral screen model. |
| Catalogue generator | `internal/sduicatalogue` | Derives reviewed contracts from the actual `ui/gohtmx` templates and build-time fixtures. |
| GPUI adapter | `adapters/gpui` | Consumes the shared v1 screen model and the generated `adapters/gohtmx/catalogue_manifest.json.gz` contracts. |
| Custom registries | host code | Register trusted components, slots, URL policies and action allowlists. Screen JSON cannot register or replace them. |

`ui/gohtmx` remains a standalone UI package. SDUI-specific names, types and
transport fields belong to `sdui` and the adapters. The web SDUI adapter uses
type aliases for `sdui.Screen`, `sdui.Node`, `sdui.Event` and the other
authoring types, so its screen schema has one definition.

## One screen grammar

A screen document contains:

- `version`: the string `"1"`. It identifies the JSON grammar, not a deployed
  screen revision.
- `id`: a stable, letter-led identifier of at most 128 characters.
- `loader`: an optional host capability key. It resolves to trusted host code
  and is never treated as a URL.
- `templates`: optional screen-local reusable trees with typed parameters.
- `root`: one node tree. The root may be a region, a structural container or a
  registered component.

Each node has one of two concrete roles:

- A concrete node selects a registered `type` and supplies literal `props`,
  data `bindings`, optional `children` or named `slots`, and optional
  `event`/`events`, `when` and `repeat`.
- A reusable node selects `use` and supplies literal `params` or
  `paramBindings`. It may also supply `when` and `repeat`. Component props,
  children, slots and events are defined inside the reusable template.

Literal values and data references are separate fields. A property cannot be
present in both `props` and `bindings`. New documents should use the `events`
array for interactions. The older single `event` form remains accepted during
version 1 compatibility, and `event` and `events` are mutually exclusive on one
node.

## Data references and composition

Bindings accept legacy dotted paths and RFC 6901 JSON Pointers. Explicit scopes
make the source clear:

- `/@data/...` reads root loader data.
- `/@params/...` reads the current template parameter scope.
- `/@vars/<name>/...` reads a named repeat item.
- A leading slash without a scope reads root loader data. `/@data` is preferred
  for new documents because a literal root key beginning with `@` stays
  unambiguous.

The supported `when` operators are `eq`, `ne`, `exists`, `all`, `any` and
`not`. Equality is typed and bounded. Conditions are data-only predicates;
arithmetic, function calls and interpolation belong to the host loader. A false
branch is still compiled and capability-checked, while its data-dependent
bindings are evaluated only when shown.

`repeat` accepts an array reference, a local item name and a stable string or
integer key. Missing, duplicate or invalid keys fail the render. Item identity
is incorporated into generated IDs so reordering preserves control identity
without exposing keys in DOM IDs.

Reusable templates are local to the screen. Uses are type-checked, cycles and
unexpanded invalid definitions fail compilation, and each use receives a fresh
parameter scope. Templates cannot import remote documents, select Go templates
or grant host capabilities. Named `slots` are opt-in capabilities declared by a
trusted component contract. Slot content consists of compiled nodes and is
rendered by the adapter before insertion.

### Structural and catalogue containers

The core structural primitives are `stack`, `region` and `form`. They accept
`children` and establish the stable region and form boundaries used by actions
and request validation.

The shared catalogue also declares reviewed composition containers. In version
1 these are `basic/card`, `basic/grid`, `basic/stack`, `layout/Card`,
`layout/Fieldset`, `layout/Frame`, `layout/Group`, `layout/HStack`,
`layout/Masonry`, `layout/Panel`, `layout/Section`, `layout/SimpleGrid`,
`layout/Stack`, `layout/VStack` and `layout/Well`. Their manifest entries carry
`"container": "stack"`. Both the web adapter and GPUI read that declaration
from the generated manifest.

For these containers, `children` render inside the component's reviewed content
area. Component props remain available alongside children. When children are
absent, the component renders its normal prop-driven content. Components without
a `container` declaration reject `children`. Use `slots` for named component
regions declared by a trusted contract.

The web adapter passes resolved child HTML to its own templates through an
internal `SDUINodeContent` map entry. That entry is renderer-owned, is never
part of the screen JSON or generated property schema, and cannot be claimed by
a component property or slot target.

Regions must always exist. A region cannot be conditional, repeated or nested
under a conditional or repeated ancestor, including through templates and
slots. Put variable content inside an always-present region so replacement
targets remain stable. Nested forms, including form-containing catalogue
components, are rejected.

## Catalogue contract pipeline

Component semantics originate in the reviewed Ely implementation rather than a
separate SDUI-only catalogue:

1. `ui/gohtmx` templates and assets define the web component markup.
2. `internal/sduicatalogue` analyzes the actual template parse trees and
   build-time caller fixtures. It derives closed property schemas, required
   fields, defaults, bounds, events, assets, form metadata and composition
   container declarations.
3. `go generate ./adapters/gohtmx` writes deterministic gzip artifacts:
   `adapters/gohtmx/catalogue_manifest.json.gz` and
   `adapters/gohtmx/testdata/catalogue_fixtures.json.gz`.
4. `adapters/gohtmx` renders the manifest contracts into HTML. GPUI embeds the
   same manifest verbatim and validates the same `version: "1"` screen model.
   It must not add or remove shared contract metadata at load time.
5. Go semantic core contracts are exported to
   `adapters/gpui/src/core_contracts.json` and resolver parity fixtures by
   `scripts/ci/gpui-semantic-fixtures.go`.

A component that is only available on GPUI belongs in
`adapters/gpui/src/native_contracts.json` and is documented as a renderer
extension. A common screen uses names and properties present in the shared
manifest. Raising a catalogue component's capability, changing its required
properties or adding a composition container requires regenerating the manifest
and running the checks for both adapters:

```sh
go generate ./adapters/gohtmx
go run ./cmd/sdui-catalogue -check
go run scripts/ci/gpui-semantic-fixtures.go -check
```

The manifest and generated fixtures stay deterministic. Gallery fixture data is
build-time evidence only and is never installed as production defaults.

## Action and renderer transport

A screen document defines semantic interactions, not an HTML transport. An event
binding contains:

- `on`: a registered event name for the component.
- `action`: a host capability key.
- `target`: an existing region in the same compiled screen.
- `sourceAction`: optional exact widget selector for advanced controls.
- `payload`: optional typed JSON Pointer extraction from event detail.

Loaders and actions are registered by the host with authentication,
authorization, CSRF and business validation. The JSON cannot grant capability
permission. Form field submission and file handling stay on the adapter's
validated request path; all submitted values are revalidated by the host.

A transport envelope keeps three identifiers separate:

- `version` is the screen grammar version.
- `screenRevision` is the host-owned identity of an active compiled screen.
- `dataVersion` is the server data version for mutation and conflict checks.

An action request identifies the screen revision, data version, node,
registered event, action, target, request identity and submitted fields or
payload. Retry uses the same request identity and content. Responses apply only
to the current request and session, validate before replacing the declared
region, and preserve unrelated drafts. A stale revision produces an explicit
conflict and leaves drafts in place. Automatic reload is a host policy and must
not silently discard user input.

The web adapter uses an owned browser bridge for this region protocol and
notifies htmx processing hooks after a replacement. GPUI maps the same event
bindings to native callbacks and region replacement. Transport fields such as
endpoints, CSRF tokens, HTML wrappers, HTMX attributes, renderer selectors and
asset URLs stay in adapter code and are never authored in screen JSON.

## Validation, security and budgets

Strict validation runs in stages:

1. Strict JSON decoding rejects unknown fields, duplicate keys, trailing input,
   invalid UTF-8 and schemas over 1 MiB.
2. Compilation validates version, IDs, registered types and nested contracts,
   literal/binding separation, templates, slots, conditions, repetition,
   region placement, action/target pairs and form composition. All paths
   including hidden branches and unused templates are checked.
3. Resolution evaluates data-dependent bindings, conditions and repeats with
   independent value and node budgets. It fails before rendering on missing or
   invalid data.
4. Rendering writes into bounded intermediate and final buffers up to 2 MiB.
   A failed binding or template cannot leave a partial successful region.

The default limits are 1,000 expanded nodes, depth 32, paths of 512 bytes and
32 pointer segments, and bounded condition and collection sizes. Reviewed
property contracts may raise individual limits up to the documented hard caps.
Normalization has a shared 2 MiB budget. Repeated instances, including
conditionally hidden ones, consume the node budget.

Screen values remain untrusted data. Trusted strings cannot become HTML, CSS,
JavaScript, arbitrary attributes, class names, renderer selectors, action URLs
or unrestricted HTMX configuration. URL-like properties use reviewed formats
and an explicit host URL policy. Sandboxed document components keep their fixed
script-disabled sandbox. Library code, host loaders and host actions remain
trusted code and require normal review.

## Primary references

The format choices were informed by these public specifications and projects,
reviewed on 2026-10-14. Their wire formats are not imported wholesale.

| Reference | Relevant choice |
| --- | --- |
| [JSON Forms controls](https://jsonforms.io/docs/uischema/controls/) | Presentation props remain separate from bound data. |
| [DivKit templates](https://divkit.tech/docs/en/concepts/templates) | Typed screen-local parameterized templates with explicit uses. |
| [Adaptive Cards templating](https://learn.microsoft.com/en-us/adaptive-cards/templating/language) | Explicit data scopes, `when` conditions and array repetition. |
| [DivKit typed actions](https://divkit.tech/docs/en/concepts/interaction#typed-actions) | Structured action, target and typed payload selection. |
| [JSON Schema](https://json-schema.org/understanding-json-schema/structuring) | Editor schemas generated from the actual registry contracts. |
| [RFC 6901 JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901) | Escaped object keys and array addressing; Ely scope prefixes are layered on top. |

## Deliberate exclusions

Version 1 has no raw trusted HTML, arbitrary CSS or attributes, JavaScript,
expressions, remote includes, renderer overrides, implicit action URLs or
automatic capability grants. Adding a shared capability requires updating the
semantic contract, the generated catalogue where applicable, both adapters and
the corresponding tests. Renderer-specific capabilities stay in adapter
contracts and do not change the shared JSON grammar.
