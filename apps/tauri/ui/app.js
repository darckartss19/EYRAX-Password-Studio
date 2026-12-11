"use strict";
const $ = id => document.getElementById(id);
let summary = null;
let selected = null;
let busy = false;
let proposal = false;
let secretReturnFocus = "reveal";
let recoveryMode = null;
let totpTimer = null;
let suspended = false;
let syncMode = "download";
let preparingResolution = false;
let resolutionId = null;
const invoke = window.__TAURI__?.core?.invoke;
let browserRequestId = null;
let browserInboxEpoch = 0;
let browserApprovalId = null;
let browserApproved = false;
function clearBrowserOwnerReview() {
  browserApprovalId = null;
  browserApproved = false;
  $("browser-owner-confirmed").checked = false;
  $("browser-owner-confirmed").disabled = false;
  $("browser-owner-approve").disabled = true;
  $("browser-owner-state").textContent = "";
  $("browser-owner-review").hidden = true;
  $("browser-owner-details").replaceChildren();
}
function clearBrowserRequest(message = "Pulsa Actualizar para consultar.") {
  clearBrowserOwnerReview();
  $("browser-request-selection").hidden = true;
  $("browser-request-entry-hint").textContent = "";
  $("browser-request-entry").replaceChildren(new Option("Elige una entrada", ""));
  $("browser-request-prepare").disabled = true;
  browserRequestId = null;
  $("browser-request-details").replaceChildren();
  $("browser-request-status").textContent = message;
  $("browser-request-reject").disabled = true;
}
$("browser-request-refresh").addEventListener("click", () => run(async () => {
  const epoch = browserInboxEpoch;
  clearBrowserRequest("Consultando…");
  await call({ action: "cancel_browser_review" });
  const reply = await call({ action: "pending_browser_request" });
  if (epoch !== browserInboxEpoch || !$("browser-pairing-dialog").open || !summary) return;
  if (reply.kind !== "browser_request") throw new Error("Respuesta de solicitud no válida.");
  if (!reply.value) { clearBrowserRequest("No hay solicitudes pendientes."); return; }
  browserRequestId = reply.value.id;
  const page = reply.value.page;
  for (const entry of summary.entries) {
    try {
      const url = new URL(entry.url);
      if (url.protocol === "https:" && !url.username && !url.password && !url.hash && url.origin === page.origin) {
        $("browser-request-entry").append(new Option(`${entry.title} · ${entry.username || "Sin usuario"}`, String(entry.id)));
      }
    } catch { /* An invalid entry URL is never a browser-fill candidate. */ }
  }
  $("browser-request-selection").hidden = false;
  $("browser-request-entry-hint").textContent = $("browser-request-entry").options.length > 1
    ? "Elige una cuenta del mismo sitio. Revisarla todavía no autoriza la entrega."
    : "No hay entradas activas de esta bóveda con el mismo origen HTTPS.";
  for (const [label, value] of [["Sitio", page.origin], ["Destino del formulario", page.form.action], ["Método", page.form.method.toUpperCase()], ["Documento", page.documentId]]) {
    const term = document.createElement("dt"), detail = document.createElement("dd");
    term.textContent = label; detail.textContent = value;
    $("browser-request-details").append(term, detail);
  }
  $("browser-request-status").textContent = "Solicitud pendiente. Actualiza para comprobar su vigencia.";
}));
$("browser-request-entry").addEventListener("change", () => {
  browserInboxEpoch++;
  clearBrowserOwnerReview();
  run(async () => { await call({ action: "cancel_browser_review" }); });
});
$("browser-request-prepare").addEventListener("click", () => run(async () => {
  const requestId = browserRequestId, selection = $("browser-request-entry").value;
  const entryId = Number(selection), epoch = browserInboxEpoch;
  clearBrowserOwnerReview();
  if (!requestId || !selection || !Number.isSafeInteger(entryId)) return;
  const reply = await call({ action: "prepare_browser_request", request_id: requestId, entry_id: entryId });
  if (epoch !== browserInboxEpoch || !$("browser-pairing-dialog").open || !summary || browserRequestId !== requestId) {
    await call({ action: "cancel_browser_review" }); return;
  }
  if (reply.kind !== "browser_owner_review" || reply.value.request.id !== requestId || reply.value.entry.id !== entryId ||
      typeof reply.value.approval_id !== "string" || !/^[0-9a-f]{32}$/.test(reply.value.approval_id)) {
    await call({ action: "cancel_browser_review" }); throw new Error("Revisión de solicitud no válida.");
  }
  const review = reply.value;
  browserApprovalId = review.approval_id;
  for (const [label, value] of [["Entrada", review.entry.title], ["Usuario", review.entry.username || "Sin usuario"],
    ["URL guardada", review.entry.url], ["Sitio solicitado", review.request.page.origin],
    ["Destino del formulario", review.request.page.form.action], ["Revisión de bóveda", String(review.revision)]]) {
    const term = document.createElement("dt"), detail = document.createElement("dd");
    term.textContent = label; detail.textContent = value;
    $("browser-owner-details").append(term, detail);
  }
  $("browser-owner-review").hidden = false;
  $("browser-owner-heading").tabIndex = -1;
  $("browser-owner-heading").focus();
}));
$("browser-owner-confirmed").addEventListener("change", () => {
  $("browser-owner-approve").disabled = busy || !browserApprovalId || browserApproved || !$("browser-owner-confirmed").checked;
});
$("browser-owner-approve").addEventListener("click", () => run(async () => {
  if (!browserRequestId || !browserApprovalId || !$("browser-owner-confirmed").checked) return;
  const requestId = browserRequestId, approvalId = browserApprovalId, epoch = browserInboxEpoch;
  browserApprovalId = null;
  $("browser-owner-confirmed").disabled = true;
  $("browser-request-entry").disabled = true;
  try {
    const reply = await call({ action: "approve_browser_request", request_id: requestId, approval_id: approvalId, confirmed: true });
    if (epoch !== browserInboxEpoch || !$("browser-pairing-dialog").open || browserRequestId !== requestId || !summary) {
      await call({ action: "cancel_browser_review" }); return;
    }
    if (reply.kind !== "browser_approved" || reply.value.request_id !== requestId) throw new Error("Respuesta de aprobación no válida.");
    browserApproved = true;
    $("browser-owner-confirmed").checked = false;
    $("browser-owner-confirmed").disabled = true;
    $("browser-owner-state").textContent = "Autorización registrada. Recoge desde la ventana de revisión antes de que caduque; esto no confirma una entrega.";
  } catch (error) {
    clearBrowserOwnerReview();
    try { await call({ action: "cancel_browser_review" }); }
    catch { throw new Error("No se confirmó la cancelación de la aprobación. Bloquea la bóveda antes de continuar."); }
    throw error;
  } finally {
    $("browser-request-entry").disabled = false;
  }
}));
$("browser-request-reject").addEventListener("click", () => run(async () => {
  if (!browserRequestId) return;
  const epoch = browserInboxEpoch, id = browserRequestId;
  clearBrowserRequest("Rechazando…");
  const reply = await call({ action: "cancel_browser_request", id });
  if (epoch !== browserInboxEpoch || !$("browser-pairing-dialog").open || !summary) return;
  if (reply.kind !== "browser_request_cancelled") throw new Error("Respuesta de cancelación no válida.");
  clearBrowserRequest(reply.value.cancelled ? "Solicitud rechazada." : "La solicitud ya no está pendiente. Actualiza para consultar.");
}));

