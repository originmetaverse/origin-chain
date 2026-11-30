# Vector candidato de origin-oit/avatar-autoria/v1

El informe de nacimiento de Galatea ocupa 426 bytes. El archivo informe-galatea.jcs guarda esos bytes exactos sin salto final. Sale de la primera pareja de probe_jcs y corresponde al caso el_informe_de_quien_nace_es_exactamente_este del monorepo 289e590d. En la web el exportador usa ubm_use_studio seguido de ubm_report y ubm_report_ptr para aplicar los mismos topes que la app. La huella BLAKE3 cubre todos los bytes devueltos.

El JSON del vector contiene cuerpo, JSON canónico, bytes firmados y la firma Ed25519, con origen, nonce y llave públicos de prueba. Se firma el dominio seguido de un byte cero y el JCS del cuerpo. La propuesta liga format al campo formato del informe, que vale 1. El format del cuerpo UBM vale 5 en este caso. Propongo una ventana de hasta 300 segundos con el reloj del emisor, y uso la autoridad OIT vigente en el ejemplo. Charon debe confirmar estas reglas junto con los bytes antes de exponer la firma.

## Reproducción

Desde este directorio, pasa las rutas absolutas de las versiones de Noble ya instaladas por el portal. Node genera la firma y Noble la verifica de forma independiente. La prueba compara la canonicalización recursiva de JavaScript con los bytes exportados por Galatea.

~~~sh
node comprobar.mjs "$NOBLE_ED25519" "$NOBLE_BLAKE3" --generar > /tmp/oit-autoria-generado.json
cmp /tmp/oit-autoria-generado.json avatar-autoria-v1.json
node comprobar.mjs "$NOBLE_ED25519" "$NOBLE_BLAKE3"
~~~

La prueba detecta cambios en el cuerpo firmado, cambios en el informe y confusión entre las dos versiones. También verifica el dominio, la vigencia, el reto y la autoridad actual con estados sintéticos. El portal debe comprobar su origen real, leer la autoridad vigente, mostrar exactamente el informe que se va a firmar y registrar una sola autoría al consumir su reto. La prueba de transacción y de interfaz queda para la integración. La propiedad se registra en su propio flujo con la cuenta de valor. [Acuerdo de las secciones 8 a 10](../../../oit/CIERRE_SECCIONES_8_A_10_PROPUESTA.md)
