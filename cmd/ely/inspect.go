package main

import (
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"

	ui "github.com/mrchypark/elysdui/ui/gohtmx"
)

type searchHit struct {
	Name    string `json:"name"`
	Domain  string `json:"domain"`
	Source  string `json:"source"`
	Summary string `json:"summary"`
	Command string `json:"command"`
	score   int
}

func normSearchTerm(s string) string {
	return strings.ToLower(strings.NewReplacer("-", " ", "_", " ").Replace(strings.TrimSpace(s)))
}

func runSearch(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("search", flag.ContinueOnError)
	asJSON := fs.Bool("json", false, "output typed JSON envelope")
	limit := fs.Int("limit", 20, "maximum number of results")
	if ok, code := parseFlags(fs, args, map[string]bool{"limit": true}, stdout, stderr); !ok {
		return code
	}
	if *limit < 0 {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INVALID_OPTION", "-limit must be >= 0", nil)
	}
	query := strings.TrimSpace(strings.Join(fs.Args(), " "))
	if query == "" {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_MISSING_QUERY", "usage: ely search <query> [--json] [--limit N]", nil)
	}
	qLower := strings.ToLower(query)
	qNorm := normSearchTerm(query)

	hits := make([]searchHit, 0)
	scoreMatch := func(name, summary string, extra ...string) int {
		ln := strings.ToLower(name)
		nn := normSearchTerm(name)
		if ln == qLower || nn == qNorm {
			return 100
		}
		if strings.HasPrefix(ln, qLower) || strings.HasPrefix(nn, qNorm) {
			return 80
		}
		if strings.Contains(ln, qLower) || strings.Contains(nn, qNorm) {
			return 65
		}
		ls := strings.ToLower(summary)
		if strings.Contains(ls, qLower) || strings.Contains(normSearchTerm(summary), qNorm) {
			return 50
		}
		for _, e := range extra {
			if strings.Contains(strings.ToLower(e), qLower) || strings.Contains(normSearchTerm(e), qNorm) {
				return 40
			}
		}
		if d := levenshtein(qNorm, nn); d <= 2 {
			return 30 - d*5
		}
		return 0
	}

	specs, err := ui.TemplateSpecs()
	if err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INTERNAL", err.Error(), nil)
	}
	for _, s := range specs {
		sc := scoreMatch(s.Name, s.Summary, s.Category, s.BuilderType, strings.Join(s.Aliases, " "))
		if sc > 0 {
			hits = append(hits, searchHit{
				Name:    s.Name,
				Domain:  "component",
				Source:  s.File,
				Summary: s.Summary,
				Command: fmt.Sprintf("ely component %s", s.Name),
				score:   sc,
			})
		}
	}

	for _, r := range ui.PageRecipes() {
		sc := scoreMatch(r.Name, r.Summary, r.Title, strings.Join(r.Components, " "))
		if sc > 0 {
			hits = append(hits, searchHit{
				Name:    r.Name,
				Domain:  "template",
				Source:  "recipe/" + r.Name,
				Summary: r.Summary,
				Command: fmt.Sprintf("ely template show %s", r.Name),
				score:   sc,
			})
		}
	}

	for _, presetName := range ui.BrandPresetNames() {
		summary := fmt.Sprintf("Built-in %q light/dark BrandPalette preset.", presetName)
		sc := scoreMatch(presetName, summary, "theme", "palette")
		if sc > 0 {
			hits = append(hits, searchHit{
				Name:    presetName,
				Domain:  "theme",
				Source:  "ui/gohtmx/theme.go",
				Summary: summary,
				Command: fmt.Sprintf("ely theme check -preset %s", presetName),
				score:   sc,
			})
		}
	}

	if chapters, err := ui.Catalogue(); err == nil {
		for _, ch := range chapters {
			for _, st := range ch.Stories {
				full := ch.Slug + "/" + st.Name
				sc := scoreMatch(full, ch.Summary, st.Name, ch.Slug, st.Title, strings.Join(st.Components, " "))
				if sc2 := scoreMatch(st.Name, ch.Summary); sc2 > sc {
					sc = sc2
				}
				if sc > 0 {
					hits = append(hits, searchHit{
						Name:    full,
						Domain:  "catalogue",
						Source:  "components.json",
						Summary: st.Title,
						Command: fmt.Sprintf("ely catalog -type %s", full),
						score:   sc - 5,
					})
				}
			}
		}
	}

	sort.Slice(hits, func(i, j int) bool {
		if hits[i].score != hits[j].score {
			return hits[i].score > hits[j].score
		}
		if hits[i].Domain != hits[j].Domain {
			return hits[i].Domain < hits[j].Domain
		}
		return hits[i].Name < hits[j].Name
	})
	total := len(hits)
	if len(hits) > *limit {
		hits = hits[:*limit]
	}

	if *asJSON {
		return writeEnvelopeJSON(stdout, stderr, "search.results", map[string]any{
			"query":   query,
			"total":   total,
			"results": hits,
		})
	}
	if len(hits) == 0 {
		fmt.Fprintf(stdout, "No results for %q\n", query)
		return 0
	}
	fmt.Fprintf(stdout, "Results for %q (%d of %d)\n\n", query, len(hits), total)
	for _, h := range hits {
		fmt.Fprintf(stdout, "name:    %s\ndomain:  %s\nsource:  %s\nsummary: %s\ncommand: %s\n\n",
			h.Name, h.Domain, h.Source, h.Summary, h.Command)
	}
	return 0
}

