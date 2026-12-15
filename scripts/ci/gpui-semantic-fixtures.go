// gpui-semantic-fixtures exports Go resolver fixtures consumed by GPUI parity tests.
package main

import (
	"bytes"
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"

	"github.com/mrchypark/elysdui/sdui"
)

const (
	contractsPath = "adapters/gpui/src/core_contracts.json"
	fixturePath   = "adapters/gpui/tests/testdata/semantic_parity.json"
)

var sourceJSON = []byte(`{
  "version": "1",
  "id": "semantic-parity",
  "templates": {
    "row": {
      "params": {
        "enabled": {"type": "boolean", "required": true},
        "title": {"type": "string", "required": true}
      },
      "root": {
        "id": "row-card",
        "type": "fixture-card",
        "bindings": {"title": "/@params/title"},
        "children": [
          {"id": "row-name", "type": "text", "bindings": {"text": "/@params/title"}},
          {"id": "enabled-note", "type": "notice", "props": {"text": "Enabled"}, "when": {"op": "eq", "path": "/@params/enabled", "value": true}},
          {"id": "open-row", "type": "button", "props": {"label": "Open"}, "event": {"on": "click", "action": "open-row", "target": "target-region"}}
        ],
        "slots": {
          "footer": [{"id": "row-footer", "type": "text", "props": {"text": "From slot"}}]
        }
      }
    }
  },
  "root": {
    "id": "screen-root",
    "type": "region",
    "props": {"label": "Semantic parity"},
    "children": [
      {"id": "target-region", "type": "region", "props": {"label": "Target"}},
      {
        "id": "repeated-row",
        "use": "row",
        "paramBindings": {"enabled": "/@vars/item/enabled", "title": "/@vars/item/name"},
        "repeat": {"items": "items", "as": "item", "key": "/id"}
      }
    ]
  }
}`)

var dataJSON = []byte(`{
  "items": [
    {"id": "alpha", "name": "Ada", "enabled": true},
    {"id": "beta", "name": "Grace", "enabled": false}
  ]
}`)

type resolvedNode struct {
	ID       string                    `json:"id"`
	Control  string                    `json:"controlID"`
	Type     string                    `json:"type"`
	Props    map[string]any            `json:"props"`
	Children []resolvedNode            `json:"children,omitempty"`
	Slots    map[string][]resolvedNode `json:"slots,omitempty"`
	Events   []sdui.Event              `json:"events,omitempty"`
}

func exportNode(node sdui.ResolvedNode) resolvedNode {
	result := resolvedNode{
		ID: node.ID, Control: node.ControlID, Type: node.Type, Props: node.Props, Events: node.Events,
	}
	for _, child := range node.Children {
		result.Children = append(result.Children, exportNode(child))
	}
	if len(node.Slots) > 0 {
		result.Slots = make(map[string][]resolvedNode, len(node.Slots))
		for name, children := range node.Slots {
			for _, child := range children {
				result.Slots[name] = append(result.Slots[name], exportNode(child))
			}
		}
	}
	return result
}

func decodeData() (map[string]any, error) {
	decoder := json.NewDecoder(bytes.NewReader(dataJSON))
	decoder.UseNumber()
	var data map[string]any
	if err := decoder.Decode(&data); err != nil {
		return nil, err
	}
	return data, nil
}

func registry() (*sdui.Registry, error) {
	registry, err := sdui.DefaultRegistry()
	if err != nil {
		return nil, err
	}
	err = registry.Register(sdui.Definition{
		Name:      "fixture-card",
		Container: sdui.Stack,
		Properties: map[string]sdui.Property{
			"title": {Type: sdui.String, Required: true},
		},
		Slots: map[string]sdui.SlotDefinition{
			"footer": {Required: true, AllowedTypes: []string{"text"}, MaxNodes: 1},
		},
	})
	return registry, err
}

func generated() (map[string][]byte, error) {
	registry, err := registry()
	if err != nil {
		return nil, err
	}
	defaultRegistry, err := sdui.DefaultRegistry()
	if err != nil {
		return nil, err
	}
	contracts, err := json.MarshalIndent(defaultRegistry.Definitions(), "", "  ")
	if err != nil {
		return nil, err
	}
	screen, err := sdui.Decode(bytes.NewReader(sourceJSON))
	if err != nil {
		return nil, err
	}
	plan, err := sdui.Compile(screen, registry)
	if err != nil {
		return nil, err
	}
	data, err := decodeData()
	if err != nil {
		return nil, err
	}
	nodes, err := plan.Resolve(sdui.ResolveContext{Data: data})
	if err != nil {
		return nil, err
	}
	resolved := make([]resolvedNode, 0, len(nodes))
	for _, node := range nodes {
		resolved = append(resolved, exportNode(node))
	}
	fixture, err := json.MarshalIndent(map[string]any{
		"source":   json.RawMessage(sourceJSON),
		"data":     json.RawMessage(dataJSON),
		"resolved": resolved,
	}, "", "  ")
	if err != nil {
		return nil, err
	}
	return map[string][]byte{
		contractsPath: append(contracts, '\n'),
		fixturePath:   append(fixture, '\n'),
	}, nil
}

func main() {
	check := flag.Bool("check", false, "verify generated files are current")
	flag.Parse()
	files, err := generated()
	if err != nil {
		fmt.Fprintln(os.Stderr, "generate GPUI semantic fixtures:", err)
		os.Exit(1)
	}
	for path, expected := range files {
		actual, readErr := os.ReadFile(path)
		if *check {
			if readErr != nil || !bytes.Equal(actual, expected) {
				fmt.Fprintln(os.Stderr, "stale generated file:", path)
				os.Exit(1)
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			fmt.Fprintln(os.Stderr, "create output directory:", err)
			os.Exit(1)
		}
		if err := os.WriteFile(path, expected, 0o644); err != nil {
			fmt.Fprintln(os.Stderr, "write generated file:", err)
			os.Exit(1)
		}
	}
}
