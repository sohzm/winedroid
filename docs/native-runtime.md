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
- `shims.rs` — Bionic surface: `__errno`, fortify `__*_chk`, Android logging
  (including the `%.*s` form fml uses), system properties, an epoll-backed
  `ALooper`, an APK-backed `AAsset` manager, `dlopen`/`dlsym` interception for
  `libapp.so`, a direct-mapped `ANativeWindow` software buffer, `AndroidBitmap*`
  (still stubs), and the EGL KHR aliases that Mesa does not export. Anything
  else resolves from the host libc/libm/libdl or host EGL/GLES.
- `buffers.rs` — host memory behind each `java.nio.ByteBuffer`, addressable by
  native code through `GetDirectBufferAddress`.
- `jni.rs` — a JNI host: `JavaVM`/`JNIEnv` tables, `FindClass`,
  `RegisterNatives`, typed method identifiers, strings, references, exception
  hooks, the direct-buffer accessors, and the callback direction
  (`Call*Method`/`CallStatic*Method`) both inline and queued for the main
  thread.
- `apk.rs` — opens APK native libraries and assets; `System.loadLibrary`,
  `System.load`, and the `dlopen` shim all load through it.
- `dex_run/native.rs` — dispatches registered native methods from DEX invokes:
  wide slots, strings, arrays, floats, JNIEnv/jclass/jobject, viewport-metrics
  argument unpacking, and return mapping. It also executes native-to-Java
  callbacks on the DEX thread.

`src/framework/java/nio/`

- `buffers.rs` — `java.nio.Buffer`, `ByteBuffer` (allocateDirect/allocate/wrap,
  position/limit/capacity/remaining, put/get for every scalar the engine uses,
  order, array, duplicate, slice) and `ByteOrder`.
- `charset.rs` — `Charset.forName`/`defaultCharset` and `StandardCharsets`, plus
  the `String.getBytes(Charset)` / `String(byte[], Charset)` bridges.

`src/framework/org/json/` already modeled `JSONObject`/`JSONArray`; the JNI and
reference work above made it reachable from the engine's `JSONMethodCodec`.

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

The Flutter 3.50.1 release APK runs through the engine's Java setup and into
the native engine:

- `System.loadLibrary("flutter")` loads `libflutter.so` in-process.
- `nativeInit` runs `FlutterMain::Init`; shell arguments, ICU paths and the
  AOT library names reach native code through the JNI array/string bridge.
- The engine opens `libapp.so` through the intercepted `dlopen`, resolves
  `kDartSnapshotData`/`kDartSnapshotText`, and creates the Dart VM.
- The Surface stack exists: `Surface`/`SurfaceView`/`SurfaceHolder` and the
  surface callback chain, an `ANativeWindow` software buffer, and a
  software-rendering engine configuration (`--enable-software-rendering
  --enable-impeller=false` appended on the host side). `nativeSurfaceCreated`
  receives a real surface, and committed frames are encoded to PNG and drawn
  through the runtime view tree.
- Dart runs `main` without unhandled exceptions. The embedding's initial
  platform messages (`flutter/localization`, `flutter/navigation`,
  `flutter/textinput`, `flutter/settings`, `flutter/lifecycle`) arrive as real
  JSON and strings, and `FlutterView.onSizeChanged` reaches
  `nativeSetViewportMetrics` through the ordinary Java path.
- The first frame renders end to end. `libandroid.so` and `libEGL.so` resolve
  through the host (`libandroid.so` is a host-side NDK surface that includes
  `AChoreographer`), so the engine drives its animator from vsyncs the DEX main
  loop delivers. The software surface locks the host `ANativeWindow`, Skia
  draws the Flutter scene into it, unlocking publishes the buffer, and the
  runtime view tree redraws the SurfaceView with the new frame.

## Not yet

- The engine still posts the Java-side first-frame, platform-message and
  `asyncWaitForVsync` callbacks onto an fml platform queue that never drains in
  this host; the NDK `AChoreographer` path above is what unblocks rendering.
  Wiring a host `Looper.loop` equivalent would let those Java callbacks run
  too.
- Remaining JNI surface used by less common paths: field access
  (`Get*Field`/`Set*Field`), `NewObject`, and real exception propagation.
- Non-x86_64 guest ABIs.

## Order of work

1. Get the vsync request from the engine to Java so the animator renders its
   first frame.
2. Finish field access, `NewObject`, and exception propagation for the
   remaining platform-channel paths.
3. Input, lifecycle, and non-x86_64 guests.