$("browser-pairing").addEventListener("click", () => $("browser-pairing-dialog").showModal());
$("show-browser-pairing").addEventListener("change", event => {
  $("browser-pairing-package").type = event.target.checked ? "text" : "password";
});
$("browser-pairing-dialog").addEventListener("close", () => {
  browserInboxEpoch++;
  clearBrowserRequest();
  $("browser-request-inbox").hidden = true;
  $("browser-pairing-package").value = "";
  $("browser-pairing-package").type = "password";
  $("show-browser-pairing").checked = false;
  $("browser-pairing-form").reset();
  $("browser-pairing-form").hidden = false;
  $("browser-pairing-result").hidden = true;
  if (invoke) invoke("dispatch", { request: { action: "stop_browser_pairing" } }).catch(() => {
    $("status").textContent = "No se confirmó la revocación. Bloquea la bóveda antes de continuar.";
  });
});
$("browser-pairing-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  const request = { action: "start_browser_pairing", extension_id: fields.get("extension_id"), confirmed: fields.has("confirmed") };
  run(async () => {
    const reply = await call(request);
    if (reply.kind !== "browser_pairing") return;
    if (!$("browser-pairing-dialog").open) {
      await call({ action: "stop_browser_pairing" });
      return;
    }
    $("browser-pairing-package").value = reply.value.value;
    $("browser-pairing-form").hidden = true;
    $("browser-pairing-result").hidden = false;
    $("browser-request-inbox").hidden = false;
    $("browser-pairing-package").focus();
  });
});

function clearSecret() {
  $("secret").value = "";
  $("secret").type = "password";
  $("show-secret").checked = false;
  $("changed").checked = false;
  $("confirm").disabled = true;
}

function render() {
  $("locked").hidden = !!summary;
  $("workspace").hidden = !summary;
  $("lock").hidden = !summary;
  $("backup").hidden = !summary;
  $("audit").hidden = !summary;
  $("audit-exposure").hidden = !summary;
  $("restore-backup").hidden = !!summary || suspended;
  $("conflict-copy").disabled = !summary?.has_sync_checkpoint;
  $("compare-copy").disabled = !summary?.has_sync_checkpoint;
  $("resolve-copy").disabled = !summary?.has_sync_checkpoint;
  $("import-json").hidden = suspended;
  $("read-share").hidden = suspended;
  $("verify-backup").hidden = suspended;
  $("devices").hidden = suspended;
  $("create-vault").hidden = suspended;
  $("discard-suspended").hidden = !suspended;
  $("open-vault").textContent = suspended ? "Reanudar sesión" : "Abrir bóveda";
  $("idle-hint").textContent = suspended ? "Sesión protegida por inactividad. Introduce la frase maestra de esta bóveda. Los cambios sin guardar siguen en memoria cifrada y se pierden si cierras el proceso." : "Bloqueo automático tras 5 minutos sin interacción. Guarda una copia antes de cerrar la aplicación.";
  $("entries").replaceChildren();
  const entries = summary?.entries ?? [];
  if (!entries.some(entry => entry.id === selected)) selected = entries[0]?.id ?? null;
  const query = $("search").value.toLocaleLowerCase();
  for (const entry of entries.filter(entry => `${entry.title} ${entry.username} ${entry.location.join(" ")}`.toLocaleLowerCase().includes(query))) {
    const button = document.createElement("button");
    button.className = "entry";
    button.setAttribute("aria-pressed", String(entry.id === selected));
    button.append(document.createTextNode(entry.title));
    const user = document.createElement("small");
    user.textContent = entry.username || "Sin usuario";
    button.append(user);
    button.addEventListener("click", () => { if (!busy) { selected = entry.id; render(); } });
    $("entries").append(button);
  }
  if (!$("entries").children.length) $("entries").textContent = !summary ? "" : entries.length ? "Sin coincidencias." : "Tu bóveda está vacía. Añade una credencial ficticia.";
  $("count").textContent = String(entries.length);
  const current = entries.find(entry => entry.id === selected);
  $("title").textContent = current?.title ?? "Selecciona una entrada";
  $("user").textContent = current?.username || "—";
  $("url").textContent = current?.url || "—";
  $("location").textContent = current?.location.join(" / ") || "—";
  $("totp-status").textContent = current?.totp ? "Configurado" : "Sin configurar";
  $("totp-code").disabled = !current?.totp;
  $("totp-config").disabled = !current;
  for (const id of ["reveal", "generate", "replacement", "history", "export-share", "edit", "move", "remove"]) $(id).disabled = !current;
  const trash = summary?.trash ?? [];
  $("trash").textContent = `Papelera (${trash.length})`;
  $("trash-entries").replaceChildren();
  for (const entry of trash) {
    const button = document.createElement("button");
    button.className = "entry";
    button.textContent = `Restaurar: ${entry.title}`;
    button.addEventListener("click", () => run(async () => {
      await call({ action: "restore", id: entry.id });
      selected = entry.id; render();
    }));
    $("trash-entries").append(button);
  }
  if (!trash.length) $("trash-entries").textContent = summary ? "La papelera está vacía." : "";
  $("status").textContent = summary ? `Revisión ${summary.revision} · ${summary.dirty ? "Cambios sin guardar" : "Archivo guardado"}` : "Bóveda bloqueada";
}