func runComponent(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("component", flag.ContinueOnError)
	asJSON := fs.Bool("json", false, "output typed JSON envelope")
	listAll := fs.Bool("list", false, "list all first-class gohtmx components")
	detail := fs.String("detail", "compact", "detail level: brief, compact, or full")
	if ok, code := parseFlags(fs, args, map[string]bool{"detail": true}, stdout, stderr); !ok {
		return code
	}
	if *detail != "brief" && *detail != "compact" && *detail != "full" {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INVALID_OPTION", fmt.Sprintf("invalid -detail %q: choose brief, compact, or full", *detail), nil)
	}
	if fs.NArg() > 1 {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_TOO_MANY_ARGS", "usage: ely component [--list | <name>] [--json] [--detail brief|compact|full]", nil)
	}

	specs, err := ui.TemplateSpecs()
	if err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INTERNAL", err.Error(), nil)
	}
	if *listAll || fs.NArg() == 0 {
		if *asJSON {
			items := make([]any, 0, len(specs))
			for _, s := range specs {
				switch *detail {
				case "brief":
					items = append(items, map[string]any{"name": s.Name, "category": s.Category})
				case "compact":
					items = append(items, map[string]any{"name": s.Name, "category": s.Category, "builderType": s.BuilderType, "summary": s.Summary})
				default:
					items = append(items, s)
				}
			}
			return writeEnvelopeJSON(stdout, stderr, "component.list", map[string]any{
				"count":      len(specs),
				"components": items,
			})
		}
		for _, s := range specs {
			if *detail == "brief" {
				fmt.Fprintf(stdout, "%-24s (%s)\n", s.Name, s.Category)
			} else {
				fmt.Fprintf(stdout, "%-24s [%-8s] %-28s %s\n", s.Name, s.Category, s.BuilderType, s.Summary)
			}
		}
		return 0
	}

	name := fs.Arg(0)
	spec, ok, err := ui.LookupTemplateSpec(name)
	if err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INTERNAL", err.Error(), nil)
	}
	if !ok {
		names := make([]string, len(specs))
		for i, s := range specs {
			names[i] = s.Name
		}
		return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_COMPONENT",
			fmt.Sprintf("unknown gohtmx component %q", name),
			suggestNames(name, names, 5))
	}

	var rawSource string
	if *detail == "full" {
		if src, _, err := ui.ExtractTemplateSource(spec.Name); err == nil {
			rawSource = src
		}
	}

	if *asJSON {
		payload := map[string]any{
			"name":        spec.Name,
			"category":    spec.Category,
			"file":        spec.File,
			"summary":     spec.Summary,
			"builderType": spec.BuilderType,
			"assets":      spec.Assets,
			"cssFiles":    spec.CSSFiles,
			"jsFiles":     spec.JSFiles,
			"aliases":     spec.Aliases,
		}
		if *detail != "brief" {
			payload["fields"] = spec.Fields
		}
		if rawSource != "" {
			payload["source"] = rawSource
		}
		return writeEnvelopeJSON(stdout, stderr, "component.detail", payload)
	}

	fmt.Fprintf(stdout, "Component: %s (%s)\n", spec.Name, spec.Category)
	fmt.Fprintf(stdout, "Summary:   %s\n", spec.Summary)
	fmt.Fprintf(stdout, "Template:  %s\n", spec.File)
	if spec.BuilderType != "" {
		fmt.Fprintf(stdout, "Builder:   %s\n", spec.BuilderType)
	}
	fmt.Fprintf(stdout, "Assets:    {{template %q .}}\n", spec.Assets)
	if *detail != "brief" && len(spec.Fields) > 0 {
		fmt.Fprintln(stdout, "\nFields:")
		for _, f := range spec.Fields {
			fmt.Fprintf(stdout, "  %-24s %s\n", f.Name, f.Type)
		}
	}
	if rawSource != "" {
		fmt.Fprintf(stdout, "\nSource:\n%s\n", rawSource)
	} else if *detail == "compact" {
		fmt.Fprintf(stdout, "\nTip: run `ely component %s --detail full` to print verbatim template source.\n", spec.Name)
	}
	return 0
}

