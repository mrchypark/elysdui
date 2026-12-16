package gohtmx

import (
	"fmt"
	"html"
	"html/template"

	"github.com/mrchypark/elysdui/sdui"
	ui "github.com/mrchypark/elysdui/ui/gohtmx"
)

// nodeContentProp carries adapter-rendered child markup into reviewed templates.
// It is not part of the screen schema; templates read it through the safe slot helper.
const nodeContentProp = "SDUINodeContent"

func propString(props map[string]any, key string) string {
	s, _ := props[key].(string)
	return s
}

func (p *Plan) renderNode(w *boundedBuffer, node sdui.ResolvedNode, ctx RenderContext, budget *mappingBudget) error {
	definition, ok := p.definitions[node.Type]
	if !ok {
		return fmt.Errorf("gohtmx: missing renderer for %q", node.Type)
	}
	props := make(map[string]any, len(node.Props)+len(node.Slots)+1)
	for key, value := range node.Props {
		propDef, ok := definition.Properties[key]
		if !ok {
			return fmt.Errorf("gohtmx: unknown property %q on %q", key, node.Type)
		}
		mapped, err := remapValueBounded(propDef, value, budget)
		if err != nil {
			return err
		}
		props[propDef.Target] = mapped
	}
	props["ID"] = node.ControlID
	if n := len(node.Slots); n == 1 {
		for name, children := range node.Slots {
			if err := p.renderSlot(props, definition, name, children, ctx, budget); err != nil {
				return err
			}
		}
	} else if n > 1 {
		for _, name := range sortedKeys(node.Slots) {
			if err := p.renderSlot(props, definition, name, node.Slots[name], ctx, budget); err != nil {
				return err
			}
		}
	}
	if definition.Container != "" && definition.Template == "" && definition.Component == "" {
		return p.renderContainer(w, definition.Container, node, props, ctx, budget)
	}
	if definition.Container != "" && len(node.Children) > 0 {
		content, err := p.renderChildren(node.Children, ctx, budget)
		if err != nil {
			return err
		}
		props[nodeContentProp] = content
	}
	if _, err := w.WriteString(`<div`); err != nil {
		return err
	}
	if err := writeAttr(w, "id", node.ID); err != nil {
		return err
	}
	if err := writeAttr(w, "data-sdui-node", node.Type); err != nil {
		return err
	}
	if err := writeEventAttrs(w, node.Events); err != nil {
		return err
	}
	if _, err := w.WriteString(`>`); err != nil {
		return err
	}
	if definition.Component != "" {
		if err := ui.RenderComponentLimited(p.templates, w, ui.Component{Chapter: definition.Chapter, Name: definition.Component, ID: node.ControlID, Props: props}, MaxRenderBytes); err != nil {
			return err
		}
	} else if err := p.templates.ExecuteTemplate(w, definition.Template, props); err != nil {
		return err
	}
	_, err := w.WriteString(`</div>`)
	return err
}

func (p *Plan) renderChildren(children []sdui.ResolvedNode, ctx RenderContext, budget *mappingBudget) (template.HTML, error) {
	content := getBoundedBuffer()
	defer putBoundedBuffer(content)
	for _, child := range children {
		if err := p.renderNode(content, child, ctx, budget); err != nil {
			return "", err
		}
	}
	return template.HTML(content.String()), nil
}

func (p *Plan) renderSlot(props map[string]any, definition Definition, name string, children []sdui.ResolvedNode, ctx RenderContext, budget *mappingBudget) error {
	slotDef, ok := definition.Slots[name]
	if !ok {
		return fmt.Errorf("gohtmx: unknown slot %q on %q", name, definition.Name)
	}
	content := getBoundedBuffer()
	defer putBoundedBuffer(content)
	for _, child := range children {
		if err := p.renderNode(content, child, ctx, budget); err != nil {
			return err
		}
	}
	props[slotDef.Target] = template.HTML(content.String()) // Only adapter-rendered child markup is trusted.
	return nil
}

func (p *Plan) renderContainer(w *boundedBuffer, kind ContainerKind, node sdui.ResolvedNode, props map[string]any, ctx RenderContext, budget *mappingBudget) error {
	var closeTag string
	switch kind {
	case Stack:
		if _, err := w.WriteString(`<div`); err != nil {
			return err
		}
		if err := writeAttr(w, "id", node.ID); err != nil {
			return err
		}
		if _, err := w.WriteString(` class="sdui-stack"`); err != nil {
			return err
		}
		if err := writeAttr(w, "data-sdui-gap", propString(props, "Gap")); err != nil {
			return err
		}
		if err := writeAttr(w, "data-sdui-direction", propString(props, "Direction")); err != nil {
			return err
		}
		if err := writeAttr(w, "data-sdui-align", propString(props, "Align")); err != nil {
			return err
		}
		closeTag = `</div>`
	case Region:
		if _, err := w.WriteString(`<section`); err != nil {
			return err
		}
		if err := writeAttr(w, "id", node.ID); err != nil {
			return err
		}
		if err := writeAttr(w, "data-sdui-region", node.ID); err != nil {
			return err
		}
		if label := propString(props, "Label"); label != "" {
			if err := writeAttr(w, "aria-label", label); err != nil {
				return err
			}
		}
		closeTag = `</section>`
	case Form:
		if _, err := w.WriteString(`<form`); err != nil {
			return err
		}
		if err := writeAttr(w, "id", node.ID); err != nil {
			return err
		}
		if _, err := w.WriteString(` method="post"`); err != nil {
			return err
		}
		if label := propString(props, "Label"); label != "" {
			if err := writeAttr(w, "aria-label", label); err != nil {
				return err
			}
		}
		closeTag = `</form>`
	default:
		return fmt.Errorf("gohtmx: unknown container %q", kind)
	}
	if err := writeEventAttrs(w, node.Events); err != nil {
		return err
	}
	if _, err := w.WriteString(`>`); err != nil {
		return err
	}
	if kind == Form && ctx.CSRF != "" {
		if _, err := w.WriteString(`<input type="hidden" name="_csrf" value="`); err != nil {
			return err
		}
		if _, err := w.WriteString(html.EscapeString(ctx.CSRF)); err != nil {
			return err
		}
		if _, err := w.WriteString(`">`); err != nil {
			return err
		}
	}
	for _, child := range node.Children {
		if err := p.renderNode(w, child, ctx, budget); err != nil {
			return err
		}
	}
	_, err := w.WriteString(closeTag)
	return err
}
