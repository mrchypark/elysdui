package ui

import (
	"bytes"
	"encoding/json"
	"fmt"
	"math"
	"strconv"
	"strings"
)

// ContrastIssue describes a foreground/background token pair in a BrandPalette
// whose WCAG 2.1 contrast ratio falls below the required threshold.
type ContrastIssue struct {
	Mode       string  `json:"mode"`
	Foreground string  `json:"foreground"`
	Background string  `json:"background"`
	FgColor    string  `json:"fgColor"`
	BgColor    string  `json:"bgColor"`
	Ratio      float64 `json:"ratio"`
	MinRatio   float64 `json:"minRatio"`
	Level      string  `json:"level"`
}

func (c ContrastIssue) String() string {
	return fmt.Sprintf("%s %s (%s) on %s (%s): contrast %.2f:1 < %.1f:1 (%s)",
		c.Mode, c.Foreground, c.FgColor, c.Background, c.BgColor, c.Ratio, c.MinRatio, c.Level)
}

type rgbColor struct {
	r, g, b, a float64
}

func parseChan(tok string) (float64, bool) {
	if strings.HasSuffix(tok, "%") {
		v, err := strconv.ParseFloat(strings.TrimSuffix(tok, "%"), 64)
		if err != nil || math.IsNaN(v) || math.IsInf(v, 0) || v < 0 || v > 100 {
			return 0, false
		}
		return v / 100.0, true
	}
	v, err := strconv.ParseFloat(tok, 64)
	if err != nil || math.IsNaN(v) || math.IsInf(v, 0) || v < 0 || v > 255 {
		return 0, false
	}
	return v / 255.0, true
}

func parseAlpha(tok string) (float64, bool) {
	if strings.HasSuffix(tok, "%") {
		v, err := strconv.ParseFloat(strings.TrimSuffix(tok, "%"), 64)
		if err != nil || math.IsNaN(v) || math.IsInf(v, 0) || v < 0 || v > 100 {
			return 0, false
		}
		return v / 100.0, true
	}
	v, err := strconv.ParseFloat(tok, 64)
	if err != nil || math.IsNaN(v) || math.IsInf(v, 0) || v < 0 || v > 1 {
		return 0, false
	}
	return v, true
}

func parseCSSColor(raw string) (rgbColor, bool) {
	s := strings.TrimSpace(raw)
	if s == "" {
		return rgbColor{}, false
	}
	if strings.HasPrefix(s, "#") {
		hex := s[1:]
		switch len(hex) {
		case 3, 4:
			r, err1 := strconv.ParseUint(strings.Repeat(hex[0:1], 2), 16, 8)
			g, err2 := strconv.ParseUint(strings.Repeat(hex[1:2], 2), 16, 8)
			b, err3 := strconv.ParseUint(strings.Repeat(hex[2:3], 2), 16, 8)
			if err1 != nil || err2 != nil || err3 != nil {
				return rgbColor{}, false
			}
			a := 1.0
			if len(hex) == 4 {
				av, err4 := strconv.ParseUint(strings.Repeat(hex[3:4], 2), 16, 8)
				if err4 != nil {
					return rgbColor{}, false
				}
				a = float64(av) / 255.0
			}
			return rgbColor{float64(r) / 255.0, float64(g) / 255.0, float64(b) / 255.0, a}, true
		case 6, 8:
			r, err1 := strconv.ParseUint(hex[0:2], 16, 8)
			g, err2 := strconv.ParseUint(hex[2:4], 16, 8)
			b, err3 := strconv.ParseUint(hex[4:6], 16, 8)
			if err1 != nil || err2 != nil || err3 != nil {
				return rgbColor{}, false
			}
			a := 1.0
			if len(hex) == 8 {
				av, err4 := strconv.ParseUint(hex[6:8], 16, 8)
				if err4 != nil {
					return rgbColor{}, false
				}
				a = float64(av) / 255.0
			}
			return rgbColor{float64(r) / 255.0, float64(g) / 255.0, float64(b) / 255.0, a}, true
		}
		return rgbColor{}, false
	}
	lower := strings.ToLower(s)
	if (strings.HasPrefix(lower, "rgb(") || strings.HasPrefix(lower, "rgba(")) && strings.HasSuffix(lower, ")") {
		inner := strings.TrimSpace(s[strings.IndexByte(s, '(')+1 : len(s)-1])
		hasComma := strings.Contains(inner, ",")
		hasSlash := strings.Contains(inner, "/")
		if hasComma && hasSlash {
			return rgbColor{}, false
		}
		var chToks []string
		var alphaTok string
		if hasComma {
			parts := strings.Split(inner, ",")
			if len(parts) != 3 && len(parts) != 4 {
				return rgbColor{}, false
			}
			for _, p := range parts[:3] {
				t := strings.TrimSpace(p)
				if t == "" || strings.ContainsAny(t, " \t") {
					return rgbColor{}, false
				}
				chToks = append(chToks, t)
			}
			if len(parts) == 4 {
				alphaTok = strings.TrimSpace(parts[3])
				if alphaTok == "" || strings.ContainsAny(alphaTok, " \t") {
					return rgbColor{}, false
				}
			}
		} else {
			if hasSlash {
				sides := strings.Split(inner, "/")
				if len(sides) != 2 {
					return rgbColor{}, false
				}
				chToks = strings.Fields(sides[0])
				alphaFields := strings.Fields(sides[1])
				if len(chToks) != 3 || len(alphaFields) != 1 {
					return rgbColor{}, false
				}
				alphaTok = alphaFields[0]
			} else {
				chToks = strings.Fields(inner)
				if len(chToks) != 3 {
					return rgbColor{}, false
				}
			}
		}
		r, ok1 := parseChan(chToks[0])
		g, ok2 := parseChan(chToks[1])
		b, ok3 := parseChan(chToks[2])
		if !ok1 || !ok2 || !ok3 {
			return rgbColor{}, false
		}
		a := 1.0
		if alphaTok != "" {
			var ok4 bool
			a, ok4 = parseAlpha(alphaTok)
			if !ok4 {
				return rgbColor{}, false
			}
		}
		return rgbColor{r, g, b, a}, true
	}
	return rgbColor{}, false
}

