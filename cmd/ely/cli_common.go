package main

import (
	"bytes"
	"flag"
	"fmt"
	"io"
	"sort"
	"strings"
)

const cliAPIVersion = 1

type cliEnvelope struct {
	APIVersion int    `json:"apiVersion"`
	Type       string `json:"type"`
	Data       any    `json:"data"`
}

type cliSuggestion struct {
	Name   string `json:"name"`
	Reason string `json:"reason"`
}

type cliErrorEnvelope struct {
	APIVersion  int             `json:"apiVersion"`
	Error       string          `json:"error"`
	Code        string          `json:"code"`
	Suggestions []cliSuggestion `json:"suggestions,omitempty"`
}

func writeEnvelopeJSON(stdout, stderr io.Writer, typ string, data any) int {
	return writeToolJSON(stdout, stderr, cliEnvelope{
		APIVersion: cliAPIVersion,
		Type:       typ,
		Data:       data,
	})
}

func writeCLIError(stdout, stderr io.Writer, asJSON bool, code, msg string, suggestions []cliSuggestion) int {
	if asJSON {
		_ = writeToolJSON(stdout, stderr, cliErrorEnvelope{
			APIVersion:  cliAPIVersion,
			Error:       msg,
			Code:        code,
			Suggestions: suggestions,
		})
		return 1
	}
	fmt.Fprintf(stderr, "error [%s]: %s\n", code, msg)
	for _, s := range suggestions {
		fmt.Fprintf(stderr, "  did you mean %q? (%s)\n", s.Name, s.Reason)
	}
	return 1
}

func rawWantsJSON(args []string) bool {
	for _, a := range args {
		if a == "--" {
			break
		}
		if a == "--json" || a == "-json" || a == "--json=true" || a == "-json=true" {
			return true
		}
	}
	return false
}

// parseFlags reorders flags before positional args (preserving "--") and emits
// a structured JSON error envelope if parsing fails when --json is present.
func parseFlags(fs *flag.FlagSet, args []string, valueFlags map[string]bool, stdout, stderr io.Writer) (bool, int) {
	wantsJSON := rawWantsJSON(args)
	var errBuf bytes.Buffer
	if wantsJSON {
		fs.SetOutput(&errBuf)
	} else {
		fs.SetOutput(stderr)
	}
	if err := fs.Parse(reorderFlags(args, valueFlags)); err != nil {
		if err == flag.ErrHelp {
			return false, 0
		}
		if wantsJSON {
			msg := strings.TrimSpace(err.Error())
			_ = writeCLIError(stdout, stderr, true, "ERR_INVALID_OPTION", msg, nil)
			return false, 2
		}
		return false, 2
	}
	return true, 0
}

// reorderFlags moves flags before positional arguments so callers can pass
// flags either before or after positional args (e.g., `ely component table --json`),
// while preserving the "--" terminator so arguments like `ely search -- -foo` work.
func reorderFlags(args []string, valueFlags map[string]bool) []string {
	var flagsOut, posOut, afterDashDash []string
	seenDashDash := false
	for i := 0; i < len(args); i++ {
		arg := args[i]
		if arg == "--" {
			seenDashDash = true
			afterDashDash = append(afterDashDash, args[i+1:]...)
			break
		}
		if strings.HasPrefix(arg, "-") && arg != "-" {
			flagsOut = append(flagsOut, arg)
			if !strings.Contains(arg, "=") {
				name := strings.TrimLeft(arg, "-")
				if valueFlags[name] && i+1 < len(args) {
					i++
					flagsOut = append(flagsOut, args[i])
				}
			}
			continue
		}
		posOut = append(posOut, arg)
	}
	out := append(flagsOut, posOut...)
	if seenDashDash {
		if len(posOut) == 0 {
			out = append(out, "--")
		}
		out = append(out, afterDashDash...)
	}
	return out
}

func levenshtein(a, b string) int {
	ra := []rune(strings.ToLower(a))
	rb := []rune(strings.ToLower(b))
	if len(ra) == 0 {
		return len(rb)
	}
	if len(rb) == 0 {
		return len(ra)
	}
	prev := make([]int, len(rb)+1)
	curr := make([]int, len(rb)+1)
	for j := range prev {
		prev[j] = j
	}
	for i := 1; i <= len(ra); i++ {
		curr[0] = i
		for j := 1; j <= len(rb); j++ {
			cost := 1
			if ra[i-1] == rb[j-1] {
				cost = 0
			}
			del := prev[j] + 1
			ins := curr[j-1] + 1
			sub := prev[j-1] + cost
			m := del
			if ins < m {
				m = ins
			}
			if sub < m {
				m = sub
			}
			curr[j] = m
		}
		prev, curr = curr, prev
	}
	return prev[len(rb)]
}

func suggestNames(query string, candidates []string, max int) []cliSuggestion {
	q := strings.ToLower(strings.TrimSpace(query))
	if q == "" {
		return nil
	}
	type scored struct {
		name   string
		dist   int
		reason string
	}
	var hits []scored
	for _, c := range candidates {
		lc := strings.ToLower(c)
		if strings.Contains(lc, q) || strings.Contains(q, lc) {
			hits = append(hits, scored{name: c, dist: 0, reason: "partial match"})
			continue
		}
		d := levenshtein(q, lc)
		threshold := 2
		if len(q) >= 7 {
			threshold = 3
		}
		if d <= threshold {
			hits = append(hits, scored{name: c, dist: d, reason: fmt.Sprintf("similar name (distance %d)", d)})
		}
	}
	sort.Slice(hits, func(i, j int) bool {
		if hits[i].dist != hits[j].dist {
			return hits[i].dist < hits[j].dist
		}
		return hits[i].name < hits[j].name
	})
	if len(hits) > max {
		hits = hits[:max]
	}
	out := make([]cliSuggestion, len(hits))
	for i, h := range hits {
		out[i] = cliSuggestion{Name: h.name, Reason: h.reason}
	}
	return out
}
