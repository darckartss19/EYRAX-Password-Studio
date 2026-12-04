# ADR 0003 · Propuestas y aprobación

Aceptada para demostración. Una propuesta en memoria lleva sesión y revisión. Confirmarla consume la propuesta y cambia la revisión en memoria. Guardar publica una instantánea nueva. Si la escritura falla, la versión anterior sigue válida y el núcleo permite reintentar mientras se conserve la sesión.

Las tres referencias forman un prefijo. Veinticuatro símbolos uniformes de un alfabeto de 64 aportan 144 bits ideales de aleatoriedad. Las referencias no se persisten y el prototipo no se conecta al sitio externo.