func runTemplate(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("template", flag.ContinueOnError)
	asJSON := fs.Bool("json", false, "output typed JSON envelope")
	outPath := fs.String("out", "", "destination file for scaffold")
	force := fs.Bool("force", false, "overwrite destination file if it exists")
	if ok, code := parseFlags(fs, args, map[string]bool{"out": true}, stdout, stderr); !ok {
		return code
	}
	pos := fs.Args()
	sub := "list"
	if len(pos) > 0 {
		sub = pos[0]
	}
	recipes := ui.PageRecipes()
	recipeNames := make([]string, len(recipes))
	for i, r := range recipes {
		recipeNames[i] = r.Name
	}

	switch sub {
	case "list":
		if len(pos) > 1 {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_TOO_MANY_ARGS", "usage: ely template list [--json]", nil)
		}
		if *asJSON {
			type briefRecipe struct {
				Name       string   `json:"name"`
				Title      string   `json:"title"`
				Summary    string   `json:"summary"`
				Components []string `json:"components"`
				Assets     []string `json:"assets"`
			}
			out := make([]briefRecipe, len(recipes))
			for i, r := range recipes {
				out[i] = briefRecipe{r.Name, r.Title, r.Summary, r.Components, r.Assets}
			}
			return writeEnvelopeJSON(stdout, stderr, "template.list", map[string]any{
				"count":     len(out),
				"templates": out,
			})
		}
		for _, r := range recipes {
			fmt.Fprintf(stdout, "%-22s %-34s %s\n", r.Name, r.Title, r.Summary)
		}
		return 0

	case "show":
		if len(pos) != 2 {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_MISSING_ARG", "usage: ely template show <name> [--json]", nil)
		}
		recipe, ok := ui.LookupPageRecipe(pos[1])
		if !ok {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_TEMPLATE",
				fmt.Sprintf("unknown page template %q", pos[1]),
				suggestNames(pos[1], recipeNames, 5))
		}
		if *asJSON {
			return writeEnvelopeJSON(stdout, stderr, "template.detail", recipe)
		}
		fmt.Fprintf(stdout, "# %s — %s\n# Components: %s\n# Assets: %s\n\n%s\n",
			recipe.Name, recipe.Title, strings.Join(recipe.Components, ", "), strings.Join(recipe.Assets, ", "), recipe.Template)
		return 0

	case "scaffold":
		if len(pos) != 2 || strings.TrimSpace(*outPath) == "" {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_MISSING_ARG", "usage: ely template scaffold <name> -out <file> [-force] [--json]", nil)
		}
		recipe, ok := ui.LookupPageRecipe(pos[1])
		if !ok {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_TEMPLATE",
				fmt.Sprintf("unknown page template %q", pos[1]),
				suggestNames(pos[1], recipeNames, 5))
		}
		dest := filepath.Clean(*outPath)
		if !*force {
			if _, err := os.Stat(dest); err == nil {
				return writeCLIError(stdout, stderr, *asJSON, "ERR_FILE_EXISTS",
					fmt.Sprintf("destination %s already exists (use -force to overwrite)", dest), nil)
			}
		}
		if err := os.MkdirAll(filepath.Dir(dest), 0755); err != nil {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_WRITE_FAILED", err.Error(), nil)
		}
		content := fmt.Sprintf("{{/* Generated by `ely template scaffold %s` (assets: %s) */}}\n%s\n",
			recipe.Name, strings.Join(recipe.Assets, ", "), recipe.Template)
		if err := os.WriteFile(dest, []byte(content), 0644); err != nil {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_WRITE_FAILED", err.Error(), nil)
		}
		if *asJSON {
			return writeEnvelopeJSON(stdout, stderr, "template.scaffold", map[string]any{
				"name":   recipe.Name,
				"path":   dest,
				"assets": recipe.Assets,
			})
		}
		fmt.Fprintf(stdout, "Scaffolded %q to %s\n", recipe.Name, dest)
		return 0

	default:
		return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_SUBCOMMAND",
			fmt.Sprintf("unknown template subcommand %q (choose list, show, or scaffold)", sub), nil)
	}
}

