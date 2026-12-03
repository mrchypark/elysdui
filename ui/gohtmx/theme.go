package ui

import (
	"fmt"
	"html/template"
	"strings"
)

// ThemeTokens defines semantic CSS custom properties for a light or dark theme mode.
type ThemeTokens struct {
	Paper       string
	Surface     string
	Sidebar     string
	Ink         string
	Muted       string
	Line        string
	Accent      string
	AccentHover string
	AccentTint  string
	OnAccent    string
}

// BrandPalette pairs light and dark ThemeTokens under a named preset.
type BrandPalette struct {
	Name  string
	Light ThemeTokens
	Dark  ThemeTokens
}

// BrandGreenPalette returns the built-in green brand light/dark palette preset.
func BrandGreenPalette() BrandPalette {
	return BrandPalette{
		Name: "green",
		Light: ThemeTokens{
			Paper:       "#f7faf8",
			Surface:     "#ffffff",
			Sidebar:     "#f1f6f3",
			Ink:         "#132019",
			Muted:       "#52635a",
			Line:        "#d7e3dc",
			Accent:      "#15803d",
			AccentHover: "#166534",
			AccentTint:  "#e6f4ea",
			OnAccent:    "#ffffff",
		},
		Dark: ThemeTokens{
			Paper:       "#0d1410",
			Surface:     "#131d17",
			Sidebar:     "#101914",
			Ink:         "#ebf4ee",
			Muted:       "#97aba0",
			Line:        "#25362c",
			Accent:      "#4ade80",
			AccentHover: "#22c55e",
			AccentTint:  "rgba(74, 222, 128, 0.14)",
			OnAccent:    "#07170d",
		},
	}
}

// BrandPreset returns a built-in BrandPalette by name (currently "green").
func BrandPreset(name string) (BrandPalette, bool) {
	switch strings.ToLower(strings.TrimSpace(name)) {
	case "green":
		return BrandGreenPalette(), true
	default:
		return BrandPalette{}, false
	}
}

func emitTokenLines(b *strings.Builder, t ThemeTokens) {
	pairs := [][2]string{
		{"--color-paper", t.Paper},
		{"--surface", t.Surface},
		{"--sidebar", t.Sidebar},
		{"--color-ink", t.Ink},
		{"--color-muted", t.Muted},
		{"--color-line", t.Line},
		{"--color-accent", t.Accent},
		{"--accent-hover", t.AccentHover},
		{"--accent-tint", t.AccentTint},
		{"--on-accent", t.OnAccent},
	}
	for _, p := range pairs {
		if v := strings.TrimSpace(p[1]); v != "" {
			if strings.ContainsAny(v, "{};<>") {
				continue
			}
			fmt.Fprintf(b, "%s:%s;", p[0], v)
		}
	}
	if strings.TrimSpace(t.Line) != "" {
		b.WriteString("--border:var(--color-line);--line:var(--color-line);")
	}
	if strings.TrimSpace(t.Ink) != "" {
		b.WriteString("--ink:var(--color-ink);")
	}
	if strings.TrimSpace(t.Paper) != "" {
		b.WriteString("--paper:var(--color-paper);")
	}
}

// BrandThemeCSS renders :root, :root[data-theme='dark'], and prefers-color-scheme:dark
// CSS variable rules for p without overriding [data-ely-family] or forcing color-scheme.
func BrandThemeCSS(p BrandPalette) template.CSS {
	var b strings.Builder
	var lightBuf, darkBuf strings.Builder
	emitTokenLines(&lightBuf, p.Light)
	emitTokenLines(&darkBuf, p.Dark)
	if lightBuf.Len() > 0 {
		b.WriteString(":root{")
		b.WriteString(lightBuf.String())
		b.WriteString("}")
	}
	if darkBuf.Len() > 0 {
		if b.Len() > 0 {
			b.WriteByte('\n')
		}
		b.WriteString(":root[data-theme='dark']{")
		b.WriteString(darkBuf.String())
		b.WriteString("}")
		b.WriteString("\n@media (prefers-color-scheme:dark){:root:not([data-theme='light']){")
		b.WriteString(darkBuf.String())
		b.WriteString("}}")
	}
	return template.CSS(b.String())
}

// BrandThemeStyle renders a <style> element for BrandPalette or a named preset.
func BrandThemeStyle(v any) template.HTML {
	var p BrandPalette
	switch x := v.(type) {
	case BrandPalette:
		p = x
	case *BrandPalette:
		if x != nil {
			p = *x
		}
	case string:
		preset, ok := BrandPreset(x)
		if !ok {
			return ""
		}
		p = preset
	default:
		return ""
	}
	css := BrandThemeCSS(p)
	if css == "" {
		return ""
	}
	return template.HTML("<style data-ely-brand-theme=\"" + template.HTMLEscapeString(p.Name) + "\">" + string(css) + "</style>")
}
