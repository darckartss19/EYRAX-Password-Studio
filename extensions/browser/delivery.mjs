import { revalidate } from './context.mjs';
import { inspectForm, writeApprovedForm } from './forms.mjs';

function result(rows, context) {
  if (!Array.isArray(rows) || rows.length !== 1 || rows[0].frameId !== 0 || rows[0].documentId !== context.documentId) {
    throw new Error('El documento autorizado ya no está disponible.');
  }
  return rows[0].result;
}

export async function inspectLogin(api, context) {
  await revalidate(api, context);
  const target = result(await api.scripting.executeScript({
    target: { tabId: context.tabId, documentIds: [context.documentId] }, world: 'ISOLATED',
    func: inspectForm, args: [context.origin],
  }), context);
  if (!target || typeof target !== 'object' || target.method !== 'post' || typeof target.action !== 'string') {
    throw new Error('No hay un formulario de acceso inequívoco y compatible.');
  }
  return target;
}

// Call only after the authenticated desktop channel returns an approved credential.
// This function is delivery, not authorization. No page messages invoke it.
export async function fillLogin(api, context, target, credential) {
  try {
    await revalidate(api, context);
    if (context.pinnedWindow === true) {
      const source = await api.windows.get(context.windowId);
      if (source.id !== context.windowId || source.focused !== true) throw new Error('Vuelve a la ventana del sitio antes de entregar.');
    }
    const written = result(await api.scripting.executeScript({
      target: { tabId: context.tabId, documentIds: [context.documentId] }, world: 'ISOLATED',
      func: writeApprovedForm, args: [context.origin, context.expiresAt, target, credential],
    }), context);
    if (written !== true) throw new Error('El formulario cambió o no permite la entrega.');
    return true;
  } finally {
    credential.username = '';
    credential.password = '';
  }
}
