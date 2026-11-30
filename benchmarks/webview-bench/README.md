# WebView benchmark app

A minimal checkable Android app that drives the `android.webkit` surface:
loading, history, settings, clients, and `WebResourceResponse`.

The APK is built from this directory, not downloaded:

```sh
benchmarks/webview-bench/build.sh
```

The script needs an Android SDK with build-tools 36 and platform android-34.
It writes `webviewbench.apk` next to the sources and reuses the debug keystore
in this directory for reinstalls.

Run the journey headless:

```sh
env WINEDROID_HEADLESS=1 WINEDROID_PREFIX=/tmp/wb-prefix \
    WINEDROID_AUTOMATION_SCRIPT=tests/journeys/com.winedroid.webviewbench/webview.auto \
    WINEDROID_WINDOW_AUTOCLOSE_MS=0 \
    target/release/winedroid benchmarks/webview-bench/webviewbench.apk
```

Or on Android through adb:

```sh
adb install benchmarks/webview-bench/webviewbench.apk
adb shell am start -n com.winedroid.webviewbench/.MainActivity
python3 scripts/emu_journey.py \
    tests/journeys/com.winedroid.webviewbench/webview.auto \
    --artifacts out/webview-bench
```

The same journey passes on both backends. It covers only the framework API
layer; page rendering, `WebViewClient`/`WebChromeClient` callbacks, and
JavaScript need a web engine and are not asserted here.