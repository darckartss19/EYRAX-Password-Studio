export function httpsOrigin(value) {
  if (typeof value !== 'string') throw new Error('URL ausente.');
  const url = new URL(value);
  if (url.protocol !== 'https:' || url.username || url.password || url.hostname.endsWith('.')) {
    throw new Error('Se requiere un origen HTTPS sin usuario ni contraseña.');
  }
  return url.origin;
}

// Runs in the isolated world. Never reads form values or page text.
function inspectDocument() {
  return { origin: location.origin, top: window === window.top };
}

function checkedResult(results, origin, documentId) {
  if (!Array.isArray(results) || results.length !== 1) throw new Error('Documento ambiguo.');
  const row = results[0];
  if (row.frameId !== 0 || typeof row.documentId !== 'string' || !row.documentId ||
      (documentId && row.documentId !== documentId) || row.result?.top !== true || row.result.origin !== origin) {
    throw new Error('El documento cambió o no es el marco principal.');
  }
  return row.documentId;
}

export async function capture(api, now = Date.now(), source = null) {
  if (source && (!Number.isInteger(source.tabId) || source.tabId < 0 || source.tabId > 0xffffffff ||
      !Number.isInteger(source.windowId) || source.windowId < 0 || source.windowId > 0xffffffff)) throw new Error('Referencia de origen no válida.');
  const tabs = await api.tabs.query(source ? { active: true, windowId: source.windowId } : { active: true, currentWindow: true });
  if (tabs.length !== 1 || !Number.isInteger(tabs[0].id) || !Number.isInteger(tabs[0].windowId)) {
    throw new Error('No hay una pestaña activa inequívoca.');
  }
  const tab = tabs[0];
  if (source && (tab.id !== source.tabId || tab.windowId !== source.windowId)) throw new Error('Cambió la pestaña de origen.');
  const origin = httpsOrigin(tab.url);
  const rows = await api.scripting.executeScript({
    target: { tabId: tab.id, frameIds: [0] }, world: 'ISOLATED', func: inspectDocument,
  });
  const documentId = checkedResult(rows, origin);
  const context = { tabId: tab.id, windowId: tab.windowId, frameId: 0, documentId, origin, expiresAt: now + 30000 };
  if (source) context.pinnedWindow = true;
  await revalidate(api, context, now);
  return context;
}

export async function revalidate(api, context, now = Date.now()) {
  if (!Number.isFinite(now) || now >= context.expiresAt || now < context.expiresAt - 30000) {
    throw new Error('Revisión vencida. Revisa la pestaña otra vez.');
  }
  const active = await api.tabs.query(context.pinnedWindow === true ? { active: true, windowId: context.windowId } : { active: true, currentWindow: true });
  if (active.length !== 1 || active[0].id !== context.tabId || active[0].windowId !== context.windowId) {
    throw new Error('Cambió la pestaña o ventana activa.');
  }
  const tab = await api.tabs.get(context.tabId);
  if (tab.windowId !== context.windowId || httpsOrigin(tab.url) !== context.origin) {
    throw new Error('Cambió el origen de la pestaña.');
  }
  const rows = await api.scripting.executeScript({
    target: { tabId: context.tabId, documentIds: [context.documentId] },
    world: 'ISOLATED', func: inspectDocument,
  });
  checkedResult(rows, context.origin, context.documentId);
  return true;
}
