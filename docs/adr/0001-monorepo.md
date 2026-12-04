# ADR 0001 · Núcleo compartido y clientes por plataforma

Aceptada para fase 1. Un workspace Cargo contiene el núcleo Rust y la CLI. Tauri, Kotlin, ASP.NET Core/PostgreSQL y WebExtensions tendrán ciclos de compilación propios en el monorepo. El dueño es implícito en la demo local. La versión conectada añade identidad propietaria única y claves por objeto con concesiones de lectura. Los conectores quedan fuera del camino de desbloqueo.
