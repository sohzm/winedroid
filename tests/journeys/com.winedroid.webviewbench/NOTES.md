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

The journey intentionally does not touch the `counters` line, because
`WebViewClient`/`WebChromeClient` callbacks require a web engine.