import { capture, revalidate } from './context.mjs';
import { diagnosticStatus, pairedDiagnosticStatus, prepareFillRequest, cancelFillRequest } from './native.mjs';
import { inspectLogin } from './delivery.mjs';
import {sourceWindow, openReviewWindow} from './review_window.mjs';
import {collectAndFill} from './collection.mjs';

const review = document.querySelector('#review');
const verify = document.querySelector('#verify');
const status = document.querySelector('#status');
const origin = document.querySelector('#origin');
const inspect = document.querySelector('#inspect-form');
const formStatus = document.querySelector('#form-status');
const formDestination = document.querySelector('#form-destination');
let context = null;
let expiry;
let reviewedTarget = null;
let pendingRequest = null;
let pairingBusy = false;
let contextBusy = false;
let viewEpoch = 0;
let sourceReference = null;
let invalidSource = false;
try { sourceReference = sourceWindow(location.href); }
catch { invalidSource = true; }
const openWindow = document.querySelector('#open-review-window');
const windowStatus = document.querySelector('#review-window-status');
document.querySelector('#request-collect').hidden = !sourceReference;
document.querySelector('#request-submit').hidden = !sourceReference;
document.querySelector('#request-cancel').hidden = !sourceReference;
if (sourceReference) {
  document.body.dataset.persistent = 'true';
  openWindow.hidden = true;
  windowStatus.textContent = 'Ventana persistente vinculada a la pestaña de origen. Debe seguir seleccionada en su ventana; revisa el origen antes de enviar.';
} else if (invalidSource) {
  openWindow.disabled = true; review.disabled = true;
  windowStatus.textContent = 'Referencia de origen no válida. Cierra esta ventana y ábrela desde la extensión.';
}
openWindow.addEventListener('click', async () => {
  openWindow.disabled = true;
  try { await openReviewWindow(chrome); windowStatus.textContent = 'Ventana de revisión abierta. Revisa allí la pestaña de origen.'; }
  catch { windowStatus.textContent = 'No se pudo abrir. Revisa una pestaña HTTPS y comprueba la compatibilidad del navegador.'; }
  finally { if (!invalidSource) openWindow.disabled = false; }
});
function updateRequestButtons() {
  document.querySelector('#request-submit').disabled = !sourceReference || pairingBusy || contextBusy || !reviewedTarget || !context || !!pendingRequest;
  document.querySelector('#request-cancel').disabled = pairingBusy || !pendingRequest;
  document.querySelector('#request-collect').disabled = pairingBusy || !sourceReference || !pendingRequest || pendingRequest.failed || Date.now() >= pendingRequest.context.expiresAt;
  review.disabled = invalidSource || pairingBusy || contextBusy || !!pendingRequest;
  verify.disabled = pairingBusy || contextBusy || !!pendingRequest || !context;
  inspect.disabled = pairingBusy || contextBusy || !!pendingRequest || !context;
}

function clearForm() {
  reviewedTarget = null;
  updateRequestButtons();
  formDestination.textContent = '';
  formStatus.textContent = 'Revisa el formulario antes de enviar una solicitud.';
}

async function run(check) {
  if (invalidSource || contextBusy || pairingBusy || pendingRequest) return;
  contextBusy = true;
  review.disabled = true;
  verify.disabled = true;
  inspect.disabled = true;
  clearForm();
  status.textContent = 'Comprobando documento…';
  try {
    if (check) await revalidate(chrome, context);
    else {
      context = null;
      origin.textContent = '';
      clearTimeout(expiry);
      context = await capture(chrome, Date.now(), sourceReference);
    }
    origin.textContent = context.origin;
    status.textContent = 'Contexto revisado. No se ha autorizado ni entregado ninguna credencial.';
    clearTimeout(expiry);
    expiry = setTimeout(() => {
      context = null;
      verify.disabled = true;
      inspect.disabled = true;
      clearForm();
      status.textContent = 'Revisión vencida. Revisa la pestaña otra vez.';
    }, Math.max(0, context.expiresAt - Date.now()));
  } catch {
    context = null;
    origin.textContent = '';
    status.textContent = 'No se pudo validar. Usa HTTPS y vuelve a revisar; el navegador debe admitir identificación de documentos.';
  } finally {
    contextBusy = false;
    updateRequestButtons();
  }
}

review.addEventListener('click', () => run(false));
verify.addEventListener('click', () => run(true));

inspect.addEventListener('click', async () => {
  if (contextBusy || pairingBusy || pendingRequest) return;
  contextBusy = true;
  const inspectedContext = context;
  inspect.disabled = true;
  review.disabled = true;
  verify.disabled = true;
  clearForm();
  formStatus.textContent = 'Revisando formulario…';
  try {
    const target = await inspectLogin(chrome, inspectedContext);
    if (context !== inspectedContext || !context || Date.now() >= context.expiresAt) {
      throw new Error('Contexto vencido.');
    }
    formDestination.textContent = `POST · ${target.action}`;
    reviewedTarget = target;
    updateRequestButtons();
    formStatus.textContent = 'Formulario revisado. No se ha solicitado aprobación ni entregado ninguna credencial.';
  } catch {
    formStatus.textContent = 'No se pudo revisar: el contexto cambió o no hay un formulario de acceso compatible y visible.';
  } finally {
    contextBusy = false;
    updateRequestButtons();
  }
});

