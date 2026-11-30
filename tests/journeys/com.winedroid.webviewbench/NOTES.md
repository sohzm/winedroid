WebView benchmark journey
=========================

The app is built from `benchmarks/webview-bench`.

Expected values come from two places:

- `frameworks-base WebView.java` at the pinned android-14.0.0_r1 checkout:
  `loadUrl`, `loadData`, `loadDataWithBaseURL` (the history URL defaults to
  `about:blank` when null), `getUrl`, `getOriginalUrl`, `getProgress`,
  `canGoBack`, `canGoForward`, `goBack`, `goForward`, `clearHistory`.
- A recorded run of the same journey on the Android 13 (API 33) AOSP
  `default/x86_64` emulator with the in-tree Android System WebView, driven by
  `scripts/emu_journey.py`.

`webview.auto` intentionally does not assert the `counters` line, so it passes
with and without a web engine.
`render.auto` additionally checks that the page reaches the WebView surface:
it loads a data page, waits for progress 100, and captures a screenshot plus a
UI dump. The frame is drawn by `WebView.onDraw` from the engine snapshot
(`frameworks-base WebView.java#onDraw`), and `started`/`finished` come from the
WebViewClient callbacks. It runs on winedroid only when the web engine helper
is installed (see `webengine/README.md`); on Android it runs unchanged.
