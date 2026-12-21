# cpeforge-validator

Reglas de validación para los modelos de `cpeforge-core`: 34 loaders base y
siete variantes UBL 2.1, metadata ordenada, validación de objetos anidados,
selección de versión, traducción con el contrato opcional `ErrorCodeProvider`
de `cpeforge-core` y extensión de reglas. Entre las reglas: el redondeo de
retención y percepción entre -1 y 1, las gratuitas agrupadas del resumen
(`SummaryGratuitas`) sin importes negativos (con un modelo tipado también los
campos planos `mtoOperGratuitas*` y `mtoIGVGratuitas`, que se escriben cuando
no vienen las agrupadas), el nombre del adquirente del resumen de 3 a 250
caracteres y el nombre comercial hasta 1500.

```rust
use cpeforge_core::model::client::Client;
use cpeforge_validator::Validator;

let errors = Validator::new().validate_model(&Client::default())?;
assert_eq!(errors[0].path, "tipoDoc");
# Ok::<(), cpeforge_validator::ValidatorError>(())
```

## Estado

Versión estable. La API pública sigue SemVer: los errores, resultados y
opciones pueden crecer sin romper el código que la usa (ver el
[README del repositorio](https://github.com/alvarez25leo/cpeforge#estado)).

## Licencia

MIT. Ver `LICENSE` y, para el material de terceros incluido, `LICENSE-THIRD-PARTY` y `NOTICE`.