const host = document.querySelector('#host');
const hostStatus = document.querySelector('#host-status');
host.addEventListener('click', async () => {
  host.disabled = true;
  hostStatus.textContent = 'Consultando host…';
  try {
    await diagnosticStatus(chrome.runtime);
    hostStatus.textContent = 'Host diagnóstico conectado. Sin conexión a la bóveda y sin entrega de credenciales.';
  } catch {
    hostStatus.textContent = 'Host no disponible o incompatible. Comprueba instalación e ID autorizado y reintenta.';
  } finally {
    host.disabled = false;
  }
});

const pairingInput = document.querySelector('#pairing-input');
const pairingSubmit = document.querySelector('#pairing-submit');
const pairingStatus = document.querySelector('#pairing-status');
const extensionId = globalThis.chrome?.runtime?.id ?? '';
document.querySelector('#extension-id').textContent = /^[a-p]{32}$/.test(extensionId) ? extensionId : 'No disponible fuera de la extensión instalada.';
window.addEventListener('pagehide', () => {
  viewEpoch++; pairingInput.value = ''; context = null; pendingRequest = null;
  clearTimeout(expiry); clearForm(); origin.textContent = '';
  verify.disabled = true; inspect.disabled = true;
});
document.querySelector('#pairing-form').addEventListener('submit', async event => {
  event.preventDefault();
  if (pairingBusy) return;
  const pairing = pairingInput.value.trim();
  const mode = event.submitter?.value;
  const epoch = viewEpoch;
  pairingInput.value = '';
  pairingBusy = true;
  updateRequestButtons();
  pairingSubmit.disabled = true;
  pairingStatus.textContent = 'Comprobando el canal local…';
  try {
    if (mode === 'request') {
      const captured = context, target = reviewedTarget;
      if (!captured || !target || pendingRequest) throw new Error('Revisa el formulario.');
      const current = await inspectLogin(chrome, captured);
      if (epoch !== viewEpoch || context !== captured || reviewedTarget !== target ||
          Date.now() >= captured.expiresAt || JSON.stringify(current) !== JSON.stringify(target)) throw new Error('El formulario cambió.');
      const { tabId, windowId, frameId, documentId, origin } = captured;
      const reply = await prepareFillRequest(chrome.runtime, pairing, { tabId, windowId, frameId, documentId, origin, form: target });
      if (epoch !== viewEpoch) return;
      pendingRequest = { id: reply.request_id, context: captured, target: { ...target }, failed: false };
      formStatus.textContent = 'Este formulario está vinculado a la solicitud enviada.';
      pairingStatus.textContent = 'Solicitud enviada. Consulta la bandeja del escritorio. No se ha entregado ninguna contraseña.';
    } else if (mode === 'collect') {
      const snapshot = pendingRequest;
      if (!sourceReference || !snapshot || snapshot.failed) throw new Error('Usa una revisión persistente vigente.');
      const filled = await collectAndFill(chrome, pairing, snapshot, () => epoch === viewEpoch && pendingRequest === snapshot);
      if (epoch !== viewEpoch || pendingRequest !== snapshot) return;
      if (filled) {
        pendingRequest = null; clearForm();
        pairingStatus.textContent = 'Campos rellenados. La extensión no envió el formulario.';
      } else pairingStatus.textContent = 'Esperando aprobación del propietario. Autoriza en el escritorio y vuelve a recoger mientras siga vigente.';
    } else if (mode === 'cancel') {
      if (!pendingRequest) throw new Error('No hay solicitud local.');
      const reply = await cancelFillRequest(chrome.runtime, pairing, pendingRequest.id);
      if (epoch !== viewEpoch) return;
      pendingRequest = null;
      pairingStatus.textContent = reply.cancelled ? 'Solicitud cancelada.' : 'La solicitud ya no está pendiente.';
    } else {
      const bridge = await pairedDiagnosticStatus(chrome.runtime, pairing);
      if (epoch !== viewEpoch) return;
      pairingStatus.textContent = bridge.vault_connected
        ? 'Canal local autenticado. Cada entrega requiere aprobación explícita en el escritorio.'
        : 'Canal local autenticado en modo diagnóstico; sin entrega de contraseñas.';
    }
  } catch {
    if (epoch !== viewEpoch) return;
    if (mode === 'request') {
      clearForm();
      pairingStatus.textContent = 'No se pudo enviar o confirmar la solicitud. Revisa de nuevo el formulario y consulta el escritorio antes de reintentar; puede haber una solicitud pendiente.';
    } else if (mode === 'collect') {
      if (pendingRequest) pendingRequest.failed = true;
      pairingStatus.textContent = 'No se pudo completar o confirmar el relleno. Revisa los campos del sitio antes de iniciar otra solicitud; cancela esta o espera su caducidad.';
    } else if (mode === 'cancel') pairingStatus.textContent = 'No se confirmó la cancelación. Consulta el escritorio o espera su caducidad.';
    else pairingStatus.textContent = 'No se pudo comprobar el puente. Revisa el ID, el host y el diálogo abierto en escritorio; pega de nuevo el paquete para reintentar.';
  } finally {
    pairingBusy = false;
    updateRequestButtons();
    pairingSubmit.disabled = false;
  }
});
