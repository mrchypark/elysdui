package ui

import (
	"bytes"
	"html/template"
	"maps"
	"strings"
)

var koreanLabels = map[string]string{
		"close":               "닫기",
		"palette_move":        "이동",
		"palette_open":        "열기",
		"palette_filter":      "필터",
		"close_inspector":     "인스펙터 닫기",
		"cancel":              "취소",
		"confirm":             "확인",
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
		"map_canvas_hint":     "드래그하여 이동하고 플러스/마이너스 버튼으로 확대/축소합니다.",
		"close_map_popup":     "지도 팝업 닫기",
		"map_controls":        "지도 컨트롤",
		"copy_coordinates":    "좌표 복사",
		"copied":              "복사됨",
		"copy_unavailable":    "복사할 수 없음",
		"select_date":         "날짜 선택",
		"interactive_map":     "대화형 지도",
		"high":                "높음",
		"map_value_legend":    "지도 값 범례",
		"low":                 "낮음",
		"locate_denied":       "현재 위치를 가져올 수 없습니다.",
		"locate_me":           "내 위치 찾기",
		"locate_unsupported":  "이 브라우저에서는 위치 정보를 지원하지 않습니다.",
		"map":                 "지도",
		"no_data":             "데이터 없음",
		"map_overlays":        "지도 오버레이",
		"reset":               "초기화",
		"raster_map_tiles":    "래스터 지도 타일",
		"world_map_alt":       "공개 Natural Earth 데이터 기반 세계 지도",
		"zoom_in":             "확대",
		"zoom_out":            "축소",
		"previous":            "이전",
		"next":                "다음",
		"pagination":          "페이지 탐색",
		"steps":               "진행 단계",
		"completed":           "완료",
		"current":             "현재",
		"pending":             "대기",
		"navigation":          "탐색",
		"exclude":             "제외",
		"before":              "이전 값",
		"after":               "변경 값",
		"breadcrumb":          "탐색 경로",
		"prev_month":          "이전 달",
		"next_month":          "다음 달",
}

var chineseLabels = map[string]string{
	"close":               "关闭",
	"palette_move":        "移动",
	"palette_open":        "打开",
	"palette_filter":      "筛选",
	"close_inspector":     "关闭检查器",
	"cancel":              "取消",
	"confirm":             "确认",
	"required":            "必填",
	"optional":            "可选",
	"no_rows":             "暂无数据",
	"filter_rows":         "筛选行",
	"columns":             "列",
	"visible_columns":     "可见列",
	"density":             "密度",
	"clear":               "清除",
	"clear_value":         "清除值",
	"clear_signature":     "清除签名",
	"zero_strokes":        "0笔",
	"type_signature":      "输入签名",
	"show":                "显示",
	"show_password":       "显示密码",
	"remove":              "移除",
	"remove_pair":         "移除项",
	"add":                 "添加",
	"browse":              "浏览",
	"drop_files_here":     "将文件拖放到此处",
	"drop_file_here":      "将文件拖放到此处",
	"refresh":             "刷新",
	"acknowledge":         "确认",
	"acknowledged":        "已确认",
	"resolved":            "已解决",
	"firing":              "告警中",
	"pause":               "暂停",
	"search":              "搜索",
	"search_rows":         "搜索行",
	"filter":              "筛选",
	"status":              "状态",
	"all_statuses":        "全部状态",
	"export":              "导出",
	"trend":               "趋势",
	"drag_to_dismiss":     "拖动以关闭",
	"drawer":              "抽屉",
	"notifications":       "通知",
	"delete_message":      "删除此消息？",
	"delete_for_me":       "仅对我删除",
	"delete_for_everyone": "对所有人删除",
	"role":                "角色",
	"account":             "账户",
	"joined":              "加入日期",
	"mention":             "提及",
	"map_canvas_hint":     "拖动平移，点击加减按钮缩放。",
	"close_map_popup":     "关闭地图弹窗",
	"map_controls":        "地图控件",
	"copy_coordinates":    "复制坐标",
	"copied":              "已复制",
	"copy_unavailable":    "无法复制",
	"select_date":         "选择日期",
	"interactive_map":     "交互式地图",
	"high":                "高",
	"map_value_legend":    "地图数值图例",
	"low":                 "低",
	"locate_denied":       "无法获取当前位置。",
	"locate_me":           "定位我",
	"locate_unsupported":  "此浏览器不支持定位。",
	"map":                 "地图",
	"no_data":             "无数据",
	"map_overlays":        "地图叠加层",
	"reset":               "重置",
	"raster_map_tiles":    "栅格地图瓦片",
	"world_map_alt":       "基于公开 Natural Earth 数据的世界地图",
	"zoom_in":             "放大",
	"zoom_out":            "缩小",
	"previous":            "上一页",
	"next":                "下一页",
	"pagination":          "分页导航",
	"steps":               "步骤",
	"completed":           "已完成",
	"current":             "当前",
	"pending":             "待处理",
	"navigation":          "导航",
	"exclude":             "排除",
	"before":              "变更前",
	"after":               "变更后",
	"breadcrumb":          "面包屑导航",
	"prev_month":          "上个月",
	"next_month":          "下个月",
}

// KoreanLabels returns a copy of the built-in Korean translation bundle for ui/gohtmx templates.
func KoreanLabels() map[string]string {
	return maps.Clone(koreanLabels)
}

// ChineseLabels returns a copy of the built-in Simplified Chinese translation bundle for ui/gohtmx templates.
func ChineseLabels() map[string]string {
	return maps.Clone(chineseLabels)
}

func localeLabelsRef(locale string) map[string]string {
	norm := strings.ToLower(strings.TrimSpace(locale))
	if norm == "ko" || strings.HasPrefix(norm, "ko-") || strings.HasPrefix(norm, "ko_") {
		return koreanLabels
	}
	if norm == "zh" || strings.HasPrefix(norm, "zh-") || strings.HasPrefix(norm, "zh_") {
		return chineseLabels
	}
	return nil
}

// LocaleLabels returns the built-in translation bundle for locale ("ko" / "ko-*" and "zh" / "zh-*").
func LocaleLabels(locale string) map[string]string {
	return maps.Clone(localeLabelsRef(locale))
}

// NewTemplatesForLocale parses ui/gohtmx templates with a default locale for tr lookups
// when individual template calls omit Locale/I18n/Labels.
func NewTemplatesForLocale(locale string) (*template.Template, error) {
	tpl := template.New("").Funcs(Funcs())
	bundle := localeLabelsRef(locale)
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
					if lookupString(data, "Locale") == "" {
						if v := bundle[key]; v != "" {
							return v
						}
					}
				}
				if m, ok := data.(map[string]string); ok && key != "" && m[key] != "" {
					return m[key]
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
