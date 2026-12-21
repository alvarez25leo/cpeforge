# cpeforge-ws

Transporte SOAP, ZIP, lectura de CDR y adaptador GRE para los servicios de
comprobantes electrónicos de SUNAT. Las pruebas no envían datos a SUNAT/OSE.

`cargo run -p cpeforge-ws --example local_cdr --locked` muestra ZIP/CDR y la
construcción de una solicitud SOAP local sin enviarla.

- `outcome::TaxStatus` clasifica un resultado como pendiente, aceptado (con o
  sin observaciones), rechazado, excepción o indeterminado. `success` solo
  indica que el servicio respondió lo esperado.
- Un HTTP 401 sin sobre SOAP (credenciales SOL inválidas, o el límite de
  envíos seguidos de SUNAT BETA) se informa como el error `0102`
  (`services::UNAUTHORIZED_CODE`) con el mensaje
  `services::UNAUTHORIZED_MSG`, en el envío de comprobantes y resúmenes y en
  las consultas de ticket y de CDR; `TaxStatus` lo clasifica como excepción.
  Los demás estados HTTP conservan el código `HTTP`.
- `cdr::read_cdr_checked` exige raíz `ApplicationResponse`, `ResponseCode` y
  `ReferenceID`; `cdr::read_cdr` es la variante tolerante.
- `api::ApiFactory` emite una sola solicitud de token por clave aunque haya
  llamadas concurrentes. La clave por defecto (`CacheKey::Scoped`) aísla
  ambientes y usuarios en una misma tienda; `CacheKey::ClientId` usa solo el
  `client_id`, el formato que comparten otras implementaciones, y exige una
  tienda por ambiente y usuario.
- Las respuestas SOAP y los CDR se rechazan antes de construir el árbol si
  superan 64 niveles, 256 atributos por elemento o el coste de ámbitos de
  espacios de nombres (`cpeforge_xml_limits::check_tree_markup`). `GreSender`
  y `ApiFactory` rechazan `.` y `..` como nombre, ticket o `client_id`
  (irían como segmento de ruta de la URL).
- Un ZIP recibido se rechaza antes de abrirlo si algún registro de fin de
  directorio central declara más de 64 entradas o marca ZIP64.
- `cargo bench -p cpeforge-ws --bench pipeline` mide cada etapa local (ZIP,
  SHA-256, Base64, SOAP, CDR, OAuth2, GRE) con transportes simulados.

## Estado

Versión estable. La API pública sigue SemVer: los errores, resultados y
opciones pueden crecer sin romper el código que la usa (ver el
[README del repositorio](https://github.com/alvarez25leo/cpeforge#estado)).

## Licencia

MIT. Ver `LICENSE` y, para el material de terceros incluido, `LICENSE-THIRD-PARTY` y `NOTICE`.