async function call(request) {
  if (!invoke) throw new Error("Abre esta interfaz desde la aplicación Tauri. Este navegador no tiene acceso al motor.");
  const reply = await invoke("dispatch", { request });
  if (reply.kind === "suspended") {
    protectView();
    throw new Error("Sesión protegida por inactividad. Introduce la frase maestra para reanudar.");
  }
  if (reply.kind === "privacy_expired") {
    protectView(false);
    throw new Error("Vista cerrada por inactividad. Abre de nuevo la copia compartida si la necesitas.");
  }
  if (reply.kind === "summary") { suspended = false; summary = reply.value; render(); }
  if (reply.kind === "accessed") {
    suspended = false; summary = reply.value.summary; selected = null; render();
    $("status").textContent = `${reply.value.created ? "Bóveda creada y verificada" : "Bóveda abierta"}: ${reply.value.path}`;
  }
  if (reply.kind === "downloaded") {
    summary = reply.value.summary; selected = null; render();
    const report = reply.value.report;
    $("status").textContent += report.created_copy ? ` · Copia remota guardada: ${report.remote_revision}` : " · Sin cambios remotos; no se creó archivo";
    if (report.more) $("status").textContent += " · Quedan revisiones por descargar; repite la descarga";
  }
  if (reply.kind === "uploaded") {
    summary = reply.value.summary; selected = null; render();
    $("status").textContent += ` · Envío confirmado y copia local guardada: ${reply.value.remote_revision}`;
  }
  if (reply.kind === "device_managed") {
    render(); $("status").textContent += ` · Dispositivo ${request.device_id}: ${reply.value.revoked ? "revocado" : "autorizado"} en el servidor`;
  }
  if (reply.kind === "conflict_copy") {
    render();
    $("status").textContent += reply.value.created_copy ? ` · Copia remota separada guardada: ${reply.value.remote_revision}; bóveda abierta conservada` : " · Sin revisiones posteriores al checkpoint; no se creó archivo";
    if (reply.value.more) $("status").textContent += " · La copia es parcial; quedan revisiones remotas";
  }
  if (reply.kind === "compared") { render(); $("status").textContent += " · Comparación de solo lectura preparada"; }
  if (reply.kind === "resolution_prepared") { render(); $("status").textContent += " · Resolución preparada; todavía sin aplicar"; }
  if (reply.kind === "resolved") {
    resolutionId = null; summary = reply.value; selected = null; render();
    $("status").textContent += " · Respaldo y resultado guardados. Falta enviar la resolución al servidor";
  }
  if (reply.kind === "imported") {
    summary = reply.value.summary; selected = null; $("search").value = ""; render();
    const report = reply.value.report;
    $("status").textContent += ` · Importadas: ${report.imported}; omitidas: ${report.skipped}; TOTP: ${report.totp_imported}; TOTP por revisar: ${report.totp_skipped}`;
  }
  if (reply.kind === "backed_up") { summary = reply.value; render(); $("status").textContent += " · Respaldo cifrado creado"; }
  if (reply.kind === "verified") { render(); $("status").textContent += " · Respaldo autenticado"; }
  if (reply.kind === "cancelled") {
    render();
    if (request.action === "create") $("status").textContent = "Creación cancelada. No se creó ningún archivo.";
    if (request.action === "open") $("status").textContent = "Apertura cancelada. No se abrió ninguna bóveda.";
  }
  if (reply.kind === "locked") {
    suspended = false;
    summary = null; selected = null; proposal = false;
    for (const dialog of document.querySelectorAll("dialog")) dialog.close();
    for (const input of document.querySelectorAll("input")) if (input.type !== "checkbox") input.value = "";
    clearSecret(); render(); $("master").focus();
  }
  return reply;
}

async function run(operation) {
  if (busy) return;
  busy = true;
  const buttons = [...document.querySelectorAll("button")].map(button => [button, button.disabled]);
  const dialog = document.querySelector("dialog[open]");
  if (dialog) {
    dialog.setAttribute("aria-busy", "true");
    dialog.querySelector(".form-error").textContent = "";
    dialog.querySelector(".form-progress").textContent = "Procesando…";
  }
  for (const [button] of buttons) button.disabled = true;
  $("status").textContent = "Procesando…";
  try { await operation(); }
  catch (error) {
    const message = String(error?.message ?? error);
    $("status").textContent = message;
    const active = document.querySelector("dialog[open] .form-error");
    if (active) active.textContent = message;
  }
  finally {
    busy = false;
    if (dialog) { dialog.removeAttribute("aria-busy"); dialog.querySelector(".form-progress").textContent = ""; }
    for (const [button, wasDisabled] of buttons) if (button.isConnected) button.disabled = wasDisabled;
    $("conflict-copy").disabled = !summary?.has_sync_checkpoint;
    $("compare-copy").disabled = !summary?.has_sync_checkpoint;
    $("resolve-copy").disabled = !summary?.has_sync_checkpoint;
    updateResolutionAvailability();
    $("browser-request-reject").disabled = !browserRequestId;
    $("browser-request-prepare").disabled = !browserRequestId || !$("browser-request-entry").value;
    $("browser-owner-approve").disabled = !browserApprovalId || browserApproved || !$("browser-owner-confirmed").checked;
    $("remote-share-revoke").disabled = !$("remote-share-confirm").checked;
    const hasSelection = !!summary?.entries.some(entry => entry.id === selected);
    for (const id of ["reveal", "generate", "replacement", "history", "export-share", "edit", "move", "remove"]) $(id).disabled = !hasSelection;
    $("totp-code").disabled = !summary?.entries.find(entry => entry.id === selected)?.totp;
    $("totp-config").disabled = !hasSelection;
    $("confirm").disabled = !$("changed").checked;
    if ($("status").textContent === "Procesando…") render();
  }
}

