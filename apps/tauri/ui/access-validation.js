"use strict";
globalThis.EyraxAccess = Object.freeze({
  masterError(value) {
    if (typeof value !== "string") return "Introduce tu frase maestra.";
    const bytes = new TextEncoder().encode(value);
    const length = bytes.length;
    bytes.fill(0);
    if (length < 16) return "La frase maestra es demasiado corta. Usa una frase larga de varias palabras.";
    if (length > 1024) return "La frase maestra es demasiado larga. Acórtala antes de continuar.";
    return "";
  }
});
