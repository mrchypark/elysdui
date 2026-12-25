package ui

import (
	"fmt"
	"html/template"
	"strings"
)

// ThemeTokens defines semantic CSS custom properties for a light or dark theme mode.
type ThemeTokens struct {
	Paper           string `json:"paper,omitempty"`
	Surface         string `json:"surface,omitempty"`
	Sidebar         string `json:"sidebar,omitempty"`
	Ink             string `json:"ink,omitempty"`
	Muted           string `json:"muted,omitempty"`
	Line            string `json:"line,omitempty"`
	Border          string `json:"border,omitempty"`
	Accent          string `json:"accent,omitempty"`
	AccentHover     string `json:"accentHover,omitempty"`
	AccentTint      string `json:"accentTint,omitempty"`
	OnAccent        string `json:"onAccent,omitempty"`
	Focus           string `json:"focus,omitempty"`
	Draft           string `json:"draft,omitempty"`
	DraftTint       string `json:"draftTint,omitempty"`
	Approved        string `json:"approved,omitempty"`
	ApprovedTint    string `json:"approvedTint,omitempty"`
	Warning         string `json:"warning,omitempty"`
	WarningTint     string `json:"warningTint,omitempty"`
	Error           string `json:"error,omitempty"`
	ErrorTint       string `json:"errorTint,omitempty"`
	ShadowSm        string `json:"shadowSm,omitempty"`
	ShadowMd        string `json:"shadowMd,omitempty"`
	NavActiveBg     string `json:"navActiveBg,omitempty"`
	NavActiveFg     string `json:"navActiveFg,omitempty"`
	NavActiveWeight string `json:"navActiveWeight,omitempty"`
}

// BrandPalette pairs light and dark ThemeTokens under a named preset, with
// optional shared typography and border-radius tokens emitted on :root.
type BrandPalette struct {
	Name     string      `json:"name,omitempty"`
	FontSans string      `json:"fontSans,omitempty"`
	FontMono string      `json:"fontMono,omitempty"`
	RadiusSm string      `json:"radiusSm,omitempty"`
	RadiusMd string      `json:"radiusMd,omitempty"`
	RadiusLg string      `json:"radiusLg,omitempty"`
	Light    ThemeTokens `json:"light,omitempty"`
	Dark     ThemeTokens `json:"dark,omitempty"`
}

// BrandGreenPalette returns the built-in green brand light/dark palette preset.
func BrandGreenPalette() BrandPalette {
	return BrandPalette{
		Name: "green",
		Light: ThemeTokens{
			Paper:        "#f7faf8",
			Surface:      "#ffffff",
			Sidebar:      "#f1f6f3",
			Ink:          "#132019",
			Muted:        "#52635a",
			Line:         "#d7e3dc",
			Border:       "#6b7d73",
			Accent:       "#15803d",
			AccentHover:  "#166534",
			AccentTint:   "#e6f4ea",
			OnAccent:     "#ffffff",
			Focus:        "#15803d",
			Draft:        "#52635a",
			DraftTint:    "#eef4f0",
			Approved:     "#147538",
			ApprovedTint: "#e6f4ea",
			Warning:      "#a25f12",
			WarningTint:  "#fef2dd",
			Error:        "#ba3e38",
			ErrorTint:    "#ffefec",
			ShadowSm:     "0 1px 2px rgba(19, 32, 25, 0.06)",
			ShadowMd:     "0 8px 24px rgba(19, 32, 25, 0.12)",
		},
		Dark: ThemeTokens{
			Paper:        "#0d1410",
			Surface:      "#131d17",
			Sidebar:      "#101914",
			Ink:          "#ebf4ee",
			Muted:        "#97aba0",
			Line:         "#25362c",
			Border:       "#6e8478",
			Accent:       "#4ade80",
			AccentHover:  "#22c55e",
			AccentTint:   "rgba(74, 222, 128, 0.14)",
			OnAccent:     "#07170d",
			Focus:        "#4ade80",
			Draft:        "#97aba0",
			DraftTint:    "#19261f",
			Approved:     "#6bbc89",
			ApprovedTint: "#182c1f",
			Warning:      "#e8b45e",
			WarningTint:  "#342611",
			Error:        "#e5756e",
			ErrorTint:    "#3a1d1b",
			ShadowSm:     "0 1px 2px rgba(0, 0, 0, 0.32)",
			ShadowMd:     "0 8px 24px rgba(0, 0, 0, 0.48)",
		},
	}
}

// BrandElyPalette returns the built-in Ely Neutral light/dark palette preset matching ely GPUI.
func BrandElyPalette() BrandPalette {
	return BrandPalette{
		Name: "ely",
		Light: ThemeTokens{
			Paper:        "#FCFAF7",
			Surface:      "#FFFFFF",
			Sidebar:      "#F6F4F1",
			Ink:          "#181613",
			Muted:        "#605D5A",
			Line:         "#E1DFDD",
			Border:       "#82807D",
			Accent:       "#181613",
			AccentHover:  "#302D2B",
			AccentTint:   "#F2F0ED",
			OnAccent:     "#FCFAF7",
			Focus:        "#3772BB",
			Draft:        "#605D5A",
			DraftTint:    "#F6F4F1",
			Approved:     "#267B4C",
			ApprovedTint: "#E7F9EC",
			Warning:      "#A25F12",
			WarningTint:  "#FEF2DD",
			Error:        "#BA3E38",
			ErrorTint:    "#FFEFEC",
			ShadowSm:     "0 1px 2px rgba(24, 22, 19, 0.06)",
			ShadowMd:     "0 8px 24px rgba(24, 22, 19, 0.12)",
		},
		Dark: ThemeTokens{
			Paper:        "#252525",
			Surface:      "#2C2C2C",
			Sidebar:      "#202020",
			Ink:          "#F3F1F0",
			Muted:        "#C4C2C0",
			Line:         "#3F3F3F",
			Border:       "#858380",
			Accent:       "#F3F1F0",
			AccentHover:  "#D9D7D5",
			AccentTint:   "#383838",
			OnAccent:     "#252525",
			Focus:        "#69A1E8",
			Draft:        "#C4C2C0",
			DraftTint:    "#202020",
			Approved:     "#6BBC89",
			ApprovedTint: "#182C1F",
			Warning:      "#E8B45E",
			WarningTint:  "#342611",
			Error:        "#E5756E",
			ErrorTint:    "#3A1D1B",
			ShadowSm:     "0 1px 2px rgba(0, 0, 0, 0.32)",
			ShadowMd:     "0 8px 24px rgba(0, 0, 0, 0.48)",
		},
	}
}