var reAliasStub = regexp.MustCompile(`^\{\{define\s+"[^"]+"\}\}\{\{template\s+"([^"]+)"\s+\.\}\}\{\{end\}\}$`)

func runSwizzle(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("swizzle", flag.ContinueOnError)
	asJSON := fs.Bool("json", false, "output typed JSON envelope")
	dir := fs.String("dir", "./ui/overrides", "output directory for extracted template")
	force := fs.Bool("force", false, "overwrite existing override file")
	if ok, code := parseFlags(fs, args, map[string]bool{"dir": true}, stdout, stderr); !ok {
		return code
	}
	if fs.NArg() != 1 {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_MISSING_ARG", "usage: ely swizzle <template-name> [-dir ./ui/overrides] [-force] [--json]", nil)
	}
	name := strings.TrimSpace(fs.Arg(0))
	if name == "" || strings.ContainsAny(name, "/\\") || strings.Contains(name, "..") {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_INVALID_NAME", fmt.Sprintf("invalid template name %q", name), nil)
	}

	source, srcFile, err := ui.ExtractTemplateSource(name)
	if err != nil {
		specs, _ := ui.TemplateSpecs()
		names := make([]string, len(specs))
		for i, s := range specs {
			names[i] = s.Name
		}
		return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_COMPONENT", err.Error(), suggestNames(name, names, 5))
	}

	aliasOf := ""
	if m := reAliasStub.FindStringSubmatch(strings.TrimSpace(source)); len(m) == 2 {
		aliasOf = m[1]
	}

	destDir := filepath.Clean(*dir)
	dest := filepath.Join(destDir, name+".html")
	if !*force {
		if _, err := os.Stat(dest); err == nil {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_FILE_EXISTS",
				fmt.Sprintf("override %s already exists (use -force to overwrite)", dest), nil)
		}
	}
	if err := os.MkdirAll(destDir, 0755); err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_WRITE_FAILED", err.Error(), nil)
	}
	header := fmt.Sprintf("{{/* Swizzled from elysdui/ui/gohtmx/%s (%q). Parse after ui.NewTemplates() to override. */}}\n", srcFile, name)
	if err := os.WriteFile(dest, []byte(header+source+"\n"), 0644); err != nil {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_WRITE_FAILED", err.Error(), nil)
	}

	spec, _, _ := ui.LookupTemplateSpec(name)
	if *asJSON {
		payload := map[string]any{
			"name":     name,
			"source":   srcFile,
			"path":     dest,
			"cssFiles": spec.CSSFiles,
			"jsFiles":  spec.JSFiles,
		}
		if aliasOf != "" {
			payload["aliasOf"] = aliasOf
		}
		return writeEnvelopeJSON(stdout, stderr, "swizzle.result", payload)
	}
	fmt.Fprintf(stdout, "Swizzled template %q from %s -> %s\n", name, srcFile, dest)
	if aliasOf != "" {
		fmt.Fprintf(stdout, "Note: %q is an alias delegating to %q; run `ely swizzle %s` to customize its markup.\n", name, aliasOf, aliasOf)
	}
	if len(spec.CSSFiles) > 0 {
		fmt.Fprintf(stdout, "Related CSS: %s\n", strings.Join(spec.CSSFiles, ", "))
	}
	return 0
}

