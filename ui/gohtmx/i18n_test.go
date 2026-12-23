package ui

import (
	"testing"
)

func TestChineseLabelsParityWithKoreanLabels(t *testing.T) {
	ko := KoreanLabels()
	zh := ChineseLabels()
	if len(zh) != len(ko) {
		t.Fatalf("ChineseLabels has %d keys, KoreanLabels has %d keys", len(zh), len(ko))
	}
	for k := range ko {
		if zh[k] == "" {
			t.Errorf("missing or empty Chinese translation for key %q", k)
		}
	}
	for _, loc := range []string{"zh", "zh-CN", "zh_CN"} {
		if got := LocaleLabels(loc); got["close"] != "关闭" {
			t.Errorf("LocaleLabels(%q)[close] = %q, want 关闭", loc, got["close"])
		}
	}
}
