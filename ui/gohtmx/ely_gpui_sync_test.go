package ui

import (
	"bytes"
	"strings"
	"testing"
)

func TestElyGPUISyncComponents(t *testing.T) {
	tpl, err := NewTemplates()
	if err != nil {
		t.Fatalf("NewTemplates() error = %v", err)
	}

	t.Run("BottomNavBar and BottomBar alias", func(t *testing.T) {
		var buf bytes.Buffer
		err := RenderComponent(tpl, &buf, Component{
			Chapter: "navigation",
			Name:    "BottomBar",
			ID:      "mobile-nav",
			Props: map[string]any{
				"Label": "Main navigation",
				"Value": "inbox",
				"Items": []map[string]any{
					{"Value": "home", "Label": "Home", "Icon": "home"},
					{"Value": "inbox", "Label": "Inbox", "Icon": "inbox", "Badge": 3},
				},
			},
		})
		if err != nil {
			t.Fatalf("RenderComponent(BottomBar) error = %v", err)
		}
		out := buf.String()
		for _, want := range []string{`data-interaction-bottom-nav`, `aria-current="page"`, `class="ely-interaction__bottom-badge"`, `>3<`} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in output:\n%s", want, out)
			}
		}
	})

	t.Run("DeleteMessageDialog", func(t *testing.T) {
		var buf bytes.Buffer
		err := RenderComponent(tpl, &buf, Component{
			Chapter: "overlays",
			Name:    "DeleteMessageDialog",
			ID:      "del-msg",
			Props: map[string]any{
				"Title":         "Delete message",
				"Content":       "Remove this message?",
				"Value":         "msg-42",
				"AllowEveryone": true,
				"TriggerLabel":  "Delete",
			},
		})
		if err != nil {
			t.Fatalf("RenderComponent(DeleteMessageDialog) error = %v", err)
		}
		out := buf.String()
		for _, want := range []string{`ely-interaction__delete-message`, `data-ely-action="delete-for-me"`, `data-ely-action="delete-for-everyone"`, `value="msg-42"`} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in output:\n%s", want, out)
			}
		}
	})

	t.Run("MediaTranscript", func(t *testing.T) {
		var buf bytes.Buffer
		err := RenderComponent(tpl, &buf, Component{
			Chapter: "media",
			Name:    "MediaTranscript",
			ID:      "audio-transcript",
			Props: map[string]any{
				"TargetID":  "player-1",
				"CurrentMs": 1200,
				"Turns": []map[string]any{
					{
						"Speaker": "Ada",
						"Role":    "me",
						"Time":    "00:01",
						"Words": []map[string]any{
							{"Text": "Hello", "StartMs": 1000, "EndMs": 1500},
							{"Text": "world", "StartMs": 1500, "EndMs": 2000},
						},
					},
				},
			},
		})
		if err != nil {
			t.Fatalf("RenderComponent(MediaTranscript) error = %v", err)
		}
		out := buf.String()
		for _, want := range []string{`data-native-transcript`, `data-native-media-target="player-1"`, `data-speaker-role="me"`, `data-start-ms="1000"`, `data-end-ms="1500"`} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in output:\n%s", want, out)
			}
		}
	})

	t.Run("PullToRefresh", func(t *testing.T) {
		var buf bytes.Buffer
		err := RenderComponent(tpl, &buf, Component{
			Chapter: "layout",
			Name:    "PullToRefresh",
			ID:      "feed-refresh",
			Props: map[string]any{
				"HxGet":    "/feed",
				"HxTarget": "#feed-list",
				"Content":  "Feed items",
			},
		})
		if err != nil {
			t.Fatalf("RenderComponent(PullToRefresh) error = %v", err)
		}
		out := buf.String()
		for _, want := range []string{`data-foundation-pull-refresh`, `hx-get="/feed"`, `hx-trigger="ely:pull-refresh"`, `Feed items`} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in output:\n%s", want, out)
			}
		}
	})

	t.Run("MapView Interactive=false and Overlay", func(t *testing.T) {
		var buf bytes.Buffer
		err := tpl.ExecuteTemplate(&buf, "map-view", map[string]any{
			"ID":          "static-map",
			"Label":       "Location",
			"Interactive": false,
			"Overlay":     "Pinned overlay",
			"Center":      map[string]any{"Latitude": 37.5665, "Longitude": 126.9780},
			"Zoom":        12,
		})
		if err != nil {
			t.Fatalf("ExecuteTemplate(map-view) error = %v", err)
		}
		out := buf.String()
		for _, want := range []string{`data-map-interactive="false"`, `class="ely-map__overlay" data-map-overlay`, `Pinned overlay`} {
			if !strings.Contains(out, want) {
				t.Fatalf("expected %q in output:\n%s", want, out)
			}
		}
	})
}