$("access").addEventListener("submit", event => {
  event.preventDefault();
  const action = suspended ? "resume" : event.submitter?.value || "open";
  const master = $("master").value;
  const error = EyraxAccess.masterError(master);
  if (error) {
    $("access-error").textContent = error; $("access-error").hidden = false;
    $("master").setAttribute("aria-invalid", "true"); $("master").focus();
    return;
  }
  $("access-error").textContent = ""; $("access-error").hidden = true;
  $("master").removeAttribute("aria-invalid");
  $("master").value = "";
  run(() => call({ action, master }));
});
$("master").addEventListener("input", () => {
  $("access-error").textContent = ""; $("access-error").hidden = true;
  $("master").removeAttribute("aria-invalid");
});
$("search").addEventListener("input", render);
function openComparison(resolve) {
  preparingResolution = resolve;
  $("comparison-title").textContent = resolve ? "Preparar resolución manual" : "Comparar copia cifrada";
  $("comparison-mode-hint").textContent = resolve ? "Usa una copia descargada del servicio esperado, sin cambios posteriores a su checkpoint. Los checkpoints son metadatos: no acreditan por sí solos origen ni vigencia en el servidor. Se elegirá una entrada completa por ID. La copia descifrada permanece en Rust hasta cancelar, aplicar o bloquear." : "Solo revisión: no aplica cambios ni conserva la copia descifrada.";
  $("comparison-dialog").showModal();
}
$("compare-copy").addEventListener("click", () => openComparison(false));
$("resolve-copy").addEventListener("click", () => openComparison(true));
$("comparison-dialog").addEventListener("close", () => {
  const id = resolutionId; resolutionId = null;
  if (id && invoke) invoke("dispatch", { request: { action: "cancel_resolution", id } }).catch(() => {});
  $("resolution-controls").hidden = true; $("resolution-approved").checked = false;
  $("comparison-form").reset(); $("comparison-form").hidden = false; $("comparison-result").hidden = true;
  $("comparison-rows").replaceChildren(); $("comparison-summary").textContent = "";
  updateResolutionAvailability();
});
function comparisonSide(side) {
  if (!side) return "No está en este archivo.";
  return `${side.title}\n${side.username || "Sin usuario"}\n${side.url || "Sin URL"}\n${side.location.join(" / ")}\n${side.trashed ? "En papelera" : "Activa"}`;
}
function showComparison(report, resolving = false) {
  const differences = report.rows.filter(row => row.changed).length;
  $("comparison-summary").textContent = `${differences} de ${report.rows.length} IDs con diferencias. Revisión local ${report.local_revision}; copia ${report.copy_revision}. Checkpoint remoto local ${report.local_remote_revision}; copia ${report.copy_remote_revision}.${report.copy_has_local_changes ? " La copia tiene cambios posteriores a su checkpoint; puede no ser una revisión remota confirmada." : ""}`;
  $("comparison-rows").replaceChildren();
  for (const row of report.rows) {
    const section = document.createElement("section"); section.className = "comparison-row";
    const heading = document.createElement("h3");
    const state = !row.local ? "Solo en copia" : !row.copy ? "Solo en bóveda abierta" : !row.changed ? "Sin diferencias" : `Contenido distinto · Contraseña ${row.password_changed ? "distinta" : "igual"}`;
    heading.textContent = `ID ${row.id} · ${state}`; section.append(heading);
    const sides = document.createElement("div"); sides.className = "comparison-sides";
    for (const [label, side] of [["Bóveda abierta", row.local], ["Copia elegida", row.copy]]) {
      const column = document.createElement("div"); const title = document.createElement("h4"); title.textContent = label;
      const text = document.createElement("p"); text.textContent = comparisonSide(side); column.append(title, text); sides.append(column);
    }
    section.append(sides); $("comparison-rows").append(section);
    if (resolving) {
      const label = document.createElement("label"); label.textContent = `Elección para ID ${row.id}`;
      const select = document.createElement("select"); select.className = "resolution-choice"; select.dataset.id = String(row.id);
      const options = [];
      if (row.local && row.copy && row.changed) options.push(["", "Elige una opción"]);
      if (row.local) options.push(["local", "Conservar entrada local completa"]);
      if (row.copy) options.push(["copy", "Usar entrada completa de la copia"]);
      if (row.local && row.copy) options.push(["both", "Conservar ambas con IDs distintos"]);
      options.push(["omit", "Omitir del resultado; conserva los archivos originales"]);
      for (const [value, text] of options) { const option = document.createElement("option"); option.value = value; option.textContent = text; select.append(option); }
      if (!row.changed && row.copy) select.value = "copy";
      label.append(select); section.append(label);
      const approval = document.createElement("label"); approval.className = "check";
      const check = document.createElement("input"); check.type = "checkbox"; check.className = "resolution-password";
      approval.append(check, document.createTextNode("Ya cambié o verifiqué en el sitio la contraseña elegida de la copia.")); section.append(approval);
      function update() {
        const required = ["copy", "both"].includes(select.value) && !row.copy?.trashed && row.password_changed !== false;
        $("resolution-approved").checked = false;
        select.dataset.confirmRequired = String(required); approval.hidden = !required; check.checked = false; updateResolutionAvailability();
      }
      select.addEventListener("change", update); check.addEventListener("change", updateResolutionAvailability); update();
    }
  }
  $("resolution-controls").hidden = !resolving; $("resolution-approved").checked = false;
  $("comparison-form").hidden = true; $("comparison-result").hidden = false;
  $("comparison-summary").focus();
  updateResolutionAvailability();
}
$("comparison-form").addEventListener("submit", event => {
  event.preventDefault(); const master = event.currentTarget.elements.master.value; event.currentTarget.elements.master.value = "";
  run(async () => {
    const reply = await call({ action: preparingResolution ? "prepare_resolution" : "compare_snapshot", master });
    if (reply.kind === "resolution_prepared") {
      if (!$("comparison-dialog").open) { await invoke("dispatch", { request: { action: "cancel_resolution", id: reply.value.id } }); return; }
      resolutionId = reply.value.id; showComparison(reply.value.comparison, true);
    } else if (reply.kind === "compared" && $("comparison-dialog").open) showComparison(reply.value);
    else if (reply.kind === "cancelled") $("comparison-dialog").close();
  });
});
function updateResolutionAvailability() {
  const invalid = [...document.querySelectorAll(".resolution-choice")].some(select => !select.value || (select.dataset.confirmRequired === "true" && !select.closest("section").querySelector(".resolution-password").checked));
  $("resolution-apply").disabled = busy || !resolutionId || !$("resolution-approved").checked || invalid;
}
$("resolution-approved").addEventListener("change", updateResolutionAvailability);
$("resolution-apply").addEventListener("click", () => {
  if ($("resolution-apply").disabled) return;
  const choices = [...document.querySelectorAll(".resolution-choice")].map(select => ({ id: Number(select.dataset.id), side: select.value, password_confirmed: select.closest("section").querySelector(".resolution-password").checked }));
  const id = resolutionId;
  const confirmed = $("resolution-approved").checked;
  const controls = [...document.querySelectorAll("#comparison-result input, #comparison-result select")];
  for (const control of controls) control.disabled = true;
  run(async () => {
    try { const reply = await call({ action: "apply_resolution", id, choices, confirmed }); if (reply.kind === "resolved") $("comparison-dialog").close(); }
    finally { for (const control of controls) if (control.isConnected) control.disabled = false; }
  });
});
function updatePackageMode() {
  const transfer = $("package-form").elements.mode.value === "transfer";
  $("package-source").hidden = !transfer;
  for (const name of ["device_id", "code"]) $("package-form").elements.namedItem(name).disabled = !transfer;
  if (!transfer) $("package-form").elements.code.value = "";
  $("package-confirm-row").hidden = transfer;
  $("package-form").elements.confirmed.required = !transfer;
  $("package-form").elements.confirmed.checked = false;
  $("package-hint").textContent = transfer ? "Selecciona el paquete de origen y un destino nuevo. Conserva la misma clave y genera un código nuevo para el destinatario." : "Crear una clave nueva no recupera datos cifrados con otra clave. No se comprueba el servidor.";
}
$("packages").addEventListener("click", () => { updatePackageMode(); $("package-dialog").showModal(); });
$("package-form").elements.mode.addEventListener("change", updatePackageMode);
$("show-package-code").addEventListener("change", event => { $("package-code").type = event.target.checked ? "text" : "password"; });
$("package-dialog").addEventListener("close", () => {
  $("package-code").value = ""; $("package-code").type = "password"; $("show-package-code").checked = false;
  $("package-result").hidden = true; $("package-form").hidden = false; $("package-form").reset(); updatePackageMode();
});
$("package-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  const transfer = fields.get("mode") === "transfer";
  const request = transfer ? { action: "transfer_sync_package", vault_id: fields.get("vault_id"), device_id: fields.get("device_id"), target_device_id: fields.get("target_device_id"), code: fields.get("code") } : { action: "create_sync_package", vault_id: fields.get("vault_id"), device_id: fields.get("target_device_id"), confirmed: fields.has("confirmed") };
  $("package-form").elements.code.value = "";
  run(async () => {
    const reply = await call(request);
    if (reply.kind === "package_created") {
      $("package-form").hidden = true; $("package-result").hidden = false;
      $("package-code").value = reply.value.value; $("package-code").focus();
    } else if (reply.kind === "cancelled") $("package-dialog").close();
  });
});
function updateDeviceAction() {
  const revoke = $("device-form").elements.operation.value === "revoke";
  $("device-confirm-row").hidden = !revoke;
  $("device-form").elements.confirmed.required = revoke;
  if (!revoke) $("device-form").elements.confirmed.checked = false;
  $("device-submit").textContent = revoke ? "Revocar dispositivo" : "Autorizar dispositivo";
}
$("devices").addEventListener("click", () => { updateDeviceAction(); $("device-dialog").showModal(); });
$("device-form").elements.operation.addEventListener("change", updateDeviceAction);
$("device-dialog").addEventListener("close", () => { $("device-form").reset(); updateDeviceAction(); });
$("device-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  const request = { action: "manage_device", origin: fields.get("origin"), token: fields.get("token"), device_id: fields.get("device_id"), revoke: fields.get("operation") === "revoke", confirmed: fields.has("confirmed") };
  $("device-form").elements.token.value = "";
  run(async () => { await call(request); $("device-dialog").close(); });
});
function openSync(mode) {
  if (summary?.dirty && mode !== "download_conflict_copy") { $("status").textContent = "Guarda una copia antes de sincronizar."; return; }
  syncMode = mode;
  $("sync-title").textContent = mode === "upload" ? "Enviar copia cifrada" : "Descargar cambios cifrados";
  $("sync-hint").textContent = mode === "upload" ? "Conserva el archivo pendiente y la copia local guardada. Si falla el envío o su confirmación local, reintenta la misma operación antes de crear otra. El archivo pendiente no se elimina al confirmar." : "No envía cambios locales. Si la bóveda tiene revisiones locales sin sincronizar, la descarga se rechaza.";
  if (mode === "download_conflict_copy") {
    $("sync-title").textContent = "Guardar copia remota separada";
    $("sync-hint").textContent = "Permite conservar cambios locales pendientes. Requiere un checkpoint; guarda las revisiones remotas posteriores en otro archivo con tu frase maestra local. No cambia ni fusiona la bóveda abierta. Para revisar el archivo, conserva primero tu copia local.";
  }
  $("sync-retry-row").hidden = mode !== "upload";
  $("download-form").elements.retry.disabled = mode !== "upload";
  $("download-dialog").showModal();
}
$("download").addEventListener("click", () => openSync("download"));
$("upload").addEventListener("click", () => openSync("upload"));
$("conflict-copy").addEventListener("click", () => openSync("download_conflict_copy"));
$("download-dialog").addEventListener("close", () => $("download-form").reset());
$("download-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  const request = { action: syncMode, origin: fields.get("origin"), token: fields.get("token"), vault_id: fields.get("vault_id"), device_id: fields.get("device_id"), code: fields.get("code") };
  if (syncMode === "upload") request.retry = fields.has("retry");
  $("download-form").elements.token.value = "";
  $("download-form").elements.code.value = "";
  run(async () => { await call(request); $("download-dialog").close(); });
});
$("save").addEventListener("click", () => run(() => call({ action: "save" })));
async function audit(exposure) {
  const reply = await call({ action: exposure ? "audit_exposure" : "audit" });
  if (reply.kind !== "audit") return;
  $("audit-title").textContent = exposure ? "Coincidencias en catálogo local" : "Auditoría local";
  $("audit-scope").textContent = exposure ? "Resultado limitado al catálogo que elegiste. No se consultó un servicio externo." : "Comprueba longitud inferior a 15 caracteres y reutilización dentro de esta bóveda.";
  $("audit-count").textContent = reply.value.length ? `Entradas con hallazgos: ${reply.value.length}` : "Sin hallazgos con estas comprobaciones.";
  $("audit-entries").replaceChildren();
  for (const finding of reply.value) {
    const button = document.createElement("button");
    button.className = "entry";
    const reasons = [];
    if (finding.short) reasons.push("contraseña corta");
    if (finding.reused) reasons.push("contraseña reutilizada");
    if (finding.exposed) reasons.push("coincide con el catálogo");
    const entry = summary.entries.find(entry => entry.id === finding.id);
    button.textContent = `Entrada ${finding.id} · ${entry?.title || "Sin título"} · ${reasons.join(", ")}`;
    button.addEventListener("click", () => {
      selected = finding.id; $("search").value = "";
      $("audit-dialog").close(); render(); $("title").focus();
    });
    $("audit-entries").append(button);
  }
  $("audit-dialog").showModal();
}
$("audit").addEventListener("click", () => run(() => audit(false)));
$("audit-exposure").addEventListener("click", () => run(() => audit(true)));
$("audit-dialog").addEventListener("close", () => {
  $("audit-entries").replaceChildren(); $("audit-count").textContent = ""; $("audit-scope").textContent = "";
});
function resetRecovery() {
  $("recovery-form").reset();
  $("show-recovery").checked = false;
  for (const input of $("recovery-form").querySelectorAll("input[name]")) input.type = "password";
}
$("show-recovery").addEventListener("change", event => {
  for (const input of $("recovery-form").querySelectorAll("input[name]")) input.type = event.target.checked ? "text" : "password";
});
function openRecovery(mode) {
  recoveryMode = mode;
  resetRecovery();
  const restoring = mode === "restore_backup";
  const exporting = mode === "backup";
  $("recovery-title").textContent = restoring ? "Restaurar respaldo" : exporting ? "Exportar respaldo cifrado" : "Verificar respaldo";
  $("recovery-hint").textContent = restoring ? "Elige el respaldo y un archivo nuevo. Se abrirá solo después de autenticar la copia con tu nueva frase maestra." : exporting ? "Usa una frase independiente y consérvala en un lugar seguro. Este respaldo incluye los cambios actuales y no reemplaza Guardar copia." : "Comprueba la autenticidad del archivo sin modificar tu bóveda abierta.";
  $("recovery-repeat-row").hidden = !exporting;
  $("recovery-form").elements.namedItem("repeat").disabled = !exporting;
  $("new-master-rows").hidden = !restoring;
  for (const name of ["master", "masterRepeat"]) $("recovery-form").elements.namedItem(name).disabled = !restoring;
  $("recovery-dialog").showModal();
}
$("backup").addEventListener("click", () => openRecovery("backup"));
$("verify-backup").addEventListener("click", () => openRecovery("verify_backup"));
$("restore-backup").addEventListener("click", () => openRecovery("restore_backup"));
$("recovery-dialog").addEventListener("close", () => { resetRecovery(); recoveryMode = null; });
$("recovery-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  if ((recoveryMode === "backup" && fields.get("recovery") !== fields.get("repeat")) ||
      (recoveryMode === "restore_backup" && fields.get("master") !== fields.get("masterRepeat"))) {
    $("recovery-dialog").querySelector(".form-error").textContent = "Las frases repetidas deben coincidir.";
    return;
  }
  const request = { action: recoveryMode, recovery: fields.get("recovery") };
  if (recoveryMode === "restore_backup") request.master = fields.get("master");
  resetRecovery();
  run(async () => { await call(request); $("recovery-dialog").close(); });
});
$("lock").addEventListener("click", () => {
  if (summary?.dirty) $("discard-dialog").showModal();
  else run(() => call({ action: "lock", discard: false }));
});
$("keep").addEventListener("click", () => $("discard-dialog").close());
$("discard").addEventListener("click", () => run(() => call({ action: "lock", discard: true })));
$("discard-suspended").addEventListener("click", () => $("discard-dialog").showModal());
$("new").addEventListener("click", () => $("add-dialog").showModal());
$("import-json").addEventListener("click", () => {
  if (summary?.dirty) { $("status").textContent = "Guarda una copia o bloquea la bóveda antes de importar."; return; }
  $("import-dialog").showModal();
});
$("import-dialog").addEventListener("close", () => $("import-form").reset());
$("import-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  if (fields.get("master") !== fields.get("repeat")) {
    $("import-dialog").querySelector(".form-error").textContent = "Las frases maestras deben coincidir.";
    return;
  }
  const master = fields.get("master"); $("import-form").reset();
  run(async () => { await call({ action: "import_json", master }); $("import-dialog").close(); });
});
$("export-share").addEventListener("click", () => {
  $("share-target").textContent = summary.entries.find(entry => entry.id === selected).title;
  $("share-export-dialog").showModal();
});
$("share-create").addEventListener("click", () => run(async () => {
  const reply = await call({ action: "export_share", id: selected });
  if (reply.kind !== "secret") return;
  $("share-code").value = reply.value.value;
  $("share-code-result").hidden = false;
  $("share-create").hidden = true;
}));
$("show-share-code").addEventListener("change", event => { $("share-code").type = event.target.checked ? "text" : "password"; });
$("share-export-dialog").addEventListener("close", () => {
  $("share-target").textContent = ""; $("share-code").value = ""; $("share-code").type = "password";
  $("show-share-code").checked = false; $("share-code-result").hidden = true; $("share-create").hidden = false;
});
$("read-share").addEventListener("click", () => $("read-share-dialog").showModal());
let remoteShareGeneration = 0;
$("remote-share-open").addEventListener("click", () => {
  $("read-share-dialog").close();
  $("remote-share-dialog").showModal();
});
$("remote-share-confirm").addEventListener("change", event => {
  $("remote-share-revoke").disabled = busy || !event.target.checked;
});
$("remote-share-dialog").addEventListener("close", () => {
  remoteShareGeneration++;
  $("remote-share-form").reset();
  $("remote-share-revoke").disabled = true;
});
function remoteShareRequest(revoke) {
  const form = $("remote-share-form");
  if (busy || !form.reportValidity() || (revoke && !$("remote-share-confirm").checked)) return;
  const data = new FormData(form);
  const request = { action: revoke ? "revoke_remote_share" : "read_remote_share", origin: data.get("origin"), token: data.get("token"), share_id: data.get("share_id") };
  if (revoke) request.confirmed = true;
  else {
    request.code = data.get("code");
    if (!/^[0-9a-fA-F]{64}$/.test(request.code)) {
      $("remote-share-dialog").querySelector(".form-error").textContent = "Introduce el código de 64 caracteres hexadecimales para leer.";
      return;
    }
  }
  const generation = remoteShareGeneration;
  form.elements.namedItem("token").value = "";
  form.elements.namedItem("code").value = "";
  run(async () => {
    let reply;
    try {
      reply = await call(request);
      if (generation !== remoteShareGeneration || !$("remote-share-dialog").open) return;
      if (reply.kind === "shared") {
        $("remote-share-dialog").close();
        $("shared-title").textContent = reply.value.title;
        $("shared-user").textContent = reply.value.username;
        $("shared-url").textContent = reply.value.url;
        $("shared-password").value = reply.value.password;
        $("shared-view-dialog").showModal();
      } else if (reply.kind === "share_revoked") {
        $("remote-share-dialog").close();
        $("status").textContent = "Invitación revocada. Las copias ya recibidas pueden conservarse.";
      }
    } finally {
      request.token = ""; if ("code" in request) request.code = "";
      if (reply?.kind === "shared") reply.value.password = "";
    }
  });
}
$("remote-share-form").addEventListener("submit", event => { event.preventDefault(); remoteShareRequest(false); });
$("remote-share-revoke").addEventListener("click", () => remoteShareRequest(true));
let publicationGeneration = 0;
$("publish-share-open").addEventListener("click", () => {
  $("remote-share-dialog").close();
  const form = $("publish-share-form");
  form.elements.namedItem("share_id").value = crypto.randomUUID();
  const expiry = new Date(Date.now()+3600000);
  expiry.setMinutes(expiry.getMinutes()-expiry.getTimezoneOffset());
  form.elements.namedItem("expires_at").value = expiry.toISOString().slice(0,16);
  $("publish-share-dialog").showModal();
});
$("publish-share-dialog").addEventListener("close", () => {
  publicationGeneration++;
  $("publish-share-form").reset();
});
$("publish-share-form").addEventListener("submit", event => {
  event.preventDefault();
  if (busy || !$("publish-share-confirm").checked) return;
  const data = new FormData(event.currentTarget);
  const expiry = new Date(data.get("expires_at"));
  if (!Number.isFinite(expiry.getTime()) || expiry.getTime() <= Date.now() || expiry.getTime() > Date.now()+7*86400000) {
    $("publish-share-dialog").querySelector(".form-error").textContent = "El vencimiento debe estar en el futuro y dentro de 7 días.";
    return;
  }
  const request = { action:"publish_remote_share", confirmed:true, expires_at:expiry.toISOString() };
  for (const name of ["origin","token","share_id","vault_id","recipient","code"]) request[name]=data.get(name);
  const generation=publicationGeneration;
  event.currentTarget.elements.namedItem("token").value="";
  event.currentTarget.elements.namedItem("code").value="";
  run(async () => {
    try {
      const reply=await call(request);
      if (generation!==publicationGeneration || !$("publish-share-dialog").open) return;
      if (reply.kind==="share_published") {
        $("publish-share-dialog").close();
        $("status").textContent="Invitación publicada. Entrega el código al destinatario por un canal separado.";
      }
    } finally { request.token=""; request.code=""; }
  });
});
$("read-share-dialog").addEventListener("close", () => $("read-share-form").reset());
$("read-share-form").addEventListener("submit", event => {
  event.preventDefault();
  const code = new FormData(event.currentTarget).get("code");
  $("read-share-form").reset();
  run(async () => {
    const reply = await call({ action: "read_share", code });
    if (reply.kind !== "shared") return;
    $("read-share-dialog").close();
    $("shared-title").textContent = reply.value.title;
    $("shared-user").textContent = reply.value.username;
    $("shared-url").textContent = reply.value.url;
    $("shared-password").value = reply.value.password;
    $("shared-view-dialog").showModal();
  });
});
$("show-shared-password").addEventListener("change", event => { $("shared-password").type = event.target.checked ? "text" : "password"; });
$("shared-view-dialog").addEventListener("close", () => {
  for (const id of ["shared-title", "shared-user", "shared-url"]) $(id).textContent = "";
  $("shared-password").value = ""; $("shared-password").type = "password"; $("show-shared-password").checked = false;
});
function resetTotpForm() {
  $("totp-form").reset();
  $("totp-form").elements.namedItem("seed").type = "password";
}
$("totp-config").addEventListener("click", () => {
  resetTotpForm();
  const configured = summary.entries.find(entry => entry.id === selected).totp;
  $("totp-config-title").textContent = configured ? "Sustituir configuración TOTP" : "Configurar TOTP";
  $("totp-remove").hidden = !configured;
  $("totp-config-dialog").showModal();
});
$("show-totp-seed").addEventListener("change", event => { $("totp-form").elements.namedItem("seed").type = event.target.checked ? "text" : "password"; });
$("totp-config-dialog").addEventListener("close", resetTotpForm);
$("totp-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = Object.fromEntries(new FormData(event.currentTarget));
  resetTotpForm();
  run(async () => { await call({ action: "configure_totp", id: selected, ...fields }); $("totp-config-dialog").close(); });
});
let totpUriEpoch = 0;
let totpUriEntry = null;
let reviewedTotpUri = "";
function invalidateTotpUriReview() {
  totpUriEpoch++;
  reviewedTotpUri = "";
  $("totp-uri-confirmed").checked = false;
  $("totp-uri-confirmed").disabled = true;
  $("totp-uri-save").disabled = true;
  $("totp-uri-details").replaceChildren();
  $("totp-uri-details").hidden = true;
  $("totp-uri-source").textContent = "";
}
function updateTotpUriApproval() {
  $("totp-uri-save").disabled = busy || !reviewedTotpUri || reviewedTotpUri !== $("totp-uri").value || !$("totp-uri-confirmed").checked;
}
$("totp-uri-open").addEventListener("click", () => {
  const entry = summary?.entries.find(entry => entry.id === selected);
  if (!entry) return;
  $("totp-config-dialog").close();
  invalidateTotpUriReview();
  totpUriEntry = entry.id;
  $("totp-uri-target").textContent = `Entrada: ${entry.title} · ${entry.username || "Sin usuario"}`;
  $("totp-uri-dialog").showModal();
  $("totp-uri").focus();
});
$("totp-uri-dialog").addEventListener("close", () => {
  invalidateTotpUriReview(); totpUriEntry = null;
  $("totp-uri-form").reset(); $("totp-uri-target").textContent = "";
});
$("totp-uri").addEventListener("input", invalidateTotpUriReview);
$("totp-uri-confirmed").addEventListener("change", updateTotpUriApproval);
$("totp-uri-qr").addEventListener("click", () => {
  invalidateTotpUriReview();
  const epoch = totpUriEpoch;
  const request = { action: "read_totp_qr", id: totpUriEntry };
  run(async () => {
    let reply;
    try {
      reply = await call(request);
      if (epoch !== totpUriEpoch || !$("totp-uri-dialog").open) return;
      if (reply.kind === "cancelled") { $("totp-uri-source").textContent = "Selección cancelada. No se guardó ninguna configuración."; return; }
      if (reply.kind !== "totp_qr") throw new Error("No se pudo leer el QR TOTP.");
      $("totp-uri").value = reply.value.value;
      $("totp-uri-source").textContent = "PNG leído en este equipo. Pulsa Revisar configuración antes de guardar.";
      $("totp-uri-review").focus();
    } finally { if (reply?.kind === "totp_qr") reply.value.value = ""; }
  }).then(updateTotpUriApproval);
});
$("totp-uri-review").addEventListener("click", () => {
  invalidateTotpUriReview();
  const epoch = totpUriEpoch;
  const request = { action: "review_totp_uri", id: totpUriEntry, uri: $("totp-uri").value };
  run(async () => {
    try {
      const reply = await call(request);
      if (epoch !== totpUriEpoch || !$("totp-uri-dialog").open || request.uri !== $("totp-uri").value) return;
      if (reply.kind !== "totp_uri_review") throw new Error("No se pudo revisar la configuración TOTP.");
      const review = reply.value;
      for (const [label, value] of [["Cuenta", review.account], ["Proveedor", review.issuer || "No indicado: compruébalo en el sitio"], ["Algoritmo", review.algorithm], ["Dígitos", review.digits], ["Periodo", `${review.period} segundos`]]) {
        const term = document.createElement("dt"), detail = document.createElement("dd");
        term.textContent = label; detail.textContent = String(value);
        $("totp-uri-details").append(term, detail);
      }
      reviewedTotpUri = request.uri;
      $("totp-uri-details").hidden = false;
      $("totp-uri-confirmed").disabled = false;
      $("totp-uri-confirmed").focus();
    } finally { request.uri = ""; }
  }).then(updateTotpUriApproval);
});
$("totp-uri-form").addEventListener("submit", event => {
  event.preventDefault();
  if (!reviewedTotpUri || reviewedTotpUri !== $("totp-uri").value || !$("totp-uri-confirmed").checked) return;
  const request = { action: "configure_totp_uri", id: totpUriEntry, uri: reviewedTotpUri, confirmed: true };
  run(async () => {
    try { await call(request); $("totp-uri-dialog").close(); }
    finally { request.uri = ""; }
  }).then(updateTotpUriApproval);
});
function clearTotpCode() {
  clearInterval(totpTimer); totpTimer = null;
  $("totp-value").value = "";
  $("totp-value").type = "password";
  $("show-totp-code").checked = false;
  $("totp-time").textContent = "";
  $("totp-expired").textContent = "";
}
async function fetchTotp() {
  const reply = await call({ action: "totp_code", id: selected });
  clearTotpCode();
  $("totp-value").value = reply.value.value;
  $("totp-code-title").textContent = "Código TOTP · " + summary.entries.find(entry => entry.id === selected).title;
  const tick = () => {
    const remaining = Math.max(0, Math.ceil((reply.value.expires_at * 1000 - Date.now()) / 1000));
    if (!remaining) {
      clearTotpCode();
      $("totp-expired").textContent = "El código venció. Solicita uno nuevo.";
    } else $("totp-time").textContent = `Vence en ${remaining} s`;
  };
  totpTimer = setInterval(tick, 250); tick();
  if (!$("totp-code-dialog").open) $("totp-code-dialog").showModal();
}
$("totp-code").addEventListener("click", () => run(fetchTotp));
$("totp-refresh").addEventListener("click", () => run(fetchTotp));
$("show-totp-code").addEventListener("change", event => { $("totp-value").type = event.target.checked ? "text" : "password"; });
$("totp-code-dialog").addEventListener("close", () => { clearTotpCode(); $("totp-code-title").textContent = "Código TOTP"; });
$("totp-remove").addEventListener("click", () => { $("totp-config-dialog").close(); $("totp-remove-dialog").showModal(); });
$("totp-confirm-remove").addEventListener("click", () => run(async () => { await call({ action: "remove_totp", id: selected }); $("totp-remove-dialog").close(); }));
$("replacement").addEventListener("click", () => $("replacement-dialog").showModal());
$("replacement-dialog").addEventListener("close", () => $("replacement-form").reset());
$("replacement-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  if (fields.get("password") !== fields.get("repeat")) {
    $("replacement-dialog").querySelector(".form-error").textContent = "Las contraseñas deben coincidir.";
    return;
  }
  const request = { action: "replacement", id: selected, password: fields.get("password") };
  $("replacement-form").reset();
  run(async () => {
    const reply = await call(request);
    $("replacement-dialog").close();
    showSecret(reply.value.value, true, undefined, "replacement");
  });
});
$("history").addEventListener("click", () => run(async () => {
  const reply = await call({ action: "history", id: selected });
  $("history-entries").replaceChildren();
  for (const revision of reply.value.slice().reverse()) {
    const button = document.createElement("button");
    button.className = "entry";
    button.textContent = `Revisar revisión ${revision}`;
    button.addEventListener("click", () => run(async () => {
      const preview = await call({ action: "history_proposal", id: selected, revision });
      $("history-dialog").close();
      showSecret(preview.value.value, true, "Revisa la contraseña anterior", "history");
    }));
    $("history-entries").append(button);
  }
  if (!reply.value.length) $("history-entries").textContent = "Todavía no hay contraseñas anteriores.";
  $("history-dialog").showModal();
}));
$("history-dialog").addEventListener("close", () => $("history-entries").replaceChildren());
$("trash").addEventListener("click", () => $("trash-dialog").showModal());
$("edit").addEventListener("click", () => {
  const entry = summary.entries.find(entry => entry.id === selected);
  const fields = $("edit-form").elements;
  fields.namedItem("title").value = entry.title;
  fields.namedItem("user").value = entry.username;
  fields.namedItem("url").value = entry.url;
  $("edit-dialog").showModal();
});
$("edit-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  run(async () => {
    await call({ action: "edit", id: selected, details: [fields.get("title"), fields.get("user"), fields.get("url")] });
    $("edit-dialog").close();
  });
});
$("move").addEventListener("click", () => {
  const entry = summary.entries.find(entry => entry.id === selected);
  ["category", "group", "subgroup"].forEach((name, index) => { $("move-form").elements.namedItem(name).value = entry.location[index]; });
  $("move-dialog").showModal();
});
$("move-form").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  run(async () => {
    await call({ action: "move", id: selected, location: [fields.get("category"), fields.get("group"), fields.get("subgroup")] });
    $("move-dialog").close();
  });
});
$("remove").addEventListener("click", () => {
  $("remove-title").textContent = summary.entries.find(entry => entry.id === selected).title;
  $("remove-dialog").showModal();
});
$("remove-dialog").addEventListener("close", () => { $("remove-title").textContent = ""; });
$("confirm-remove").addEventListener("click", () => run(async () => { await call({ action: "remove", id: selected }); $("remove-dialog").close(); }));
for (const [dialog, form] of [["edit-dialog", "edit-form"], ["move-dialog", "move-form"]]) $(dialog).addEventListener("close", () => $(form).reset());
for (const button of document.querySelectorAll("[data-close]")) button.addEventListener("click", () => $(button.dataset.close).close());
$("add-dialog").addEventListener("close", () => $("add").reset());
$("add").addEventListener("submit", event => {
  event.preventDefault();
  const fields = Object.fromEntries(new FormData(event.currentTarget));
  $("add").reset();
  run(async () => { await call({ action: "add", ...fields }); $("add-dialog").close(); });
});

