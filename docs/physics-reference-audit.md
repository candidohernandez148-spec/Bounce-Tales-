# Auditoría de física: referencia HelloOO7/BounceTales

Fecha: 2026-12-08

## Decisión

Mantener el motor actual **Rust + Kotlin + Macroquad** y la simulación propia. El repositorio HelloOO7 es una decompilación Java ME de referencia, no un port Android ni un motor listo para integrar. Su README indica que busca reproducir el comportamiento J2ME y que Android sigue fuera de alcance.

No se copia código ni recursos de HelloOO7. El repositorio consultado no declara una licencia de software en su raíz/README; antes de reutilizar cualquier código o recurso habría que aclarar expresamente sus permisos.

## Hallazgos contrastados

| Área | HelloOO7/BounceTales | Nuestro proyecto |
|---|---|---|
| Plataforma | Java ME/J2ME, con extensiones Nokia | Rust + Macroquad, puente Android Kotlin |
| Representación | Coordenadas LP32 de punto fijo 16.16 | `f32` en píxeles |
| Paso temporal | `GameRuntime.updateDelta` en milisegundos; integración con delta convertido a segundos | Paso fijo `DT` |
| Pelota normal | `BALL_DIMENS[0] = 20`; caja local de -20 a +20 | Radio normal de 8 px |
| Gravedad base | Magnitud declarada 400; multiplicadores normal/piedra/globo: 1.0/1.4/0.5 | 900 px/s² normal; 1100 piedra; 300 globo |
| Aceleración de movimiento | 500 normal; 350 piedra; 312.5 globo | 600 normal en suelo; 420 en aire |
| Velocidad máxima por control | 280 normal; 350 piedra; 150 globo | 120 normal; límite de rodadura separado de 260 |
| Respuesta de superficie | Fricción 0.6/0.3/0.6 y restitución/ricochet 0.1 por forma | Fricción como desaceleración en px/s²; rebote de pared 0.3 normal |
| Colisiones | Hasta ocho iteraciones de resolución por actualización; puntos de contacto contra geometría poligonal transformada | Subpasos limitados, círculo contra polígonos de tiles y resolución de penetración más profunda |
| Estado de suelo | Temporizador de contacto: pierde grounded tras 0.25 s (la rutina de colisión también lo actualiza) | Contactos de suelo por paso, snap de 6 px y reglas de aterrizaje |

Los valores numéricos no son comparables directamente: HelloOO7 usa una escala de pelota y coordenadas diferente, y su gravedad tiene signo según su sistema de coordenadas. No deben copiarse como constantes sin normalizar tamaño, escala de nivel, orientación Y y frecuencia de actualización.

## Qué conviene conservar de la referencia

1. Separar la aceleración de gravedad de las fuerzas/impulsos aplicados por eventos.
2. Mantener el control de suelo y aire como comportamientos distintos.
3. Tratar la fricción como fuerza dependiente del contacto y de la orientación de la superficie, no como un simple freno horizontal universal.
4. Resolver colisiones contra aristas reales de geometría y evitar respuestas dobles en uniones entre polígonos.
5. Preservar una ventana temporal de tolerancia para el estado grounded, verificando su efecto en saltos y pendientes.
6. Mantener el límite de velocidad y la estabilidad frente a deltas grandes.

## Riesgos identificados en nuestra implementación

- La pelota actual tiene radio de 8 px frente a 20 unidades de semidimensión en la referencia; cualquier comparación de velocidad o salto requiere primero comparar la escala de tiles y sprites.
- Nuestra gravedad normal (900) es más de dos veces la magnitud de referencia (400), pero eso no demuestra que sea incorrecta: el tamaño de mundo y el tiempo fijo pueden compensarlo.
- Nuestro modelo expresa fricción en px/s² y el original usa un coeficiente de fricción aplicado a la fuerza normal. Cambiar uno por otro sin pruebas alteraría pendientes y frenado.
- El algoritmo de colisión propio ya tiene cobertura de pendientes, techos, paredes, cajas y replays. Sustituirlo por el algoritmo Java decompilado aumentaría el riesgo y no es necesario para Android.

## Plan seguro de ajuste

No cambiar constantes de movimiento ni el algoritmo de colisión en este commit. El siguiente ajuste de física debe hacerse como una calibración medible:

1. Fijar una escala común a partir del diámetro visible de la pelota y el tamaño de una baldosa en los niveles actuales.
2. Registrar trayectorias de referencia: reposo, aceleración en suelo, carrera máxima, salto, aterrizaje, pendiente ascendente/descendente y choque lateral.
3. Crear pruebas/replays con posiciones y velocidades esperadas en ticks concretos.
4. Ajustar una sola familia de parámetros cada vez y ejecutar toda la batería de replays/determinismo.
5. Validar finalmente en Android real; CI de escritorio no sustituye esa comprobación.

## Fuentes inspeccionadas

- HelloOO7/BounceTales README: https://github.com/HelloOO7/BounceTales
- `BounceTales/src/bouncetales/BounceObject.java`: constantes y rutinas de física/colisión.
- `BounceTales/src/bouncetales/GameObject.java`: transformaciones y cajas de colisión.
- Nuestro código: `src/sim/ball.rs`, `src/sim/physics.rs`, `src/sim/mod.rs` y pruebas `tests/replays.rs`.
