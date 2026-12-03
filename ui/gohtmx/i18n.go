package ui

import (
	"bytes"
	"html/template"
	"strings"
)

// KoreanLabels returns the built-in Korean translation bundle for ui/gohtmx templates.
func KoreanLabels() map[string]string {
	return map[string]string{
		"close":               "닫기",
		"close_inspector":     "인스펙터 닫기",
		"cancel":              "취소",
		"required":            "필수",
		"optional":            "선택",
		"no_rows":             "데이터가 없습니다",
		"filter_rows":         "행 필터",
		"columns":             "열",
		"visible_columns":     "표시할 열",
		"density":             "밀도",
		"clear":               "지우기",
		"clear_value":         "값 지우기",
		"clear_signature":     "서명 지우기",
		"zero_strokes":        "0획",
		"type_signature":      "서명 입력",
		"show":                "표시",
		"show_password":       "비밀번호 표시",
		"remove":              "삭제",
		"remove_pair":         "항목 삭제",
		"add":                 "추가",
		"browse":              "찾아보기",
		"drop_files_here":     "파일을 여기에 놓으세요",
		"drop_file_here":      "파일을 여기에 놓으세요",
		"refresh":             "새로고침",
		"acknowledge":         "확인",
		"acknowledged":        "확인됨",
		"resolved":            "해결됨",
		"firing":              "발생 중",
		"pause":               "일시정지",
		"search":              "검색",
		"search_rows":         "행 검색",
		"filter":              "필터",
		"status":              "상태",
		"all_statuses":        "모든 상태",
		"export":              "내보내기",
		"trend":               "추세",
		"drag_to_dismiss":     "드래그하여 닫기",
		"drawer":              "서랍",
		"notifications":       "알림",
		"delete_message":      "메시지를 삭제할까요?",
		"delete_for_me":       "나에게서만 삭제",
		"delete_for_everyone": "모두에게서 삭제",
		"role":                "역할",
		"account":             "계정",
		"joined":              "가입일",
		"mention":             "멘션",
	}
}

// LocaleLabels returns the built-in translation bundle for locale (currently "ko" / "ko-*").
func LocaleLabels(locale string) map[string]string {
	norm := strings.ToLower(strings.TrimSpace(locale))
	if norm == "ko" || strings.HasPrefix(norm, "ko-") || strings.HasPrefix(norm, "ko_") {
		return KoreanLabels()
	}
	return nil
}

// NewTemplatesForLocale parses ui/gohtmx templates with a default locale for tr lookups
// when individual template calls omit Locale/I18n/Labels.
func NewTemplatesForLocale(locale string) (*template.Template, error) {
	tpl := template.New("").Funcs(Funcs())
	bundle := LocaleLabels(locale)
	if len(bundle) > 0 {
		tpl.Funcs(template.FuncMap{
			"tr": func(data any, prop, key, fallback string) string {
				if prop != "" {
					if v := lookupString(data, prop); v != "" {
						return v
					}
				}
				if key != "" {
					if v := lookupTranslatedKey(data, key); v != "" {
						return v
					}
					if v := bundle[key]; v != "" {
						return v
					}
				}
				return fallback
			},
		})
	}
	tpl.Funcs(template.FuncMap{"component": func(value any) (template.HTML, error) {
		c, err := componentFrom(value)
		if err != nil {
			return "", err
		}
		var output bytes.Buffer
		if err := RenderComponent(tpl, &output, c); err != nil {
			return "", err
		}
		return template.HTML(output.String()), nil
	}})
	return tpl.ParseFS(Files, "templates/*.html")
}

// Capture executes a named template and returns its rendered markup as template.HTML
// for composable nesting in Go builders.
func Capture(tpl *template.Template, name string, data any) (template.HTML, error) {
	var buf bytes.Buffer
	if err := tpl.ExecuteTemplate(&buf, name, data); err != nil {
		return "", err
	}
	return template.HTML(buf.String()), nil
}
