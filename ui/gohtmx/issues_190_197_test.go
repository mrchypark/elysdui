package ui

import (
	"html/template"
	"strings"
	"testing"
)

func TestIssues190To197TemplatesAndCSS(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatal(err)
	}

	// #190: drawer named size tokens emit data-size without inline style (CSP-safe)
	for _, sz := range []string{"sm", "md", "lg", "xl"} {
		out, err := Capture(tpl, "drawer", DrawerArgs{
			ID:    "d-" + sz,
			Title: "Details",
			Size:  sz,
			Open:  true,
		})
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(out), `data-size="`+sz+`"`) {
			t.Fatalf("drawer missing data-size=%q:\n%s", sz, out)
		}
		if strings.Contains(string(out), `style=`) {
			t.Fatalf("drawer with named Size=%q must not emit inline style:\n%s", sz, out)
		}
	}
	// Legacy CSS length Width still works and overrides preset Size (Width > Size)
	legacyDrawer, err := Capture(tpl, "drawer", DrawerArgs{ID: "d-custom", Size: "lg", Width: "28rem"})
	if err != nil {
		t.Fatal(err)
	}
	asideOpen := strings.SplitN(string(legacyDrawer), ">", 2)[0]
	if !strings.Contains(asideOpen, `style="--ui-drawer-w:28rem"`) || strings.Contains(asideOpen, `data-size=`) {
		t.Fatalf("drawer explicit Width must win over preset Size:\n%s", legacyDrawer)
	}

	// Safe CSS math function Width does not produce ZgotmplZ
	calcDrawer, err := Capture(tpl, "drawer", DrawerArgs{ID: "d-calc", Width: "calc(100vw - 4rem)"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(calcDrawer), `style="--ui-drawer-w:calc(100vw - 4rem)"`) || strings.Contains(string(calcDrawer), "ZgotmplZ") {
		t.Fatalf("drawer calc Width should emit safe CSS without ZgotmplZ:\n%s", calcDrawer)
	}

	// Malformed or invalid Width omits style safely (no ZgotmplZ, no IACVT)
	for _, bad := range []string{"bogus", "28rem;color:red", "url(https://evil.test)", "calc(100vw - ) )"} {
		badDrawer, err := Capture(tpl, "drawer", DrawerArgs{ID: "d-bad", Width: bad})
		if err != nil {
			t.Fatal(err)
		}
		if strings.Contains(string(badDrawer), `style=`) || strings.Contains(string(badDrawer), "ZgotmplZ") {
			t.Fatalf("drawer with invalid Width=%q must omit style safely:\n%s", bad, badDrawer)
		}
	}

	// #195: diff-row Layout and action-bar SummaryBody
	stackedRow, err := Capture(tpl, "diff-row", DiffRowArgs{
		Label:  "Priority",
		Before: "low",
		After:  "high",
		Layout: "stacked",
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(stackedRow), `data-layout="stacked"`) {
		t.Fatalf("diff-row Layout=\"stacked\" should emit data-layout=\"stacked\":\n%s", stackedRow)
	}

	actionBar, err := Capture(tpl, "action-bar", ActionBarArgs{
		SummaryBody: template.HTML(`<input type="text" data-slot="input" placeholder="Note">`),
		Actions:     template.HTML(`<button type="submit">Approve</button>`),
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(actionBar), `<div class="ui-action-bar__summary"><input type="text"`) {
		t.Fatalf("action-bar SummaryBody should render raw HTML inside .ui-action-bar__summary:\n%s", actionBar)
	}

	// #196: button does not use transition-all (prevents theme toggle flash)
	btnHTML, err := Capture(tpl, "button", ButtonArgs{Label: "Toggle", Variant: "outline"})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(btnHTML), "transition-all") {
		t.Fatalf("button template must not emit transition-all:\n%s", btnHTML)
	}
}
