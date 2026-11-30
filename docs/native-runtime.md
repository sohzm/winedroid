# Native runtime

Goal: execute the APK's own native libraries inside the winedroid process, the
way Wine executes an application's own DLLs. The platform below them is
re-implemented: an ELF loader, a Bionic-compatible libc surface, and a JNI
bridge into winedroid's object model. No helper process, no substitute engine.

## What exists today

`src/native_runtime/`

- `loader.rs` — x86_64 ELF64 shared-object loader: segment mapping, GNU RELRO,
  standard RELA/PLT relocations, Android packed relocations (`APS2`, including
  negative offset deltas), `DT_INIT`/`init_array` execution. Loaded images stay
  mapped for the life of the process.
- `reloc.rs` — Android packed relocation decoder with the AOSP group semantics.
- `shims.rs` — Bionic surface: `__errno`, fortify `__*_chk`, Android logging,
  system properties, `AAsset*`, `ALooper*`, `ANativeWindow*`, `AndroidBitmap*`
  (currently stubs), and the EGL KHR aliases that Mesa does not export. Anything
  else resolves from the host libc/libm/libdl or the host EGL/GLES libraries.
- `jni.rs` — a JNI host: `JavaVM`/`JNIEnv` tables, `FindClass`,
  `RegisterNatives`, method/field identifiers, strings, references, exception
  hooks. Native methods registered by a library can be called later from the
  DEX side once the object bridge lands.

Same-ABI only for now: x86_64 guest libraries on an x86_64 host.

## Spike result

Validated against the Flutter 3.50.1 `libflutter.so` from a release APK built
for `android-x64`:

- 32 515 Android packed relocations and 372 PLT relocations applied
- 387 static initializers executed
- `JNI_OnLoad` returns `JNI_VERSION_1_4` and registers 42 natives

Run it with your own library:

```sh
WINEDROID_NATIVE_SPIKE_SO=/path/to/libflutter.so \
    cargo test --lib spike_loads -- --ignored --nocapture
```

Set `WINEDROID_NATIVE_SPIKE_SKIP_INIT=1` to skip static initializers while
debugging the loader.

## Not yet

- `System.loadLibrary` wiring, and dispatch of registered natives from DEX.
- A JNI object model backed by `DexValue` (references are opaque handles today).
- `ANativeWindow`/`Surface` plus the EGL path needed to render.
- Platform-channel bridging between the app's Java side and the engine.
- Non-x86_64 guest ABIs.

## Order of work

1. `System.loadLibrary` loads through the loader and stores the symbol table on
   the runtime class.
2. JNI references become `DexValue` objects, and registered native methods are
   callable from interpreted `invoke-static`/`invoke-virtual`.
3. Run Flutter's `nativeInit`/`nativeCreate` path with a real `Surface`, then a
   frame.
4. Channels, input, and lifecycle.