# Web engine process

WebView content comes from a separate process that embeds a real web engine
and speaks a small binary-safe protocol over stdin/stdout. The process boundary
keeps winedroid free of engine build dependencies and lets the engine use the
display stack it needs.

Current backend: `webkitgtk/`, a GTK 3 + WebKitGTK 4.1 helper. It runs its own
Xvfb display, renders each WebView into an offscreen window, and sends PNG
frames plus load events back to winedroid.

Build (needs `pkg-config`, `gtk+-3.0`, `webkit2gtk-4.1`, and `Xvfb` on the
host):

```sh
sh webengine/webkitgtk/build.sh
cp webengine/webkitgtk/winedroid-webengine target/release/
```

winedroid looks for the helper in this order:

1. `WINEDROID_WEBENGINE` (absolute path),
2. `winedroid-webengine` next to the winedroid executable.

Without the helper, WebView calls still update their framework state but no
page loads; winedroid records one missing primitive that names the helper.

## Protocol

Both directions use a UTF-8 header line followed by raw payload bytes:

```text
<CMD|EVT> <name> <view-id> <argc> <len-1> ... <len-N>\n<payload-1>...<payload-N>
```

Commands (winedroid to helper):

| Name | Arguments |
|---|---|
| `load_url` | url |
| `load_data` | baseUrl, data, mimeType, encoding, historyUrl |
| `reload`, `stop`, `back`, `forward`, `snapshot`, `destroy` | none |
| `resize` | width, height |

Events (helper to winedroid):

| Name | Arguments |
|---|---|
| `started` | url |
| `url` | url |
| `title` | title |
| `progress` | percent |
| `finished` | url |
| `failed` | code, message, url |
| `frame` | width, height, PNG bytes |

The helper creates a view on first use, so `resize` before or after a load is
valid; it re-snapshots after a resize and whenever a load finishes.

`load_data` follows `WebView.loadDataWithBaseURL`: a non-empty history URL
becomes the page URL and a null history URL means `about:blank`. A non-empty
base URL is injected as a `<base>` tag (except for base64 data) so relative
URLs resolve even when the page URL is `about:blank`. `encoding` of `base64` is
decoded before handing the data to the engine.

## Current limits

- Frames are snapshots taken when a load finishes and after a resize. Animation
  and scrolling do not stream new frames yet.
- Input is not forwarded into the page; a WebView is display-only for now.
- `WebViewClient.shouldOverrideUrlLoading` is not consulted; every navigation
  goes to the engine.
- The helper needs an X server; it starts its own `Xvfb` for that.