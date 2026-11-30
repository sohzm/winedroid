# Native runtime

Goal: execute the APK's own native libraries inside the winedroid process, the
way Wine executes an application's own DLLs. The platform below them is
re-implemented: an ELF loader, a Bionic-compatible libc surface, and a JNI
bridge into winedroid's object model. No helper process, no substitute engine.

## What exists today

`src/native_runtime/`

- `loader.rs` — ELF64 shared-object loader for the host machine (x86_64 and
  aarch64): segment mapping, GNU RELRO, standard RELA/PLT relocations for both
  machine types, Android packed relocations (`APS2`, including negative offset
  deltas), `DT_INIT`/`init_array` execution. Loaded images stay mapped for the
  life of the process.
- `reloc.rs` — Android packed relocation decoder with the AOSP group semantics.
- `shims.rs` — Bionic surface: `__errno`, fortify `__*_chk`, Android logging
  with printf-style argument rendering, system properties, an epoll-backed
  `ALooper` plus a `Looper.loop`-equivalent pump that drains the fml platform
  task queue, an APK-backed `AAsset` manager, `dlopen`/`dlsym` interception for
  `libapp.so`, a host `AChoreographer`, a direct-mapped `ANativeWindow` software
  buffer, `AndroidBitmap*` (still stubs), the EGL KHR aliases that Mesa does not
  export, and `fopen`/`open` redirection for the Android system font paths.
  Anything else resolves from the host libc/libm/libdl or host EGL/GLES.
- `buffers.rs` — host memory behind each `java.nio.ByteBuffer`, addressable by
  native code through `GetDirectBufferAddress`.
- `jni.rs` — a JNI host: `JavaVM`/`JNIEnv` tables, `FindClass`,
  `RegisterNatives`, typed method identifiers, strings, references, weak
  global references, exception hooks, the direct-buffer accessors, and the
  callback direction (`Call*Method`/`CallStatic*Method` in the plain, `V`
  va_list, and `A` jvalue forms) both inline and queued for the main thread.
- `fonts.rs` — generates a host font configuration in the prefix and points
  Skia's Android font parser at it, so text renders with host typefaces.
- `choreographer.rs` — Android's `AChoreographer` for the host; the DEX main
  loop delivers one vsync tick per pass.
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

Same-ABI only: guest libraries must match the host ELF machine (x86_64 on
x86_64, aarch64 on aarch64). There is no cross-ISA execution in-process.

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
- Text renders through host fonts: the parser's `/system/etc/fonts.xml` and its
  `/fonts/` base path are redirected to a generated configuration in the
  WineDroid prefix that references the host's DejaVu family.
- The fml platform task queue drains, so the embedding's Java callbacks run:
  `handlePlatformMessage`, `handlePlatformMessageResponse`, `setApplicationLocale`,
  `onFirstFrame`, and `maybeResizeSurfaceView` all reach the DEX side.

## Running aarch64 guests under qemu-aarch64

The host binary can be cross-compiled for aarch64 and run inside an arm64
rootfs with `qemu-aarch64`; guest libraries are then same-ABI and the whole
runtime (loader, JNI, surfaces, vsync, fonts) is exercised for aarch64:

```sh
rustup target add aarch64-unknown-linux-gnu
CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc \
CXX_aarch64_unknown_linux_gnu=aarch64-linux-gnu-g++ \
AR_aarch64_unknown_linux_gnu=aarch64-linux-gnu-ar \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    cargo build --release --target aarch64-unknown-linux-gnu --bin winedroid

# arm64 rootfs with libstdc++, libfontconfig1, libfreetype6, libpng16 and
# DejaVu fonts, plus /usr/bin/qemu-aarch64-static
chroot <rootfs> /usr/bin/qemu-aarch64-static /winedroid /app-arm64.apk
```

The JNI callback trampolines read `va_list` with the target ABI layout (x86_64
System V and AAPCS64), which matters for `Call*MethodV` callbacks.

## Real-world app coverage

APKs are loaded with every `classes*.dex` entry, and the string pools accept the
encodings Android itself tolerates: CESU-8 surrogate pairs in resource and
binary-XML pools, and lone surrogates in DEX MUTF-8 strings (kept lossily).

Current first-run results for well-known Chinese apps (arm64 guest under
qemu-aarch64). All of them parse the manifest/resources, load every
`classes*.dex` entry, and execute the application class or launcher activity
constructor:

- Douban 7.108 (`com.douban.frodo`): `FrodoApplication.onCreate` runs until
  EventBus init throws; three primitives remain (`File.<init>`/`getAbsolutePath`
  called with null and a null array read, all downstream of earlier null
  returns).
- WeChat 8.0.79 (`com.tencent.mm`): `LauncherUI.<init>` runs until an NPE;
  remaining primitives are a kotlinx.coroutines constructor and a null array
  read in a Kotlin string intrinsic.
- Xiaohongshu 9.56.3 (`com.xingin.xhs`): `XhsApplication.onCreate` runs with no
  missing primitives and ends in an NPE from a null returned through a stub.
- Jingdong 16.1.50 (`com.jingdong.app.mall`): `MainFrameActivity.<init>` runs
  with no missing primitives and ends in an IllegalStateException from
  application logic.

Static-method invokes resolve through superclasses, which is how Kotlin facade
classes (`LazyKt` -> `LazyKt__LazyKt` -> `LazyKt__LazyJVMKt`) find their
implementations. Null array reads still surface as a missing primitive instead
of a NullPointerException; that and null-returning stubs are the current
blockers for these apps.

## Not yet

- `NewDirectByteBuffer` is still a stub, so platform-message payloads reach
  Java as null buffers; the NDK vsync path is kept even though the Java
  `asyncWaitForVsync` path can now be serviced.
- Remaining JNI surface used by less common paths: field access
  (`Get*Field`/`Set*Field`), `NewObject`, and real exception propagation.
- 32-bit guest ABIs and cross-ISA execution (32-bit x86/ARM libraries).

## Order of work

1. Get the vsync request from the engine to Java so the animator renders its
   first frame.
2. Finish field access, `NewObject`, and exception propagation for the
   remaining platform-channel paths.
3. Input, lifecycle, and non-x86_64 guests.