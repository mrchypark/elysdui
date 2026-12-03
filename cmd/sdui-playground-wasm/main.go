//go:build js && wasm

// The browser worker loads this renderer and calls the synchronous string-only
// bridge. No network requests, DOM access, or server listener are used by Go.
package main

import (
	"encoding/json"
	"fmt"
	"path"
	"regexp"
	"strings"
	"sync/atomic"
	"syscall/js"

	"github.com/mrchypark/elysdui/internal/playground"
)

const maxWASMBridgeBytes = 4 << 20

var validStylesheetName = regexp.MustCompile(`^assets/[A-Za-z0-9._/-]+\.css$`)

func main() {
	var renderer atomic.Pointer[playground.BrowserRenderer]
	init := js.FuncOf(func(this js.Value, args []js.Value) (out any) {
		defer func() {
			if r := recover(); r != nil {
				out = errorJSON(fmt.Errorf("renderer init panic: %v", r))
			}
		}()
		if len(args) != 1 || args[0].Type() != js.TypeString {
			return `{"error":"stylesheet JSON string required"}`
		}
		raw := args[0].String()
		if len(raw) > maxWASMBridgeBytes {
			return errorJSON(fmt.Errorf("stylesheet bundle exceeds limit"))
		}
		var assets map[string]string
		if err := json.Unmarshal([]byte(raw), &assets); err != nil {
			return errorJSON(err)
		}
		for name, css := range assets {
			if !validStylesheetName.MatchString(name) || path.Clean(name) != name || strings.Contains(name, "..") || strings.Contains(strings.ToLower(css), "</style") {
				return errorJSON(fmt.Errorf("invalid trusted stylesheet %q", name))
			}
		}
		next, err := playground.NewBrowserRenderer(func(name string) ([]byte, error) {
			css, ok := assets[name]
			if !ok {
				return nil, fmt.Errorf("stylesheet %q not loaded", name)
			}
			return []byte(css), nil
		})
		if err != nil {
			return errorJSON(err)
		}
		renderer.Store(next)
		return `{"ok":true}`
	})
	request := js.FuncOf(func(this js.Value, args []js.Value) (out any) {
		defer func() {
			if r := recover(); r != nil {
				b, _ := json.Marshal(struct {
					Status int    `json:"status"`
					Body   string `json:"body"`
				}{500, errorJSON(fmt.Errorf("renderer panic: %v", r))})
				out = string(b)
			}
		}()
		current := renderer.Load()
		if current == nil {
			return `{"status":503,"body":"{\"error\":\"Renderer is not initialized\"}"}`
		}
		if len(args) != 3 || args[0].Type() != js.TypeString || args[1].Type() != js.TypeString || args[2].Type() != js.TypeString {
			return `{"status":400,"body":"{\"error\":\"String request arguments required\"}"}`
		}
		body := args[2].String()
		if len(body) > maxWASMBridgeBytes {
			return `{"status":413,"body":"{\"error\":\"Request exceeds limit\"}"}`
		}
		return current.Request(args[0].String(), args[1].String(), body)
	})
	js.Global().Set("elyPlaygroundInit", init)
	js.Global().Set("elyPlaygroundRequest", request)
	select {}
}
func errorJSON(err error) string {
	if err == nil {
		return `{"error":"unknown error"}`
	}
	b, marshalErr := json.Marshal(map[string]string{"error": err.Error()})
	if marshalErr != nil {
		return `{"error":"internal error"}`
	}
	return string(b)
}
