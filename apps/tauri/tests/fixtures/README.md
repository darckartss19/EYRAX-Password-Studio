# Fixture QR público

`totp-public.png` se generó localmente con qrcode 0.14.1 y png 0.18.1, sin backend de imágenes del generador. Contiene exclusivamente el URI sintético:

`otpauth://totp/Example:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Example`

La semilla pública decodifica `12345678901234567890`, utilizada en los vectores RFC. No usarla en ninguna cuenta real. SHA-256 del PNG: `BF1115E065ECD6DDCFEBBB4D36AE1BDC19BCEB89AC0C75D747FDE1F19CF0AC1A`.

Generador conservado en `work/generate-qr-png-fixture.rs` de esta tarea. El lector de sesión también genera sus propias imágenes de prueba sin usar este fixture.
