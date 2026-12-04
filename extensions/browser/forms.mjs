// Self-contained for scripting.executeScript in ISOLATED world. Page data is hostile.
function formOperation(expectedOrigin, deadline, target, credential) {
  const writing = credential !== undefined;
  const denied = writing ? false : null;
  if (window !== window.top || location.protocol !== 'https:' || location.origin !== expectedOrigin) return denied;
  if (writing && (!Number.isFinite(deadline) || Date.now() >= deadline || deadline > Date.now() + 30000 ||
      !target || typeof credential?.username !== 'string' || typeof credential?.password !== 'string' ||
      credential.username.length > 4096 || !credential.password || credential.password.length > 4096)) return false;

  function visible(input) {
    if (!input.isConnected || input.matches(':disabled') || input.readOnly || input.closest('[inert]')) return false;
    if (!input.getClientRects().length) return false;
    const rect = input.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0 || rect.right <= 0 || rect.bottom <= 0 ||
        rect.left >= innerWidth || rect.top >= innerHeight) return false;
    const x = (Math.max(0, rect.left) + Math.min(innerWidth, rect.right)) / 2;
    const y = (Math.max(0, rect.top) + Math.min(innerHeight, rect.bottom)) / 2;
    if (document.elementFromPoint(x, y) !== input) return false;
    for (let node = input; node instanceof Element; node = node.parentElement) {
      const style = getComputedStyle(node);
      if (node.hidden || style.display === 'none' || style.visibility !== 'visible' || Number(style.opacity) === 0) return false;
    }
    return true;
  }

  const candidates = [];
  const forms = Object.getOwnPropertyDescriptor(Document.prototype, 'forms').get.call(document);
  const getElements = Object.getOwnPropertyDescriptor(HTMLFormElement.prototype, 'elements').get;
  const getAttribute = Element.prototype.getAttribute;
  // form.elements omits image submitters, including those associated from outside.
  const overrides = Array.from(Document.prototype.querySelectorAll.call(document, '[formaction], [formmethod]'));
  for (const [formIndex, form] of Array.from(forms).entries()) {
    const elements = Array.from(getElements.call(form));
    if (overrides.some(e => e.form === form)) continue;
    // Form controls named getAttribute/elements may shadow instance properties.
    const method = (getAttribute.call(form, 'method') || 'get').toLowerCase();
    let action;
    try {
      action = new URL(getAttribute.call(form, 'action') || location.href, document.baseURI);
      if (action.origin !== expectedOrigin || action.protocol !== 'https:' || action.username || action.password) continue;
    } catch { continue; }
    if (method !== 'post') continue;
    const passwords = elements.filter(e => e instanceof HTMLInputElement && e.type === 'password');
    const users = elements.filter(e => e instanceof HTMLInputElement && ['text', 'email'].includes(e.type) && e.autocomplete === 'username');
    if (passwords.length !== 1 || users.length !== 1 || passwords[0].autocomplete !== 'current-password') continue;
    const username = users[0], password = passwords[0];
    if (!visible(username) || !visible(password) || username.value || password.value) continue;
    candidates.push({ username, password, metadata: { formIndex, action: action.href, method,
      usernameIndex: elements.indexOf(username), passwordIndex: elements.indexOf(password) } });
  }
  if (candidates.length !== 1) return denied;
  const candidate = candidates[0];
  if (!writing) return candidate.metadata;
  const metadata = candidate.metadata;
  if (Object.keys(target).length !== 5 || Object.keys(metadata).some(key => target[key] !== metadata[key])) return false;
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
  if (!setter) return false;
  setter.call(candidate.username, credential.username);
  setter.call(candidate.password, credential.password);
  // No submit, focus, clipboard, logging or secret-bearing result.
  for (const input of [candidate.username, candidate.password]) {
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }
  return true;
}

export { formOperation as inspectForm, formOperation as writeApprovedForm };