func compositeOver(fg, bg rgbColor) rgbColor {
	if fg.a >= 1.0 {
		return fg
	}
	inv := 1.0 - fg.a
	return rgbColor{
		r: fg.r*fg.a + bg.r*inv,
		g: fg.g*fg.a + bg.g*inv,
		b: fg.b*fg.a + bg.b*inv,
		a: 1.0,
	}
}

func linearizeChannel(c float64) float64 {
	if c <= 0.04045 {
		return c / 12.92
	}
	return math.Pow((c+0.055)/1.055, 2.4)
}

func relativeLuminance(c rgbColor) float64 {
	return 0.2126*linearizeChannel(c.r) + 0.7152*linearizeChannel(c.g) + 0.0722*linearizeChannel(c.b)
}

func rawContrastColors(fgc, bgc rgbColor) (float64, bool) {
	if bgc.a < 1.0 {
		return 0, false
	}
	if fgc.a < 1.0 {
		fgc = compositeOver(fgc, bgc)
	}
	l1 := relativeLuminance(fgc)
	l2 := relativeLuminance(bgc)
	if l1 < l2 {
		l1, l2 = l2, l1
	}
	ratio := (l1 + 0.05) / (l2 + 0.05)
	if math.IsNaN(ratio) || math.IsInf(ratio, 0) {
		return 0, false
	}
	return ratio, true
}

func rawContrastRatio(fg, bg string) (float64, bool) {
	fgc, ok1 := parseCSSColor(fg)
	bgc, ok2 := parseCSSColor(bg)
	if !ok1 || !ok2 {
		return 0, false
	}
	return rawContrastColors(fgc, bgc)
}

// ContrastRatio calculates the WCAG 2.1 contrast ratio between two concrete CSS
// colors (#RGB, #RRGGBB, #RRGGBBAA, rgb(...), rgba(...)), truncated conservatively
// to 2 decimal places so failing ratios never round up across WCAG thresholds.
func ContrastRatio(fg, bg string) (float64, bool) {
	ratio, ok := rawContrastRatio(fg, bg)
	if !ok {
		return 0, false
	}
	return math.Floor(ratio*100) / 100, true
}

type contrastPair struct {
	fgName, fgVal string
	bgName, bgVal string
	minRatio      float64
	level         string
}

