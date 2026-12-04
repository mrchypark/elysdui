// Clone server-rendered shared controls so browser callers use the same markup.
function applyControlAttrs(target, attributes = {}) {
  for (const [key, value] of Object.entries(attributes)) {
    if (value === undefined || value === null || value === false) continue;
    if (key === 'class' || key === 'className') target.classList.add(...String(value).split(/\s+/).filter(Boolean));
    else if (key === 'value' && 'value' in target) target.value = value;
    else if (/^on/i.test(key) || key === 'innerHTML') throw new Error(`Unsupported control attribute: ${key}`);
    else target.setAttribute(key, value === true ? '' : String(value));
  }
}

export function createControl(name, attributes = {}, text = '') {
	if (!['input', 'textarea', 'select', 'checkbox', 'button', 'toast', 'chip'].includes(name)) throw new Error(`Unknown shared control: ${name}`);
  const template = document.querySelector(`[data-ui-control-template="${name}"]`);
  if (!template) throw new Error(`Missing shared control template: ${name}`);
  const node = template.content.firstElementChild.cloneNode(true);
  const control = node.matches('input,textarea,select,button,.ui-toast,.ui-chip') ? node : node.querySelector('input,textarea,select,button,.ui-toast,.ui-chip');
  applyControlAttrs(control, attributes);
  if (text !== '') {
    if (name === 'toast') {
      const contentEl = node.querySelector('.ui-toast__content');
      if (contentEl) contentEl.textContent = text;
    } else if (name === 'chip') {
      const labelEl = node.matches('button') ? node : node.querySelector('a, span');
      if (labelEl) labelEl.textContent = text;
    } else if (!control.matches('input')) {
      control.textContent = text;
    }
  }
  return node;
}

export function createToast({ title = '', body = '', tone = 'default', variant = '', duration = 0, dismissible = true, attrs = {} } = {}) {
  const template = document.querySelector('[data-ui-control-template="toast"]');
  let node;
  if (template) {
    node = template.content.firstElementChild.cloneNode(true);
  } else {
    node = document.createElement('article');
    node.className = 'ui-toast';
    node.setAttribute('data-ui-component', 'toast');
    node.innerHTML = '<div class="ui-toast__body"><div class="ui-toast__content"></div></div><button type="button" class="ui-toast__close" data-ui-toast-close aria-label="Close">×</button>';
  }
  const resolvedTone = variant || tone || 'default';
  node.setAttribute('data-tone', resolvedTone);
  node.setAttribute('role', resolvedTone === 'error' || resolvedTone === 'destructive' || resolvedTone === 'danger' ? 'alert' : 'status');
  if (duration > 0) node.setAttribute('data-ui-toast-duration', String(duration));
  const bodyEl = node.querySelector('.ui-toast__body');
  if (bodyEl) {
    let titleEl = bodyEl.querySelector('.ui-toast__title');
    if (title) {
      if (!titleEl) {
        titleEl = document.createElement('strong');
        titleEl.className = 'ui-toast__title';
        bodyEl.prepend(titleEl);
      }
      titleEl.textContent = title;
    } else if (titleEl) {
      titleEl.remove();
    }
    const contentEl = bodyEl.querySelector('.ui-toast__content');
    if (contentEl) contentEl.textContent = body;
  }
  const closeBtn = node.querySelector('[data-ui-toast-close]');
  if (closeBtn && !dismissible) closeBtn.remove();
  applyControlAttrs(node, attrs);
  return node;
}

export function createChip({ label = '', href = '', value = '', name = '', dismissible = true, pressed = false, attrs = {}, removeAttrs = {} } = {}) {
  const template = document.querySelector('[data-ui-control-template="chip"]');
  let node;
  if (template && dismissible) {
    node = template.content.firstElementChild.cloneNode(true);
  } else if (dismissible) {
    node = document.createElement('span');
    node.className = 'ui-chip';
    node.innerHTML = '<span></span><button type="button" class="ui-chip__remove">×</button>';
  } else {
    node = document.createElement('button');
    node.type = 'button';
    node.className = 'ui-chip';
    node.setAttribute('aria-pressed', pressed ? 'true' : 'false');
    if (name) node.setAttribute('name', name);
    if (value) node.setAttribute('value', value);
  }
  if (dismissible) {
    const labelEl = node.querySelector('a, span');
    if (href) {
      const link = document.createElement('a');
      link.className = 'ui-chip__link';
      link.href = href;
      link.textContent = label;
      if (labelEl) labelEl.replaceWith(link);
    } else if (labelEl) {
      labelEl.textContent = label;
    }
    const removeBtn = node.querySelector('.ui-chip__remove');
    if (removeBtn) {
      removeBtn.setAttribute('aria-label', label ? `Remove ${label}` : 'Remove');
      applyControlAttrs(removeBtn, removeAttrs);
    }
  } else {
    node.textContent = label;
  }
  applyControlAttrs(node, attrs);
  return node;
}
