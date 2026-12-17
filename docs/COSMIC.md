# cosmic-comp en COSMIC

Categoría: Núcleo del escritorio

## Rol en COSMIC
Compositor Wayland: renderizado, gestión y tiling de ventanas, foco, entrada, salida/DRM, XWayland y protocolos de ventana. Es la pieza más compleja del escritorio.

## Relación con otros componentes
Las apps y el panel son clientes Wayland suyos; cosmic-session lo arranca; implementa protocolos de cosmic-protocols; trabaja junto a xdg-desktop-portal-cosmic y cosmic-workspaces-epoch.

## Build, check y pruebas
```bash
just build-release
just check
cargo test
```

Puntos de entrada útiles: Workspace con `cosmic-comp-config` y `cosmic-comp-ipc`; el código principal está en `src/`.

Dificultad orientativa: ★★★★

## Contribución en este fork
- Fork: `Ciberguajiro/cosmic-comp` · Upstream: `pop-os/cosmic-comp`
- Crea una rama antes de editar (`git switch -c fix/...`): este submódulo suele estar en HEAD separado y el repo padre fija un commit concreto.
- Compila y valida este componente antes de actualizar el gitlink en el repo padre.
- Flujo completo: `cosmic-epoch/docs/CONTRIBUTING.md`
- Mapa del escritorio: `cosmic-epoch/docs/ARCHITECTURE.md`

## Animaciones

- Spring: `src/backend/render/animations/spring.rs` resuelve la transición de fin de gesto entre workspaces. `WorkspaceDelta::new_gesture_end` en `src/shell/mod.rs` crea el `Spring`; `src/shell/focus/order.rs` evalúa `value_at()` por frame; `Shell::refresh` usa `duration()` para terminar la animación.
- Loop de render: `src/lib.rs` llama cada tick a `Shell::update_animations()` y `refresh()`, y mientras `Shell::animations_going()` sea cierto programa render en las salidas (`schedule_render`). Esto mantiene activos también zoom, tiling, floating y pestañas, que usan duraciones fijas (`ANIMATION_DURATION`) en lugar del solver spring.
- `cosmic-monitor` es una app de monitorización del sistema y no inicializa animaciones del compositor.
