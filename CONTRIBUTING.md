🌐 **English** | [Español](./CONTRIBUTING.es.md)

# Contributing to NWD: OpenTouchBar

Thank you for contributing to **NWD: OpenTouchBar** (*No-Waste Devices*) at [github.com/omarbercor/NWD-OpenTouchBar](https://github.com/omarbercor/NWD-OpenTouchBar)!

By submitting a Pull Request, you agree that your contributions will be licensed under the **Apache License, Version 2.0** ([LICENSE](./LICENSE)).

---

## 1. Core Code Rule: Files `<= 200` Lines

Every source file (`.rs`, `.java`, `.ts`, `.tsx`, `.mjs`, `.js`) should stay **at or under 200 lines**. If a file grows beyond that limit, split responsibilities into cohesive, smaller modules before opening a PR.

Check the entire repository with:
```powershell
node scripts/check-line-limits.mjs
```

---

## 2. Test & Verification Commands

Run the checks relevant to the module you modified:

### Rust Daemon (`daemon/`)
```powershell
cargo test -p phoenixdeck-daemon
```

### OpenTouchBar Studio (`web-studio/`)
```powershell
cd web-studio
npm run build
cd ..
```

### Android Client (`android-client/`)
```powershell
$env:JAVA_HOME = "C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot"
cd android-client
.\gradlew.bat testDebugUnitTest :app:assembleDebug
cd ..
```

---

## 3. Common Extension Workflows

### Adding a New Hugeicons Free Icon
1. Add the entry in [`web-studio/src/icons/catalogExtended.ts`](./web-studio/src/icons/catalogExtended.ts) (or `catalogCore.ts` for core UI icons), importing from `@hugeicons/core-free-icons`.
2. Run the generator script to emit the Android `VectorDrawable` XML and update `LucideIconRegistry.java`:
   ```powershell
   node scripts/generate-android-lucide-icons.mjs
   ```
3. Run `node scripts/check-line-limits.mjs` and document the key in [`docs/PROFILE_SCHEMA.md`](./docs/PROFILE_SCHEMA.md).

### Adding a New Button Action
1. Add the variant to `ActionConfig` in `daemon/src/core/models/actions.rs`.
2. Implement execution in `daemon/src/actions/` and register catalog metadata in `daemon/src/api/catalog/`.
3. Add UI fields and i18n keys (`EN` + `ES`) in `web-studio/src/`.
4. Add a ready-to-copy JSON example in [`docs/ACTIONS_JSON_GUIDE.md`](./docs/ACTIONS_JSON_GUIDE.md).

---

## 4. Repository Hygiene

- **Never commit tokens or secrets:** keep personal `config.json` and `--show-token` values out of commits, screenshots, and issue reports.
- **Keep Android 4.4 (API 19+) clean:** do not add external Android Gradle dependencies or post-API-19 Java/Android APIs without explicit SDK guards.
- **Check bilingual parity:** if you add visible text to `web-studio/`, add both `en` and `es` translations.
