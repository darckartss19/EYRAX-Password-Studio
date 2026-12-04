// The browser never supplies approval. Collection accepts only a desktop-issued credential.
function requestStatus(runtime, request, expectedState, timeout) {
  return new Promise((resolve, reject) => {
    const clearPackage = () => { if ('pairing' in request) request.pairing = ''; };
    const timer = setTimeout(() => { clearPackage(); reject(new Error('Host sin respuesta.')); }, timeout);
    try {
      runtime.sendNativeMessage('studio.eyrax.diagnostic', request, reply => {
        clearTimeout(timer);
        clearPackage();
        if (runtime.lastError || !reply || Object.keys(reply).sort().join(',') !== 'state,vault_connected,version' ||
            reply.version !== 1 || !(expectedState === 'paired_local'
              ? ((reply.state === 'paired_diagnostic' && reply.vault_connected === false) ||
                 (reply.state === 'paired_bridge' && reply.vault_connected === true))
              : (reply.state === expectedState && reply.vault_connected === false))) {
          reject(new Error('Host ausente o respuesta incompatible.'));
        } else resolve(reply);
      });
    } catch {
      clearTimeout(timer);
      clearPackage();
      reject(new Error('Mensajería nativa no disponible.'));
    }
  });
}

export function diagnosticStatus(runtime, timeout = 5000) {
  return requestStatus(runtime, { action: 'status', version: 1 }, 'diagnostic_only', timeout);
}

export function pairedDiagnosticStatus(runtime, pairing, timeout = 10000) {
  if (typeof pairing !== 'string' || !pairing.length || pairing.length > 16384) {
    return Promise.reject(new Error('Paquete ausente o demasiado grande.'));
  }
  const request = { action: 'bridge_status', version: 1, pairing };
  if (new TextEncoder().encode(JSON.stringify(request)).byteLength > 16384) {
    request.pairing = '';
    return Promise.reject(new Error('El paquete supera el límite del mensaje nativo.'));
  }
  return requestStatus(runtime, request, 'paired_local', timeout);
}

const exactKeys = (value, keys) => value !== null && typeof value === 'object' && !Array.isArray(value) &&
  Object.keys(value).sort().join(',') === keys;
const ticketId = value => typeof value === 'string' && /^[0-9a-f]{32}$/.test(value);
const uint32 = value => Number.isInteger(value) && value >= 0 && value <= 0xffffffff;

function checkedPage(page) {
  if (!exactKeys(page, 'documentId,form,frameId,origin,tabId,windowId') ||
      !uint32(page.tabId) || !uint32(page.windowId) || page.frameId !== 0 ||
      typeof page.documentId !== 'string' || !/^[a-zA-Z0-9-]{1,128}$/.test(page.documentId) ||
      !exactKeys(page.form, 'action,formIndex,method,passwordIndex,usernameIndex') ||
      !uint32(page.form.formIndex) || !uint32(page.form.usernameIndex) || !uint32(page.form.passwordIndex) ||
      page.form.usernameIndex === page.form.passwordIndex || page.form.method !== 'post') {
    throw new Error('Contexto de formulario no válido.');
  }
  const origin = new URL(page.origin), action = new URL(page.form.action);
  if (typeof page.origin !== 'string' || typeof page.form.action !== 'string' ||
      page.origin.length > 4096 || page.form.action.length > 4096 ||
      origin.protocol !== 'https:' || origin.origin !== page.origin || origin.username || origin.password ||
      origin.hostname.endsWith('.') || action.origin !== origin.origin || action.username || action.password ||
      page.form.action.includes('#') || page.form.action.includes('\\')) {
    throw new Error('Se requiere un formulario HTTPS del mismo sitio.');
  }
  return { ...page, form: { ...page.form } };
}