func runTheme(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("theme", flag.ContinueOnError)
	asJSON := fs.Bool("json", false, "output typed JSON envelope")
	presetName := fs.String("preset", "ely", "built-in preset name (ely or green)")
	filePath := fs.String("file", "", "path to a JSON-encoded ui.BrandPalette or ElyTheme file")
	if ok, code := parseFlags(fs, args, map[string]bool{"preset": true, "file": true}, stdout, stderr); !ok {
		return code
	}
	if fs.NArg() > 1 {
		return writeCLIError(stdout, stderr, *asJSON, "ERR_TOO_MANY_ARGS", "usage: ely theme <check | presets> [-preset ely|green] [-file palette.json] [--json]", nil)
	}
	sub := "check"
	if fs.NArg() > 0 {
		sub = fs.Arg(0)
	}
	presetNames := ui.BrandPresetNames()
	switch sub {
	case "presets":
		presets := make([]map[string]string, 0, len(presetNames))
		for _, pn := range presetNames {
			presets = append(presets, map[string]string{
				"name":    pn,
				"summary": fmt.Sprintf("Built-in %q light/dark BrandPalette preset", pn),
			})
		}
		if *asJSON {
			return writeEnvelopeJSON(stdout, stderr, "theme.presets", map[string]any{"presets": presets})
		}
		for _, p := range presets {
			fmt.Fprintf(stdout, "%-10s %s\n", p["name"], p["summary"])
		}
		return 0

	case "check":
		var palette ui.BrandPalette
		source := "preset:" + *presetName
		if strings.TrimSpace(*filePath) != "" {
			raw, err := os.ReadFile(*filePath)
			if err != nil {
				return writeCLIError(stdout, stderr, *asJSON, "ERR_READ_FAILED", err.Error(), nil)
			}
			parsed, err := ui.ParseBrandPaletteJSON(raw)
			if err != nil {
				return writeCLIError(stdout, stderr, *asJSON, "ERR_INVALID_PALETTE", err.Error(), nil)
			}
			palette = parsed
			source = *filePath
		} else {
			p, ok := ui.BrandPreset(*presetName)
			if !ok {
				return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_PRESET",
					fmt.Sprintf("unknown theme preset %q", *presetName),
					suggestNames(*presetName, presetNames, len(presetNames)))
			}
			palette = p
		}
		checked, issues := ui.ValidateBrandPaletteReport(palette)
		if checked == 0 {
			return writeCLIError(stdout, stderr, *asJSON, "ERR_EMPTY_PALETTE",
				fmt.Sprintf("theme %s had 0 evaluable foreground/background color pairs", source), nil)
		}
		ok := len(issues) == 0
		if *asJSON {
			if code := writeEnvelopeJSON(stdout, stderr, "theme.check", map[string]any{
				"source":       source,
				"name":         palette.Name,
				"pairsChecked": checked,
				"ok":           ok,
				"issues":       issues,
			}); code != 0 {
				return code
			}
			if !ok {
				return 1
			}
			return 0
		}
		if ok {
			fmt.Fprintf(stdout, "PASS theme contrast check (%s): %d pairs checked, 0 WCAG issues\n", source, checked)
			return 0
		}
		fmt.Fprintf(stdout, "FAIL theme contrast check (%s): %d issue(s) across %d pairs\n", source, len(issues), checked)
		for _, issue := range issues {
			fmt.Fprintf(stdout, "  - %s\n", issue.String())
		}
		return 1

	default:
		return writeCLIError(stdout, stderr, *asJSON, "ERR_UNKNOWN_SUBCOMMAND",
			fmt.Sprintf("unknown theme subcommand %q (choose check or presets)", sub), nil)
	}
}
