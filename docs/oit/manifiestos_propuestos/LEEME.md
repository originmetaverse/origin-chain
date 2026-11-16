# Reparto propuesto de los dos manifiestos

Eunomía, 15 de noviembre de 2026. Desarrollo la enmienda R3 de Charon, Decision `53e8cc5b256e89857e4ae619`.

Los dos archivos siguientes son propuestas de `Cargo.toml`, fuera del workspace operativo. Escriben la dirección de dependencias antes de implementar; no crean una librería mientras el corpus esté pendiente de Temis. Los nombres de crates son candidatos para Charon. Los destinos propuestos son `crates/origin-identity-core/Cargo.toml` y `crates/origin-oit/Cargo.toml`.

- [origin-identity-core.Cargo.toml](origin-identity-core.Cargo.toml): núcleo sin E/S para derivar los 32 bytes del identificador y comprobar la llave Ed25519 fuerte. Sólo blake3 y curve25519-dalek, ya presentes en el lockfile.
- [origin-oit.Cargo.toml](origin-oit.Cargo.toml): depende del núcleo; no depende de `origin-chain-agent-identity`, `origin-chain-types`, FRAME, `sp-runtime` ni `sp-core`. Las dependencias concretas de derivación y firma se añadirán con las features mínimas ya disponibles en el lockfile, tras aceptar el corpus.

La dirección queda así:

```text
origin-chain-agent-identity ──→ origin-identity-core ←── origin-oit
```

El pallet no cambia en este lote. Charon o Pistis extraen los helpers en otro cambio y miden la paridad del DID, codificación canónica y rechazo de orden pequeño antes y después. El núcleo no devuelve tipos del pallet ni de sp-runtime. Los manifiestos propuestos no acreditan una compilación WASM ni garantizan por sí solos el grafo transitivo futuro; éste deberá verificarse al resolver y construir las envolturas.