function metadataRequest(runtime, request, validate, timeout) {
  return new Promise((resolve, reject) => {
    if (typeof request.pairing !== 'string' || !request.pairing.length || request.pairing.length > 16384 ||
        new TextEncoder().encode(JSON.stringify(request)).byteLength > 16384) {
      request.pairing = '';
      reject(new Error('Paquete ausente o mensaje demasiado grande.')); return;
    }
    const timer = setTimeout(() => { request.pairing = ''; reject(new Error('Host sin respuesta.')); }, timeout);
    try {
      runtime.sendNativeMessage('studio.eyrax.diagnostic', request, reply => {
        clearTimeout(timer); request.pairing = '';
        if (runtime.lastError || !validate(reply)) reject(new Error('Host ausente o respuesta incompatible.'));
        else resolve(reply);
      });
    } catch {
      clearTimeout(timer); request.pairing = '';
      reject(new Error('Mensajería nativa no disponible.'));
    }
  });
}

export async function prepareFillRequest(runtime, pairing, page, timeout = 10000) {
  const context = checkedPage(page);
  return metadataRequest(runtime, { action: 'prepare_fill', version: 1, pairing, page: context },
    reply => exactKeys(reply, 'request_id,state,version') && reply.version === 1 &&
      reply.state === 'pending_owner' && ticketId(reply.request_id), timeout);
}

export async function cancelFillRequest(runtime, pairing, requestId, timeout = 10000) {
  if (!ticketId(requestId)) throw new Error('Identificador de solicitud no válido.');
  return metadataRequest(runtime, { action: 'cancel_fill', version: 1, pairing, request_id: requestId },
    reply => exactKeys(reply, 'cancelled,state,version') && reply.version === 1 &&
      reply.state === 'cancelled' && typeof reply.cancelled === 'boolean', timeout);
}

function discardWireCredential(reply) {
  if (!reply || typeof reply !== 'object') return;
  for (const key of ['username', 'password']) if (typeof reply[key] === 'string') reply[key] = '';
}

// The caller owns clearing a successful credential after exact-document delivery.
// Clearing references cannot guarantee physical erasure of JavaScript strings.
export async function fetchFillRequest(runtime, pairing, requestId, page, timeout = 10000) {
  if (!ticketId(requestId)) throw new Error('Identificador de solicitud no válido.');
  const request = { action: 'fetch_fill', version: 1, pairing, request_id: requestId, page: checkedPage(page) };
  if (typeof pairing !== 'string' || !pairing.length || pairing.length > 16384 ||
      new TextEncoder().encode(JSON.stringify(request)).byteLength > 16384) {
    request.pairing = ''; throw new Error('Paquete ausente o mensaje demasiado grande.');
  }
  return new Promise((resolve, reject) => {
    let settled = false;
    const timer = setTimeout(() => {
      settled = true; request.pairing = ''; reject(new Error('Host sin respuesta; la recogida no está confirmada.'));
    }, timeout);
    try {
      runtime.sendNativeMessage('studio.eyrax.diagnostic', request, reply => {
        request.pairing = '';
        const nativeError = runtime.lastError;
        if (settled) { discardWireCredential(reply); return; }
        settled = true; clearTimeout(timer);
        const correlated = reply && reply.version === 1 && reply.request_id === requestId;
        const pending = correlated && reply.state === 'pending_owner' && exactKeys(reply, 'request_id,state,version');
        const validField = value => typeof value === 'string' && new TextEncoder().encode(value).byteLength <= 1024 && !/[\u0000-\u001f\u007f-\u009f]/.test(value);
        const credential = correlated && reply.state === 'credential' &&
          exactKeys(reply, 'password,request_id,state,username,version') && validField(reply.username) && validField(reply.password) && reply.password.length > 0;
        if (nativeError || (!pending && !credential)) {
          discardWireCredential(reply); reject(new Error('Recogida rechazada o respuesta incompatible.')); return;
        }
        if (pending) { resolve({ version: 1, state: 'pending_owner', request_id: requestId }); return; }
        const result = { version: 1, state: 'credential', request_id: requestId, username: reply.username, password: reply.password };
        discardWireCredential(reply);
        resolve(result);
      });
    } catch {
      settled = true; clearTimeout(timer); request.pairing = '';
      reject(new Error('Mensajería nativa no disponible.'));
    }
  });
}
