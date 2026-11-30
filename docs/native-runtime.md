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
  hooks, and a call thunk for registered natives.
- `dex_run/native.rs` — `System.loadLibrary`/`System.load` load the matching
  `lib/<abi>/lib<name>.so` from the APK, run `JNI_OnLoad`, and dispatch
  registered native methods from DEX invokes through the JNI host.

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

- A JNI object model backed by `DexValue` (references are opaque handles today,
  so native code sees fabricated objects and callbacks into Java are no-ops).
- ArrayList/HashMap and other JNI array/collection helpers the engine expects.
- `ANativeWindow`/`Surface` plus a real EGL path; the current EGL bindings only
  forward to the host library.
- Platform-channel bridging between the app's Java side and the engine.
- Non-x86_64 guest ABIs.

## Order of work

1. JNI references become `DexValue` objects and native code can call back into
   Java (fields, methods, arrays, exceptions).
2. Run Flutter's `nativeInit`/`nativeCreate` path with a real `Surface`, then a
   frame.
3. Channels, input, and lifecycle.