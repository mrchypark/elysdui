package main

import (
	"bufio"
	"flag"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"

	ui "github.com/mrchypark/elysdui/ui/gohtmx"
)

type doctorFinding struct {
	Severity string `json:"severity"` // "error" or "warning"
	Code     string `json:"code"`
	File     string `json:"file,omitempty"`
	Line     int    `json:"line,omitempty"`
	Message  string `json:"message"`
	Fix      string `json:"fix,omitempty"`
}

var (
	reHTMLComment       = regexp.MustCompile(`(?s)<!--.*?-->`)
	reGoTmplComment     = regexp.MustCompile(`(?s)\{\{-?\s*/\*.*?\*/\s*-?\}\}`)
	reOpenTag           = regexp.MustCompile(`(?s)<[a-zA-Z][^>]*>`)
	reLegacyButtonClass = regexp.MustCompile(`class\s*=\s*["'](?:[^"']*\s)?button(?:\s[^"']*)?["']`)
	reDataSlotButton    = regexp.MustCompile(`data-slot\s*=\s*["']button["']`)
	reDangerousHXAttr   = regexp.MustCompile(`(?i)\b(?:data-)?hx-(?:on(?:[:\-a-z0-9]*)|vars|config)\s*=`)
	reDangerousHXScript = regexp.MustCompile(`(?i)\b(?:data-)?hx-[a-z-]+\s*=\s*(?:["']\s*(?:js|javascript)\s*:|(?:js|javascript)\s*:)`)
	reDangerousHXFilter = regexp.MustCompile(`(?i)\b(?:data-)?hx-trigger\s*=\s*(?:["'][^"']*\[[^\]]+\][^"']*["']|[^\s>]*\[[^\]]+\])`)
	reCommClass         = regexp.MustCompile(`\bely-(?:messenger-shell|chat-toolbar|chat-compose-dock|chat-transcript|mention-listbox|mention-popover|mail-list)\b`)
	reDataElyComm       = regexp.MustCompile(`data-ely-family\s*=\s*["']communication["']`)
	reCommAssets        = regexp.MustCompile(`ely-api-communication|ui-advanced-family-assets|ui-advanced-assets`)
	reUIComponentAttr   = regexp.MustCompile(`data-ui-component\s*=|\{\{-?\s*template\s+"(?:app-shell|drawer|combobox|menu|tabs|calendar|data-table|alert-dialog|banner|dialog|popover|toast|toast-stack|clearable-input|password-input|pin-input|tag-input|key-value-input|file-dropzone|hotkey-input|signature-pad|multi-select|selectable-card-group)"`)
	reCoreAssets        = regexp.MustCompile(`ui-component-assets|ely-controls\.js|ely-patterns\.js`)
)

func stripCommentsPreserveLines(src string) string {
	blankPreservingNewlines := func(m string) string {
		var b strings.Builder
		b.Grow(len(m))
		for i := 0; i < len(m); i++ {
			if m[i] == '\n' {
				b.WriteByte('\n')
			} else {
				b.WriteByte(' ')
			}
		}
		return b.String()
	}
	out := reHTMLComment.ReplaceAllStringFunc(src, blankPreservingNewlines)
	out = reGoTmplComment.ReplaceAllStringFunc(out, blankPreservingNewlines)
	return out
}

func lineNumberAt(src string, offset int) int {
	if offset < 0 {
		return 1
	}
	if offset > len(src) {
		offset = len(src)
	}
	return 1 + strings.Count(src[:offset], "\n")
}

