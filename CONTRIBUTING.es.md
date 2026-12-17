🌐 [English](./CONTRIBUTING.md) | **Español**

# Guía de Contribución — NWD: OpenTouchBar

¡Gracias por contribuir a **NWD: OpenTouchBar** (*No-Waste Devices*) en [github.com/omarbercor/NWD-OpenTouchBar](https://github.com/omarbercor/NWD-OpenTouchBar)!

Al enviar un Pull Request, aceptas que tus aportes se publiquen bajo la **Licencia Apache, Versión 2.0** ([LICENSE](./LICENSE)).

---

## 1. Regla principal: archivos `<= 200` líneas

Todo archivo de código fuente (`.rs`, `.java`, `.ts`, `.tsx`, `.mjs`, `.js`) debe mantenerse **en o por debajo de 200 líneas**. Si un archivo supera ese límite, divide sus responsabilidades en módulos más pequeños y cohesivos antes de abrir tu PR.

Verifica todo el repositorio con:
```powershell
node scripts/check-line-limits.mjs
```

---

## 2. Suite de pruebas y verificación por módulo

Ejecuta las comprobaciones relevantes después de cada cambio:

### Daemon Rust (`daemon/`)
```powershell
cargo test -p phoenixdeck-daemon
```

### OpenTouchBar Studio (`web-studio/`)
```powershell
cd web-studio
npm run build
cd ..
```

### Cliente Android (`android-client/`)
```powershell
$env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
cd android-client
.\gradlew.bat testDebugUnitTest :app:assembleDebug
cd ..
```

---

## 3. Flujos comunes de extensión

### Añadir un nuevo icono (Hugeicons Free)
1. Agrega la entrada en [`web-studio/src/icons/catalogExtended.ts`](./web-studio/src/icons/catalogExtended.ts) (o `catalogCore.ts` si es base), importando desde `@hugeicons/core-free-icons`.
2. Ejecuta el generador automático para crear el `VectorDrawable` XML en Android y actualizar `LucideIconRegistry.java`:
   ```powershell
   node scripts/generate-android-lucide-icons.mjs
   ```
3. Verifica límites de líneas con `node scripts/check-line-limits.mjs` y documenta la clave en [`docs/PROFILE_SCHEMA.md`](./docs/PROFILE_SCHEMA.md).

### Añadir una nueva acción
1. Agrega la variante en `ActionConfig` dentro de `daemon/src/core/models/actions.rs`.
2. Implementa la ejecución en `daemon/src/actions/` y registra su metadato en `daemon/src/api/catalog/`.
3. Añade el editor correspondiente y sus claves `EN` + `ES` en `web-studio/src/`.
4. Documenta un ejemplo JSON en [`docs/ACTIONS_JSON_GUIDE.md`](./docs/ACTIONS_JSON_GUIDE.md).

---

## 4. Higiene del repositorio

- **Nunca subas tokens ni secretos:** evita incluir `config.json` o valores de `--show-token` en commits, capturas o issues.
- **Compatibilidad Android 4.4 (API 19+):** no introduzcas librerías externas en Gradle ni APIs posteriores a API 19 sin guardas explícitas de versión.
- **Paridad bilingüe:** todo texto nuevo visible en `web-studio/` debe añadirse tanto en inglés (`en`) como en español (`es`).
