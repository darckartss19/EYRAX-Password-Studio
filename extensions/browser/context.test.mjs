import { test } from 'node:test';
import assert from 'node:assert/strict';
import { httpsOrigin, capture, revalidate } from './context.mjs';

test('only unambiguous HTTPS origins are accepted', () => {
  assert.equal(httpsOrigin('https://example.invalid:443/a'), 'https://example.invalid');
  assert.equal(httpsOrigin('https://example.invalid:8443/a'), 'https://example.invalid:8443');
  for (const url of ['http://example.invalid', 'file:///tmp/a', 'opera://extensions',
    'https://user:pass@example.invalid', 'https://example.invalid./', 'garbage', null]) {
    assert.throws(() => httpsOrigin(url));
  }
});

function browser({ url = 'https://example.invalid/login', documentId = 'doc-1', frameId = 0 } = {}) {
  return {
    tabs: { query: async () => [{ id: 7, url, windowId: 2 }], get: async () => ({ id: 7, url, windowId: 2 }) },
    scripting: { executeScript: async () => [{ frameId, documentId, result: { origin: 'https://example.invalid', top: true } }] },
  };
}

test('capture binds tab, window, top frame, document and exact origin', async () => {
  const result = await capture(browser(), 1000);
  assert.deepEqual(result, { tabId: 7, windowId: 2, frameId: 0, documentId: 'doc-1', origin: 'https://example.invalid', expiresAt: 31000 });
  assert.equal(await revalidate(browser(), result, 1001), true);
});

test('navigation, wrong frame, missing document, expiry and changed origin fail closed', async () => {
  const saved = await capture(browser(), 1000);
  for (const api of [browser({ documentId: 'doc-2' }), browser({ documentId: '' }),
    browser({ frameId: 1 }), browser({ url: 'https://other.invalid' }), browser({ url: 'http://example.invalid' })]) {
    await assert.rejects(() => revalidate(api, saved, 1001));
  }
  await assert.rejects(() => revalidate(browser(), saved, 31000));
  await assert.rejects(() => revalidate(browser(), saved, 999));
  await assert.rejects(() => capture(browser({ documentId: '' }), 1000));
});

test('document-targeted injection and active tab are required on revalidation', async () => {
  const api = browser();
  const saved = await capture(api, 1000);
  api.scripting.executeScript = async request => {
    assert.deepEqual(request.target, { tabId: 7, documentIds: ['doc-1'] });
    assert.equal(request.world, 'ISOLATED');
    return [{ frameId: 0, documentId: 'doc-1', result: { origin: saved.origin, top: true } }];
  };
  await revalidate(api, saved, 1001);
  api.tabs.query = async () => [{ id: 8, windowId: 2 }];
  await assert.rejects(() => revalidate(api, saved, 1001));
});

test('ambiguous tabs, frames and results are rejected', async () => {
  for (const tabs of [[], [{ id: '7', windowId: 2 }], [{ id: 7 }], [{ id: 7, windowId: 2 }, { id: 8, windowId: 2 }]]) {
    const api = browser();
    api.tabs.query = async () => tabs;
    await assert.rejects(() => capture(api));
  }
  for (const rows of [[], null, [{ frameId: 0, documentId: 'x', result: { origin: 'https://other.invalid', top: true } }],
    [{ frameId: 0, documentId: 'x', result: { origin: 'https://example.invalid', top: false } }]]) {
    const api = browser();
    api.scripting.executeScript = async () => rows;
    await assert.rejects(() => capture(api));
  }
});

test('injected inspector returns only origin and top-frame status', async () => {
  const api = browser();
  globalThis.location = { origin: 'https://example.invalid' };
  globalThis.window = {};
  window.top = window;
  api.scripting.executeScript = async request => [{ frameId: 0, documentId: 'doc-1', result: request.func() }];
  try {
    await capture(api, 1000);
    window.top = {};
    await assert.rejects(() => capture(api, 1000));
  } finally {
    delete globalThis.location;
    delete globalThis.window;
  }
});
