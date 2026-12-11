const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, '../ui/app.js'), 'utf8');
const block = source.slice(source.indexOf('let totpUriEpoch = 0;'), source.indexOf('function clearTotpCode()'));
function fixture() {
  const elements = new Map(), requests = [], tasks = [];
  const element = id => {
    if (!elements.has(id)) elements.set(id, { value: '', checked: false, disabled: false, hidden: true, open: false, children: [], listeners: {},
      addEventListener(name, callback) { this.listeners[name] = callback; },
      replaceChildren() { this.children = []; }, append(...children) { this.children.push(...children); },
      focus() { this.focused = true; }, showModal() { this.open = true; },
      close() { this.open = false; this.listeners.close?.(); },
      reset() { element('totp-uri').value = ''; },
    });
    return elements.get(id);
  };
  let respond = async () => ({ kind: 'totp_uri_review', value: { account: '<img src=x>', issuer: 'Example', algorithm: 'SHA-1', digits: 6, period: 30 } });
  const context = vm.createContext({ $: element, busy: false, selected: 1, summary: { entries: [{ id: 1, title: 'Synthetic', username: 'alice' }] },
    document: { createElement: () => ({ textContent: '' }) },
    call: async request => { requests.push({ ...request }); return respond(request); },
    run: operation => { const task = Promise.resolve().then(operation); tasks.push(task); return task; },
  });
  vm.runInContext(block, context);
  return { element, requests, context, respond: value => { respond = value; },
    event(id, name = 'click') { element(id).listeners[name]({ preventDefault() {} }); },
    async settle() { await Promise.all(tasks.splice(0)); await Promise.resolve(); },
  };
}
const uri = 'otpauth://totp/Example:alice?secret=SYNTHETIC';
test('reading a QR fills only the hidden input and still requires review and approval', async () => {
  const f = fixture(); f.respond(async () => ({ kind: 'totp_qr', value: { value: uri } }));
  f.event('totp-uri-open'); f.event('totp-uri-qr'); await f.settle();
  assert.deepEqual(f.requests[0], { action: 'read_totp_qr', id: 1 });
  assert.equal(f.element('totp-uri').value, uri);
  assert.equal(f.element('totp-uri-confirmed').disabled, true);
  assert.equal(f.element('totp-uri-save').disabled, true);
  f.event('totp-uri-form', 'submit'); await f.settle(); assert.equal(f.requests.length, 1);
});
test('QR cancellation preserves typed input but removes prior approval', async () => {
  const f = fixture(); f.event('totp-uri-open'); f.element('totp-uri').value = uri;
  f.event('totp-uri-review'); await f.settle(); f.element('totp-uri-confirmed').checked = true;
  f.respond(async () => ({ kind: 'cancelled' })); f.event('totp-uri-qr'); await f.settle();
  assert.equal(f.element('totp-uri').value, uri);
  assert.equal(f.element('totp-uri-confirmed').checked, false);
  assert.equal(f.element('totp-uri-save').disabled, true);
});
test('late QR replies cannot refill a closed or edited form and their URI is cleared', async () => {
  for (const close of [true, false]) {
    const f = fixture(); let resolve;
    f.respond(() => new Promise(done => { resolve = done; }));
    f.event('totp-uri-open'); f.event('totp-uri-qr'); await Promise.resolve();
    if (close) f.element('totp-uri-dialog').close(); else { f.element('totp-uri').value = 'changed'; f.event('totp-uri', 'input'); }
    const reply = { kind: 'totp_qr', value: { value: uri } }; resolve(reply); await f.settle();
    assert.equal(f.element('totp-uri').value, close ? '' : 'changed');
    assert.equal(reply.value.value, ''); assert.equal(f.element('totp-uri-save').disabled, true);
  }
});
test('review is read-only, text is not inserted as HTML, approval binds the selected entry', async () => {
  const f = fixture(); f.event('totp-uri-open'); f.element('totp-uri').value = uri;
  f.event('totp-uri-review'); await f.settle();
  assert.equal(f.requests.length, 1); assert.equal(f.requests[0].action, 'review_totp_uri');
  assert.equal(f.element('totp-uri-details').children[1].textContent, '<img src=x>');
  assert.equal(f.element('totp-uri-save').disabled, true);
  f.event('totp-uri-form', 'submit'); await f.settle(); assert.equal(f.requests.length, 1);
  f.element('totp-uri-confirmed').checked = true; f.event('totp-uri-confirmed', 'change');
  assert.equal(f.element('totp-uri-save').disabled, false);
  f.context.selected = 99;
  f.event('totp-uri-form', 'submit'); await f.settle();
  assert.deepEqual(f.requests[1], { action: 'configure_totp_uri', id: 1, uri, confirmed: true });
  assert.equal(f.element('totp-uri').value, ''); assert.equal(f.element('totp-uri-dialog').open, false);
});
test('editing after review removes approval and prevents submission', async () => {
  const f = fixture(); f.event('totp-uri-open'); f.element('totp-uri').value = uri;
  f.event('totp-uri-review'); await f.settle(); f.element('totp-uri-confirmed').checked = true;
  f.element('totp-uri').value += '&issuer=Other'; f.event('totp-uri', 'input');
  assert.equal(f.element('totp-uri-confirmed').checked, false);
  assert.equal(f.element('totp-uri-details').hidden, true);
  f.event('totp-uri-form', 'submit'); await f.settle(); assert.equal(f.requests.length, 1);
});
test('late review cannot restore approval after cancellation or edit', async () => {
  for (const cancel of [true, false]) {
    const f = fixture(); let resolve;
    f.respond(() => new Promise(done => { resolve = done; }));
    f.event('totp-uri-open'); f.element('totp-uri').value = uri; f.event('totp-uri-review');
    await Promise.resolve();
    if (cancel) f.element('totp-uri-dialog').close(); else { f.element('totp-uri').value += 'changed'; f.event('totp-uri', 'input'); }
    resolve({ kind: 'totp_uri_review', value: { account: 'alice', issuer: 'Example' } }); await f.settle();
    assert.equal(f.element('totp-uri-confirmed').disabled, true);
    assert.equal(f.element('totp-uri-save').disabled, true);
    assert.equal(f.element('totp-uri-details').hidden, true);
  }
});
