package ui

import (
	"fmt"
	"html/template"
	"reflect"
	"sort"
	"strings"
)

var allowedContainerTags = map[string]bool{
	"a":       true,
	"article": true,
	"aside":   true,
	"button":  true,
	"div":     true,
	"dl":      true,
	"footer":  true,
	"header":  true,
	"li":      true,
	"main":    true,
	"nav":     true,
	"ol":      true,
	"p":       true,
	"section": true,
	"span":    true,
	"ul":      true,
}

func lookupField(data any, name string) (any, bool) {
	if data == nil {
		return nil, false
	}
	switch m := data.(type) {
	case map[string]any:
		v, ok := m[name]
		return v, ok
	case map[string]string:
		v, ok := m[name]
		return v, ok
	}
	rv := reflect.ValueOf(data)
	for rv.Kind() == reflect.Pointer {
		if rv.IsNil() {
			return nil, false
		}
		rv = rv.Elem()
	}
	if rv.Kind() != reflect.Struct {
		return nil, false
	}
	f := rv.FieldByName(name)
	if !f.IsValid() || !f.CanInterface() {
		return nil, false
	}
	return f.Interface(), true
}

func lookupString(data any, name string) string {
	v, ok := lookupField(data, name)
	if !ok || v == nil {
		return ""
	}
	if s, ok := v.(string); ok {
		return s
	}
	return fmt.Sprint(v)
}

func lookupBool(data any, name string) bool {
	v, ok := lookupField(data, name)
	if !ok || v == nil {
		return false
	}
	if b, ok := v.(bool); ok {
		return b
	}
	return false
}

// buildAttrs renders common safe HTML attributes (id, class, title, hidden, role,
// tabindex, and validated Attrs) for a template root element.
func buildAttrs(data any, baseClasses ...string) (template.HTMLAttr, error) {
	var parts []string

	if id := lookupString(data, "ID"); id != "" {
		parts = append(parts, `id="`+template.HTMLEscapeString(id)+`"`)
	}

	var classes []string
	for _, bc := range baseClasses {
		if bc = strings.TrimSpace(bc); bc != "" {
			classes = append(classes, bc)
		}
	}
	if extra := strings.TrimSpace(lookupString(data, "Class")); extra != "" {
		classes = append(classes, extra)
	}
	if len(classes) > 0 {
		parts = append(parts, `class="`+template.HTMLEscapeString(strings.Join(classes, " "))+`"`)
	}

	if title := lookupString(data, "TitleAttr"); title != "" {
		parts = append(parts, `title="`+template.HTMLEscapeString(title)+`"`)
	} else if title := lookupString(data, "Tooltip"); title != "" {
		parts = append(parts, `title="`+template.HTMLEscapeString(title)+`"`)
	}
	if lookupBool(data, "Hidden") {
		parts = append(parts, "hidden")
	}

	rawAttrs, _ := lookupField(data, "Attrs")
	switch am := rawAttrs.(type) {
	case map[string]string:
		keys := make([]string, 0, len(am))
		for k := range am {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			name, err := attrName(k)
			if err != nil {
				return "", err
			}
			val, err := attrValue(k, am[k])
			if err != nil {
				return "", err
			}
			parts = append(parts, string(name)+`="`+template.HTMLEscapeString(val)+`"`)
		}
	case map[string]any:
		keys := make([]string, 0, len(am))
		for k := range am {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			name, err := attrName(k)
			if err != nil {
				return "", err
			}
			val, err := attrValue(k, am[k])
			if err != nil {
				return "", err
			}
			parts = append(parts, string(name)+`="`+template.HTMLEscapeString(val)+`"`)
		}
	}

	return template.HTMLAttr(strings.Join(parts, " ")), nil
}

// renderSlot returns the first non-empty field among keys as template.HTML,
// preserving template.HTML values and auto-escaping plain strings.
func renderSlot(data any, keys ...string) template.HTML {
	for _, key := range keys {
		v, ok := lookupField(data, key)
		if !ok || v == nil {
			continue
		}
		switch val := v.(type) {
		case template.HTML:
			if val != "" {
				return val
			}
		case string:
			if val != "" {
				return template.HTML(template.HTMLEscapeString(val))
			}
		default:
			if s := fmt.Sprint(val); s != "" && s != "<nil>" {
				return template.HTML(template.HTMLEscapeString(s))
			}
		}
	}
	return ""
}

func resolveContainerTag(tag, fallback string) string {
	t := strings.ToLower(strings.TrimSpace(tag))
	if allowedContainerTags[t] {
		return t
	}
	f := strings.ToLower(strings.TrimSpace(fallback))
	if allowedContainerTags[f] {
		return f
	}
	return "div"
}

func openContainerTag(tag, fallback string, attr ...template.HTMLAttr) template.HTML {
	resolved := resolveContainerTag(tag, fallback)
	var b strings.Builder
	b.WriteByte('<')
	b.WriteString(resolved)
	for _, a := range attr {
		if s := strings.TrimSpace(string(a)); s != "" {
			b.WriteByte(' ')
			b.WriteString(s)
		}
	}
	b.WriteByte('>')
	return template.HTML(b.String())
}

func closeContainerTag(tag, fallback string) template.HTML {
	return template.HTML("</" + resolveContainerTag(tag, fallback) + ">")
}

var allowedHeadingTags = map[string]bool{
	"h1": true, "h2": true, "h3": true, "h4": true, "h5": true, "h6": true,
	"p": true, "div": true, "span": true, "strong": true,
}

func resolveHeadingTag(data any, fallback string) string {
	tag := strings.ToLower(strings.TrimSpace(lookupString(data, "TitleTag")))
	if tag == "" {
		if v, ok := lookupField(data, "HeadingLevel"); ok && v != nil {
			switch lvl := v.(type) {
			case int:
				if lvl >= 1 && lvl <= 6 {
					tag = fmt.Sprintf("h%d", lvl)
				}
			case string:
				lvl = strings.TrimSpace(lvl)
				if len(lvl) == 1 && lvl[0] >= '1' && lvl[0] <= '6' {
					tag = "h" + lvl
				} else {
					tag = strings.ToLower(lvl)
				}
			}
		}
	}
	if allowedHeadingTags[tag] {
		return tag
	}
	if allowedHeadingTags[fallback] {
		return fallback
	}
	return "h3"
}

func openHeadingTag(data any, fallback string) template.HTML {
	return template.HTML("<" + resolveHeadingTag(data, fallback) + ">")
}

func closeHeadingTag(data any, fallback string) template.HTML {
	return template.HTML("</" + resolveHeadingTag(data, fallback) + ">")
}