function showSecret(value, isProposal, title, returnFocus) {
  clearSecret(); proposal = isProposal;
  secretReturnFocus = returnFocus || (isProposal ? "generate" : "reveal");
  $("secret").value = value;
  $("secret-title").textContent = title || (isProposal ? "Revisa la propuesta" : "Contraseña vigente");
  $("approval").hidden = !isProposal;
  $("confirm").hidden = !isProposal;
  $("cancel-secret").textContent = isProposal ? "Descartar propuesta" : "Cerrar";
  $("secret-dialog").showModal();
  $("cancel-secret").focus();
}
$("reveal").addEventListener("click", () => run(async () => {
  const reply = await call({ action: "reveal", id: selected });
  showSecret(reply.value.value, false);
}));
$("generate").addEventListener("click", () => {
  const policy = summary.entries.find(entry => entry.id === selected).policy;
  $("propose").elements.namedItem("length").value = policy.length;
  $("propose").elements.symbols.checked = policy.symbols;
  $("generate-dialog").showModal();
});
$("propose").addEventListener("submit", event => {
  event.preventDefault();
  const fields = new FormData(event.currentTarget);
  const request = { action: "propose", id: selected, references: [fields.get("a"), fields.get("b"), fields.get("c")], length: Number(fields.get("length")), symbols: fields.has("symbols") };
  run(async () => { const reply = await call(request); $("generate-dialog").close(); showSecret(reply.value.value, true); });
});
$("show-secret").addEventListener("change", event => { $("secret").type = event.target.checked ? "text" : "password"; });
$("changed").addEventListener("change", event => { $("confirm").disabled = !event.target.checked; });
function finish(confirmed) {
  const wasProposal = proposal;
  run(async () => {
    if (wasProposal) await call({ action: "finish", confirmed });
    proposal = false; clearSecret(); $("secret-dialog").close();
    if (summary) $(secretReturnFocus).focus();
  });
}
$("cancel-secret").addEventListener("click", () => finish(false));
$("secret-dialog").addEventListener("cancel", event => { event.preventDefault(); finish(false); });
$("secret-dialog").addEventListener("close", clearSecret);
$("confirm").addEventListener("click", () => { if ($("changed").checked) finish(true); });
for (const dialog of document.querySelectorAll("dialog")) {
  const progress = document.createElement("p");
  progress.className = "form-progress";
  progress.setAttribute("role", "status");
  dialog.append(progress);
  const error = document.createElement("p");
  error.className = "form-error";
  error.setAttribute("role", "alert");
  dialog.append(error);
  dialog.addEventListener("close", () => { error.textContent = ""; });
}
render();
if (!invoke) $("status").textContent = "Vista de interfaz. El motor solo está disponible dentro de Tauri.";
else run(() => call({ action: "list" }));

