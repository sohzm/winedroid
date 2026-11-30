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
  system properties, an epoll-backed `ALooper`, an APK-backed `AAsset` manager,
  `dlopen`/`dlsym` interception for `libapp.so`, `ANativeWindow*` and
  `AndroidBitmap*` (still stubs), and the EGL KHR aliases that Mesa does not
  export. Anything else resolves from the host libc/libm/libdl or host EGL/GLES.
- `jni.rs` — a JNI host: `JavaVM`/`JNIEnv` tables, `FindClass`,
  `RegisterNatives`, method/field identifiers, strings, references, exception
  hooks, and a call thunk for registered natives.
- `apk.rs` — opens APK native libraries and assets; `System.loadLibrary`,
  `System.load`, and the `dlopen` shim all load through it.
- `dex_run/native.rs` — dispatches registered native methods from DEX invokes:
  wide slots, strings, arrays, floats, JNIEnv/jclass/jobject, return mapping.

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

## Flutter bring-up state

The Flutter 3.50.1 release APK now runs through the engine's Java setup and
into the native engine:

- `System.loadLibrary("flutter")` loads `libflutter.so` in-process.
- `nativeInit` runs `FlutterMain::Init`; shell arguments, ICU paths and the
  AOT library names reach native code through the JNI array/string bridge.
- The engine opens `libapp.so` through the intercepted `dlopen`, resolves
  `kDartSnapshotData`/`kDartSnapshotText`, and creates the Dart VM.
- The engine selects Impeller/Vulkan and its message loop runs on the
  epoll-backed ALooper.

- The Surface stack exists: `Surface`/`SurfaceView`/`SurfaceHolder` and the
  surface callback chain, an `ANativeWindow` software buffer, and a
  software-rendering engine configuration (`--enable-software-rendering
  --enable-impeller=false` appended on the host side). `nativeSurfaceCreated`
  receives a real surface, and committed frames are encoded to PNG and drawn
  through the runtime view tree.

## Not yet

- JNI callbacks into Java (`Call*Method`, `Get*Field`, `NewObject`,
  exceptions); references are values today, but the callback direction is
  still stubs. Platform-channel responses therefore look empty to Dart.
- Viewport metrics: `FlutterView` only sends them from `onSizeChanged` /
  attach, and that path does not reach `nativeSetViewportMetrics` yet, so the
  rasterizer produces no frames even though the surface exists.
- Non-x86_64 guest ABIs.

## Order of work

1. Drive viewport metrics: dispatch `onSizeChanged` (or call the metrics path)
   so `nativeSetViewportMetrics` runs and the rasterizer schedules frames.
2. JNI callbacks into Java and the platform-channel bridge; fix the two
   `FormatException`s Dart reports during startup.
3. Input, lifecycle, and non-x86_64 guests.