func checkThemeTokensContrast(mode string, t ThemeTokens) (int, []ContrastIssue) {
	borderName, borderVal := "Border", t.Border
	if strings.TrimSpace(borderVal) == "" && strings.TrimSpace(t.Line) != "" {
		borderName, borderVal = "Border(fallback:Line)", t.Line
	}

	// Base surface used to composite semi-transparent tints (e.g. rgba AccentTint).
	baseBg, hasBaseBg := parseCSSColor(t.Paper)
	if !hasBaseBg || baseBg.a < 1.0 {
		baseBg, hasBaseBg = parseCSSColor(t.Surface)
	}

	pairs := []contrastPair{
		{"Ink", t.Ink, "Paper", t.Paper, 4.5, "AA"},
		{"Ink", t.Ink, "Surface", t.Surface, 4.5, "AA"},
		{"Ink", t.Ink, "Sidebar", t.Sidebar, 4.5, "AA"},
		{"Muted", t.Muted, "Paper", t.Paper, 4.5, "AA"},
		{"Muted", t.Muted, "Surface", t.Surface, 4.5, "AA"},
		{"Muted", t.Muted, "Sidebar", t.Sidebar, 4.5, "AA"},
		{"OnAccent", t.OnAccent, "Accent", t.Accent, 4.5, "AA"},
		{"OnAccent", t.OnAccent, "AccentHover", t.AccentHover, 4.5, "AA"},
		{"OnAccent", t.OnAccent, "Error", t.Error, 4.5, "AA"},
		{"Ink", t.Ink, "AccentTint", t.AccentTint, 4.5, "AA"},
		{"NavActiveFg", t.NavActiveFg, "NavActiveBg", t.NavActiveBg, 4.5, "AA"},
		{"Draft", t.Draft, "DraftTint", t.DraftTint, 4.5, "AA"},
		{"Approved", t.Approved, "ApprovedTint", t.ApprovedTint, 4.5, "AA"},
		{"Warning", t.Warning, "WarningTint", t.WarningTint, 4.5, "AA"},
		{"Error", t.Error, "ErrorTint", t.ErrorTint, 4.5, "AA"},
		{"Focus", t.Focus, "Surface", t.Surface, 3.0, "AA-large"},
		{"Focus", t.Focus, "Paper", t.Paper, 3.0, "AA-large"},
		{borderName, borderVal, "Surface", t.Surface, 3.0, "AA-large"},
	}
	checked := 0
	issues := make([]ContrastIssue, 0)
	for _, pair := range pairs {
		if strings.TrimSpace(pair.fgVal) == "" || strings.TrimSpace(pair.bgVal) == "" {
			continue
		}
		fgc, ok1 := parseCSSColor(pair.fgVal)
		bgc, ok2 := parseCSSColor(pair.bgVal)
		if !ok1 || !ok2 {
			continue
		}
		if bgc.a < 1.0 {
			if !hasBaseBg || baseBg.a < 1.0 {
				continue
			}
			bgc = compositeOver(bgc, baseBg)
		}
		ratio, ok := rawContrastColors(fgc, bgc)
		if !ok {
			continue
		}
		checked++
		if ratio < pair.minRatio {
			issues = append(issues, ContrastIssue{
				Mode:       mode,
				Foreground: pair.fgName,
				Background: pair.bgName,
				FgColor:    pair.fgVal,
				BgColor:    pair.bgVal,
				Ratio:      math.Floor(ratio*100) / 100,
				MinRatio:   pair.minRatio,
				Level:      pair.level,
			})
		}
	}
	return checked, issues
}

// ValidateBrandPaletteReport checks light and dark ThemeTokens in p against WCAG 2.1
// AA text (4.5:1) and non-text UI (3.0:1) contrast thresholds, returning both the
// number of evaluated token pairs and any contrast failures.
func ValidateBrandPaletteReport(p BrandPalette) (int, []ContrastIssue) {
	c1, i1 := checkThemeTokensContrast("light", p.Light)
	c2, i2 := checkThemeTokensContrast("dark", p.Dark)
	issues := make([]ContrastIssue, 0, len(i1)+len(i2))
	issues = append(issues, i1...)
	issues = append(issues, i2...)
	return c1 + c2, issues
}

// ValidateBrandPalette checks light and dark ThemeTokens in p against WCAG 2.1
// AA text (4.5:1) and non-text UI (3.0:1) contrast thresholds.
func ValidateBrandPalette(p BrandPalette) []ContrastIssue {
	_, issues := ValidateBrandPaletteReport(p)
	return issues
}