function protectView(resumable = true) {
  if (suspended && resumable) return;
  suspended = resumable; summary = null; selected = null; proposal = false;
  for (const dialog of document.querySelectorAll("dialog")) dialog.close();
  for (const input of document.querySelectorAll("input")) {
    if (input.type === "checkbox") input.checked = false;
    else input.value = "";
  }
  clearSecret(); render(); $("master").focus();
  $("status").textContent = resumable ? "Sesión protegida por inactividad" : "Vista cerrada por inactividad";
  if (!resumable && invoke) {
    // Acknowledge only after clearing; polling retries a lost notification.
    invoke("dispatch", { request: { action: "acknowledge_privacy" } }).catch(() => {});
  }
}

if (invoke) {
  let lastActivity = 0;
  for (const type of ["pointerdown", "keydown", "input", "wheel"]) {
    document.addEventListener(type, event => {
      if (!event.isTrusted || busy || suspended || (!summary && !document.querySelector("dialog[open]")) || Date.now() - lastActivity < 10000) return;
      lastActivity = Date.now();
      invoke("dispatch", { request: { action: "activity" } })
        .then(reply => {
          if (reply.kind === "suspended") protectView();
          if (reply.kind === "privacy_expired") protectView(false);
        }).catch(() => {});
    }, { passive: true });
  }
  setInterval(async () => {
    if (busy || suspended) return;
    try {
      const reply = await invoke("dispatch", { request: { action: "state" } });
      if (reply.kind === "suspended") protectView();
      if (reply.kind === "privacy_expired") protectView(false);
    } catch { /* A later poll retries; the Rust deadline remains authoritative. */ }
  }, 1000);
}
