# `ui/gohtmx`

Go `html/template` + HTMX component library for `elysdui`.

## Entrypoints

- **`ui.NewTemplates()` / `ui.NewTemplatesForLocale(locale)`**: Parses all embedded component and pattern templates (`ely-patterns.html`, `ely-controls.html`, `shadcn-*.html`, `ui-client.html`) with `ui.Funcs()`.
- **`ui.BindAssets(mux)`**: Serves embedded static assets under `/assets/` with immutable caching when `?v=<hash>` matches.
- **`ui.Assets()`**: Returns the embedded `fs.FS` rooted at `assets/` for custom routers (`chi`, `gin`, `echo`) or custom mount prefixes.
- **`ui.AssetURL(name)` / `{{assetURL "app.css"}}`**: Emits `/assets/<name>?v=<hash>` so `BindAssets` can serve `Cache-Control: public, max-age=31536000, immutable`.
- **`ui.BrandThemeStyle(palette)` / `ui.BrandThemeCSS(palette)`**: Emits light/dark CSS custom properties for all 19 semantic `ThemeTokens`.

## HTML `<head>` & Client Templates

1. Load `{{assetURL "app.css"}}` and `{{template "ui-component-assets"}}`.
2. Load `<script src="{{assetURL "theme.js"}}"></script>` **synchronously in `<head>`** (without `defer`) to prevent FOUC and enable `[data-theme-toggle]`, `[data-theme-select]`, and `data-mode-only`.
3. Render `{{template "ui-client-templates"}}` once in the page if importing `createControl`, `createToast`, or `createChip` from `/assets/ui-controls.js`.

See [Getting Started](../../docs/gohtmx/getting-started.md) for full integration examples.
