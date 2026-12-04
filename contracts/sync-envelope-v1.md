# Sobre cifrado de sincronización v1

XChaCha20-Poly1305 con clave aleatoria de 32 bytes dedicada a la sincronización y nonce aleatorio de 24 bytes por operación. El cliente genera la clave y la comparte solo con dispositivos autorizados. La distribución y rotación de la clave requieren una implementación aparte.

El sobre tiene un byte de versión `01`, 24 bytes de nonce y el texto cifrado con su etiqueta de 16 bytes. La API lo transporta en Base64 estándar. El límite total es 1 MiB.

Los datos asociados se concatenan en este orden: ASCII `EYRAX-SYNC`, un byte `01`, UUID de bóveda, UUID del dispositivo emisor, UUID de la operación y revisión base como entero de 64 bits en orden de red. Los UUID usan sus 16 bytes en orden RFC. El receptor reconstruye los datos asociados usando el dispositivo de la operación descargada. La revisión asignada por el servidor se verifica por separado y debe coincidir con la revisión base más uno.

El cliente conserva los bytes exactos del sobre para los reintentos de la misma operación. Volver a cifrar produce otro nonce y el servidor tratará el mismo ID con bytes distintos como conflicto. La validación de continuidad y la detección de retroceso pertenecen al cliente.