// BrandPresetNames returns the supported built-in BrandPalette preset names.
func BrandPresetNames() []string {
	return []string{"ely", "green"}
}

// BrandPreset returns a built-in BrandPalette by name ("ely" or "green").
func BrandPreset(name string) (BrandPalette, bool) {
	switch strings.ToLower(strings.TrimSpace(name)) {
	case "ely":
		return BrandElyPalette(), true
	case "green":
		return BrandGreenPalette(), true
	default:
		return BrandPalette{}, false
	}
}

func safeCSSTokenValue(raw string) (string, bool) {
	v := strings.TrimSpace(raw)
	if v == "" {
		return "", false
	}
	lower := strings.ToLower(v)
	if strings.ContainsAny(v, "{};<>\\\r\n\x00") ||
		strings.Contains(v, "/*") ||
		strings.Contains(v, "*/") ||
		strings.Contains(lower, "url(") ||
		strings.Contains(lower, "expression(") ||
		strings.Contains(lower, "image-set(") ||
		strings.Contains(lower, "image(") ||
		strings.Contains(lower, "cross-fade(") ||
		strings.Contains(lower, "@import") {
		return "", false
	}
	var inSingle, inDouble bool
	parenDepth := 0
	for i := 0; i < len(v); i++ {
		switch v[i] {
		case '\'':
			if !inDouble {
				inSingle = !inSingle
			}
		case '"':
			if !inSingle {
				inDouble = !inDouble
			}
		case '(':
			if !inSingle && !inDouble {
				parenDepth++
			}
		case ')':
			if !inSingle && !inDouble {
				parenDepth--
				if parenDepth < 0 {
					return "", false
				}
			}
		}
	}
	if inSingle || inDouble || parenDepth != 0 {
		return "", false
	}
	return v, true
}

func emitTokenPairs(b *strings.Builder, pairs [][2]string) {
	for _, p := range pairs {
		if v, ok := safeCSSTokenValue(p[1]); ok {
			fmt.Fprintf(b, "%s:%s;", p[0], v)
		}
	}
}

func emitTokenLines(b *strings.Builder, t ThemeTokens) {
	emitTokenPairs(b, [][2]string{
		{"--color-paper", t.Paper},
		{"--surface", t.Surface},
		{"--sidebar", t.Sidebar},
		{"--color-ink", t.Ink},
		{"--color-muted", t.Muted},
		{"--color-line", t.Line},
		{"--border", t.Border},
		{"--color-accent", t.Accent},
		{"--accent-hover", t.AccentHover},
		{"--accent-tint", t.AccentTint},
		{"--on-accent", t.OnAccent},
		{"--focus", t.Focus},
		{"--draft", t.Draft},
		{"--draft-tint", t.DraftTint},
		{"--approved", t.Approved},
		{"--approved-tint", t.ApprovedTint},
		{"--warning", t.Warning},
		{"--warning-tint", t.WarningTint},
		{"--error", t.Error},
		{"--error-tint", t.ErrorTint},
		{"--shadow-sm", t.ShadowSm},
		{"--shadow-md", t.ShadowMd},
		{"--nav-active-bg", t.NavActiveBg},
		{"--nav-active-fg", t.NavActiveFg},
		{"--nav-active-weight", t.NavActiveWeight},
	})
	if _, lineOK := safeCSSTokenValue(t.Line); lineOK {
		if _, borderOK := safeCSSTokenValue(t.Border); !borderOK {
			b.WriteString("--border:var(--color-line);")
		}
		b.WriteString("--line:var(--color-line);")
	}
	if _, ok := safeCSSTokenValue(t.Ink); ok {
		b.WriteString("--ink:var(--color-ink);")
	}
	if _, ok := safeCSSTokenValue(t.Paper); ok {
		b.WriteString("--paper:var(--color-paper);")
	}
}

func emitSharedBrandLines(b *strings.Builder, p BrandPalette) {
	emitTokenPairs(b, [][2]string{
		{"--font-sans", p.FontSans},
		{"--font-mono", p.FontMono},
		{"--radius-sm", p.RadiusSm},
		{"--radius-md", p.RadiusMd},
		{"--radius-lg", p.RadiusLg},
	})
}

// BrandThemeCSS renders :root, :root[data-theme='dark'], and prefers-color-scheme:dark
// CSS variable rules for p without overriding [data-ely-family] or forcing color-scheme.
func BrandThemeCSS(p BrandPalette) template.CSS {
	var b strings.Builder
	var lightBuf, darkBuf strings.Builder
	emitSharedBrandLines(&lightBuf, p)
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