// ParseBrandPaletteJSON parses either a Go ui.BrandPalette JSON document or an
// ElyTheme (theme.js) kebab-case JSON export, rejecting unknown keys and
// malformed concrete color values.
func ParseBrandPaletteJSON(raw []byte) (BrandPalette, error) {
	var top map[string]json.RawMessage
	if err := json.Unmarshal(raw, &top); err != nil {
		return BrandPalette{}, err
	}
	if len(top) == 0 {
		return BrandPalette{}, fmt.Errorf("empty palette JSON object")
	}

	var p BrandPalette
	parseMode := func(modeName string, data json.RawMessage) (ThemeTokens, error) {
		var m map[string]string
		dec := json.NewDecoder(bytes.NewReader(data))
		if err := dec.Decode(&m); err != nil {
			return ThemeTokens{}, fmt.Errorf("%s: %w", modeName, err)
		}
		var t ThemeTokens
		for k, v := range m {
			norm := strings.ToLower(strings.NewReplacer("-", "", "_", "").Replace(strings.TrimSpace(k)))
			var dst *string
			isColor := true
			switch norm {
			case "paper", "colorpaper":
				dst = &t.Paper
			case "surface", "colorsurface":
				dst = &t.Surface
			case "sidebar":
				dst = &t.Sidebar
			case "ink", "colorink":
				dst = &t.Ink
			case "muted", "colormuted":
				dst = &t.Muted
			case "line", "colorline":
				dst = &t.Line
			case "border":
				dst = &t.Border
			case "accent", "coloraccent":
				dst = &t.Accent
			case "accenthover":
				dst = &t.AccentHover
			case "accenttint":
				dst = &t.AccentTint
			case "onaccent":
				dst = &t.OnAccent
			case "focus":
				dst = &t.Focus
			case "draft":
				dst = &t.Draft
			case "drafttint":
				dst = &t.DraftTint
			case "approved":
				dst = &t.Approved
			case "approvedtint":
				dst = &t.ApprovedTint
			case "warning":
				dst = &t.Warning
			case "warningtint":
				dst = &t.WarningTint
			case "error":
				dst = &t.Error
			case "errortint":
				dst = &t.ErrorTint
			case "shadowsm":
				dst = &t.ShadowSm
				isColor = false
			case "shadowmd":
				dst = &t.ShadowMd
				isColor = false
			case "navactivebg":
				dst = &t.NavActiveBg
			case "navactivefg":
				dst = &t.NavActiveFg
			case "navactiveweight":
				dst = &t.NavActiveWeight
				isColor = false
			default:
				return ThemeTokens{}, fmt.Errorf("%s: unknown token key %q", modeName, k)
			}
			trimmed := strings.TrimSpace(v)
			if isColor && trimmed != "" && !strings.HasPrefix(strings.ToLower(trimmed), "var(") {
				if _, ok := parseCSSColor(trimmed); !ok {
					return ThemeTokens{}, fmt.Errorf("%s.%s: invalid CSS color %q", modeName, k, v)
				}
			}
			*dst = trimmed
		}
		return t, nil
	}

	for k, val := range top {
		norm := strings.ToLower(strings.NewReplacer("-", "", "_", "").Replace(strings.TrimSpace(k)))
		switch norm {
		case "id":
			// Accepted from ElyTheme JSON exports.
			var id string
			if err := json.Unmarshal(val, &id); err != nil {
				return BrandPalette{}, fmt.Errorf("id: %w", err)
			}
			if p.Name == "" {
				p.Name = id
			}
		case "name":
			if err := json.Unmarshal(val, &p.Name); err != nil {
				return BrandPalette{}, fmt.Errorf("name: %w", err)
			}
		case "fontsans":
			if err := json.Unmarshal(val, &p.FontSans); err != nil {
				return BrandPalette{}, fmt.Errorf("fontSans: %w", err)
			}
		case "fontmono":
			if err := json.Unmarshal(val, &p.FontMono); err != nil {
				return BrandPalette{}, fmt.Errorf("fontMono: %w", err)
			}
		case "font":
			// ElyTheme allows string or {sans, mono}.
			var fs string
			if err := json.Unmarshal(val, &fs); err == nil {
				p.FontSans = fs
			} else {
				var fo struct {
					Sans string `json:"sans"`
					Mono string `json:"mono"`
				}
				if err := json.Unmarshal(val, &fo); err != nil {
					return BrandPalette{}, fmt.Errorf("font: %w", err)
				}
				p.FontSans, p.FontMono = fo.Sans, fo.Mono
			}
		case "radius":
			if err := json.Unmarshal(val, &p.RadiusMd); err != nil {
				return BrandPalette{}, fmt.Errorf("radius: %w", err)
			}
		case "radiussm":
			if err := json.Unmarshal(val, &p.RadiusSm); err != nil {
				return BrandPalette{}, fmt.Errorf("radiusSm: %w", err)
			}
		case "radiusmd":
			if err := json.Unmarshal(val, &p.RadiusMd); err != nil {
				return BrandPalette{}, fmt.Errorf("radiusMd: %w", err)
			}
		case "radiuslg":
			if err := json.Unmarshal(val, &p.RadiusLg); err != nil {
				return BrandPalette{}, fmt.Errorf("radiusLg: %w", err)
			}
		case "light":
			t, err := parseMode("light", val)
			if err != nil {
				return BrandPalette{}, err
			}
			p.Light = t
		case "dark":
			t, err := parseMode("dark", val)
			if err != nil {
				return BrandPalette{}, err
			}
			p.Dark = t
		default:
			return BrandPalette{}, fmt.Errorf("unknown palette field %q", k)
		}
	}
	return p, nil
}
