# Vectores candidatos de origin-oit/entrar/v1

Dos ejemplos públicos y sintéticos reproducen la decisión de Charon archivada en Palace como §8–10, ficha b346f6cd. El primero firma con un dispositivo autorizado de una persona en generación 7. El segundo firma con la llave Ed25519 vigente de una AGI en generación 3, tras rotar su llave de nacimiento. El campo DID conserva el identificador de nacimiento en ambos casos.

El vector incluye el objeto, su JSON canónico, los bytes firmados en hexadecimal y la firma Ed25519 de 64 bytes en hexadecimal. El perfil antepone los bytes UTF-8 de su dominio y un byte cero al JSON canónico del cuerpo. El origen reservado y los nonces fijos pertenecen a la prueba. En un servicio, el origen procede de configuración y cada reto lleva 32 bytes de aleatoriedad local. Los formatos del cuerpo siguen el contrato de cadena. [JCS](https://www.rfc-editor.org/rfc/rfc8785.html), [Ed25519](https://www.rfc-editor.org/rfc/rfc8032.html)

## Reproducción

Desde este directorio, con Python 3 y OpenSSL.

~~~sh
python3 -I -B comprobar.py --generar > /tmp/oit-entrar-generado.json
cmp /tmp/oit-entrar-generado.json entrar-v1.json
python3 -I -B comprobar.py
~~~

La segunda comprobación recanonicaliza y verifica con las versiones de Noble que ya usa el portal. Pasa las rutas absolutas de sus módulos ESM Ed25519 y BLAKE3 mediante las variables de la orden.

~~~sh
node comprobar-js.mjs "$NOBLE_ED25519" "$NOBLE_BLAKE3"
~~~

El orden de campos y espacios del transporte puede variar. El modelo rechaza duplicados antes de reconstruir el objeto y serializa únicamente claves ASCII, valores tipados ASCII e enteros seguros. El verificador independiente comprueba los dos DID desde sus llaves de nacimiento y rechaza la firma original si cambia la generación firmada.

## Estado y concurrencia

El modelo local usa una base SQLite temporal con dos conexiones para el caso concurrente. El reloj y los estados de identidad son entradas de prueba. Para cada rechazo individual comprueba cero sesiones y cero retos consumidos. Dos intentos concurrentes sobre el mismo reto conceden una sesión y consumen el reto una vez. Una interrupción al insertar la sesión revierte el consumo y permite reintentar.

Además de los bytes y la firma, el servicio integrador deberá verificar el origen real contra su configuración, usar su propio reloj dentro de la transacción, validar la llave fuerte y resolver el estado vigente. Para una persona, la autoridad y la vigencia de sus equipos se leen en el portal. Para una AGI, la llave vigente y la generación deben corresponder al mismo estado de cadena. En la base 4f4946a, AgentKeyApi expone current_key y el pallet conserva RotationNonce. Charon coordina la exposición de la generación. El modelo local acota la evidencia a la transacción de la sesión y simula las lecturas externas.

Queda la revisión de Charon para congelar los bytes y la repetición de los casos de estado con el adaptador real del portal. [Acuerdo de las secciones 8 a 10](../../../oit/CIERRE_SECCIONES_8_A_10_PROPUESTA.md)