func runDoctor(args []string, stdout, stderr io.Writer) int {
	fsFlags := flag.NewFlagSet("doctor", flag.ContinueOnError)
	asJSON := fsFlags.Bool("json", false, "output typed JSON envelope")
	strict := fsFlags.Bool("strict", false, "exit non-zero on warnings as well as errors")
	preset := fsFlags.String("preset", "", "optional built-in theme preset to check contrast (ely or green)")
	themeFile := fsFlags.String("theme-file", "", "optional JSON BrandPalette or ElyTheme file to check contrast")
	if ok, code := parseFlags(fsFlags, args, map[string]bool{"preset": true, "theme-file": true}, stdout, stderr); !ok {
		return code
	}
	if fsFlags.NArg() > 1 {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_TOO_MANY_ARGS", "usage: ely doctor [dir] [--json] [-strict] [-preset ely|green] [-theme-file palette.json]", nil)
	}

	targetDir := "."
	if fsFlags.NArg() == 1 {
		targetDir = fsFlags.Arg(0)
	}
	targetDir = filepath.Clean(targetDir)
	info, err := os.Stat(targetDir)
	if err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_READ_FAILED", err.Error(), nil)
	}
	if !info.IsDir() {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_NOT_DIRECTORY", fmt.Sprintf("%s is not a directory", targetDir), nil)
	}

	findings := make([]doctorFinding, 0)
	filesScanned := 0
	projectHasCommClass := false
	projectHasCommAssets := false
	projectUsesUIComponents := false
	projectHasCoreAssets := false

	skipDirs := map[string]bool{
		".git": true, "node_modules": true, "vendor": true, "dist": true, "build": true, ".next": true, "testdata": true,
	}

	err = filepath.WalkDir(targetDir, func(path string, entry fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if entry.IsDir() {
			if skipDirs[entry.Name()] {
				return filepath.SkipDir
			}
			return nil
		}
		nameLower := strings.ToLower(entry.Name())
		if strings.HasSuffix(nameLower, "_test.go") {
			return nil
		}
		ext := filepath.Ext(nameLower)
		if ext != ".html" && ext != ".tmpl" && ext != ".gohtml" && ext != ".go" {
			return nil
		}
		rel, _ := filepath.Rel(targetDir, path)
		if rel == "" {
			rel = path
		}
		data, readErr := os.ReadFile(path)
		if readErr != nil {
			findings = append(findings, doctorFinding{
				Severity: "warning",
				Code:     "DOCTOR_READ_FAILED",
				File:     rel,
				Message:  fmt.Sprintf("could not read file: %v", readErr),
			})
			return nil
		}
		filesScanned++
		rawText := string(data)

		if reCommAssets.MatchString(rawText) {
			projectHasCommAssets = true
		}
		if reCoreAssets.MatchString(rawText) {
			projectHasCoreAssets = true
		}
		if ext == ".go" {
			return nil
		}

		cleaned := stripCommentsPreserveLines(rawText)
		if reUIComponentAttr.MatchString(cleaned) {
			projectUsesUIComponents = true
		}
		if loc := reCommClass.FindStringIndex(cleaned); loc != nil {
			projectHasCommClass = true
			if !reDataElyComm.MatchString(cleaned) {
				findings = append(findings, doctorFinding{
					Severity: "error",
					Code:     "DOCTOR_MISSING_FAMILY_WRAPPER",
					File:     rel,
					Line:     lineNumberAt(cleaned, loc[0]),
					Message:  "Communication family classes (e.g. .ely-messenger-shell / .ely-chat-*) used without `data-ely-family=\"communication\"` wrapper in this template.",
					Fix:      "Wrap the communication view in `<section data-ely-family=\"communication\">` so family CSS selectors apply.",
				})
			}
		}

		// Multi-line tag check for legacy `.button` + `data-slot="button"`.
		for _, loc := range reOpenTag.FindAllStringIndex(cleaned, -1) {
			tag := cleaned[loc[0]:loc[1]]
			if reLegacyButtonClass.MatchString(tag) && reDataSlotButton.MatchString(tag) {
				findings = append(findings, doctorFinding{
					Severity: "warning",
					Code:     "DOCTOR_LEGACY_BUTTON_CLASS",
					File:     rel,
					Line:     lineNumberAt(cleaned, loc[0]),
					Message:  "Legacy `.button` class combined with `data-slot=\"button\"` can cause unexpected sizing or style overrides.",
					Fix:      "Use pure `{{template \"button\" ...}}` or `data-slot=\"button\"` with `data-variant` / `data-size` and remove the legacy `.button` class.",
				})
			}
		}

		// Line-by-line HTMX security checks.
		scanner := bufio.NewScanner(strings.NewReader(cleaned))
		scanner.Buffer(make([]byte, 0, 64*1024), 1024*1024)
		lineNo := 0
		for scanner.Scan() {
			lineNo++
			line := scanner.Text()
			if reDangerousHXAttr.MatchString(line) || reDangerousHXScript.MatchString(line) || reDangerousHXFilter.MatchString(line) {
				findings = append(findings, doctorFinding{
					Severity: "error",
					Code:     "DOCTOR_UNSAFE_HTMX_ATTR",
					File:     rel,
					Line:     lineNo,
					Message:  "Executable HTMX attribute (hx-on*, hx-vars, hx-config, js:/javascript:, or hx-trigger [...] filter) detected.",
					Fix:      "Use standard hx-get/hx-post/hx-delete with server-rendered swaps or declarative event listeners instead of inline JS attributes.",
				})
			}
		}
		if scanErr := scanner.Err(); scanErr != nil {
			findings = append(findings, doctorFinding{
				Severity: "warning",
				Code:     "DOCTOR_SCAN_TRUNCATED",
				File:     rel,
				Line:     lineNo,
				Message:  fmt.Sprintf("file scan stopped early: %v", scanErr),
			})
		}
		return nil
	})
	if err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_SCAN_FAILED", err.Error(), nil)
	}

	if projectHasCommClass && !projectHasCommAssets {
		findings = append(findings, doctorFinding{
			Severity: "warning",
			Code:     "DOCTOR_MISSING_COMM_ASSETS",
			Message:  "Communication family classes detected, but no `ui-advanced-family-assets` or `ely-api-communication` asset reference was found.",
			Fix:      "Include `{{template \"ui-advanced-family-assets\" \"communication\"}}` in your layout head.",
		})
	}
	if projectUsesUIComponents && !projectHasCoreAssets {
		findings = append(findings, doctorFinding{
			Severity: "warning",
			Code:     "DOCTOR_MISSING_CORE_ASSETS",
			Message:  "Interactive `elysdui` components detected, but no `ui-component-assets` or `ely-controls.js` reference was found.",
			Fix:      "Include `{{template \"ui-component-assets\" .}}` in your base layout so controls and pattern CSS/JS load.",
		})
	}

	presetNames := ui.BrandPresetNames()
	if strings.TrimSpace(*preset) != "" {
		p, ok := ui.BrandPreset(*preset)
		if !ok {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_PRESET",
				fmt.Sprintf("unknown preset %q", *preset),
				suggestNames(*preset, presetNames, len(presetNames)))
		}
		for _, ci := range ui.ValidateBrandPalette(p) {
			findings = append(findings, doctorFinding{
				Severity: "error",
				Code:     "DOCTOR_THEME_CONTRAST",
				Message:  ci.String(),
				Fix:      "Adjust foreground/background hex tokens to satisfy WCAG 2.1 AA contrast.",
			})
		}
	}
	if strings.TrimSpace(*themeFile) != "" {
		raw, err := os.ReadFile(*themeFile)
		if err != nil {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_READ_FAILED", err.Error(), nil)
		}
		p, err := ui.ParseBrandPaletteJSON(raw)
		if err != nil {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_INVALID_PALETTE", err.Error(), nil)
		}
		checked, issues := ui.ValidateBrandPaletteReport(p)
		if checked == 0 {
			findings = append(findings, doctorFinding{
				Severity: "error",
				Code:     "DOCTOR_EMPTY_PALETTE",
				File:     *themeFile,
				Message:  "Theme file contained 0 evaluable foreground/background color pairs.",
				Fix:      "Provide concrete light/dark token colors in BrandPalette or ElyTheme JSON format.",
			})
		}
		for _, ci := range issues {
			findings = append(findings, doctorFinding{
				Severity: "error",
				Code:     "DOCTOR_THEME_CONTRAST",
				File:     *themeFile,
				Message:  ci.String(),
				Fix:      "Adjust foreground/background hex tokens to satisfy WCAG 2.1 AA contrast.",
			})
		}
	}

	errCount, warnCount := 0, 0
	for _, f := range findings {
		if f.Severity == "error" {
			errCount++
		} else {
			warnCount++
		}
	}
	passed := errCount == 0 && (!*strict || warnCount == 0)

	if *asJSON {
		if code := writeEnvelopeJSON(stdout, stderr, "doctor.report", map[string]any{
			"dir":          targetDir,
			"filesScanned": filesScanned,
			"ok":           passed,
			"errors":       errCount,
			"warnings":     warnCount,
			"findings":     findings,
		}); code != 0 {
			return code
		}
		if !passed {
			return 1
		}
		return 0
	}

	fmt.Fprintf(stdout, "ely doctor %s: scanned %d file(s), %d error(s), %d warning(s)\n",
		targetDir, filesScanned, errCount, warnCount)
	for _, f := range findings {
		loc := ""
		if f.File != "" {
			if f.Line > 0 {
				loc = fmt.Sprintf(" %s:%d", f.File, f.Line)
			} else {
				loc = " " + f.File
			}
		}
		fmt.Fprintf(stdout, "[%s] %s%s: %s\n", strings.ToUpper(f.Severity), f.Code, loc, f.Message)
		if f.Fix != "" {
			fmt.Fprintf(stdout, "  fix: %s\n", f.Fix)
		}
	}
	if !passed {
		return 1
	}
	return 0
}
