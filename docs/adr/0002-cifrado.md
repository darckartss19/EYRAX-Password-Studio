# ADR 0002 · Cifrado y persistencia

Aceptada para demostración. Argon2id v1.3 con 64 MiB, tres pasadas, cuatro lanes y sal aleatoria deriva la clave que envuelve una clave de bóveda aleatoria. RustCrypto XChaCha20-Poly1305 cifra y autentica cabecera y carga en dos operaciones. Nonces aleatorios del sistema. Parámetros KDF fijos en la versión para evitar costos elegidos por el archivo.

NCC Group publicó una auditoría histórica de las implementaciones AEAD de RustCrypto. Su alcance no certifica el formato EYRAX ni todas las versiones instaladas. Falta verificar una auditoría independiente de la implementación exacta de Argon2 usada en este prototipo. [Informe NCC Group](https://www.nccgroup.com/research/public-report-rustcrypto-aesgcm-and-chacha20pluspoly1305-implementation-review/) · [RFC 9106](https://www.rfc-editor.org/rfc/rfc9106.html)

Guardar en un temporal cifrado sincronizado en el mismo directorio y publicar sin sobrescribir. Las instantáneas son experimentales. Transacciones y recuperación ante cortes eléctricos deberán verificarse al migrar a SQLite.
