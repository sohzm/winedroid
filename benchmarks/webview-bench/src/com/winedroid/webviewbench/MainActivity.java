package com.winedroid.webviewbench;

import android.app.Activity;
import android.graphics.Bitmap;
import android.os.Bundle;
import android.view.View;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.TextView;

public class MainActivity extends Activity {
    private WebView webView;
    private WebSettings settings;
    private TextView urlView;
    private TextView origView;
    private TextView progressView;
    private TextView historyView;
    private TextView settingsView;
    private TextView clientView;
    private TextView countersView;
    private TextView responseView;
    private TextView errorView;

    private int pageStarted;
    private int pageFinished;
    private int titles;
    private int progressHits;
    private boolean clientsSet;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        urlView = (TextView) findViewById(R.id.urlView);
        origView = (TextView) findViewById(R.id.origView);
        progressView = (TextView) findViewById(R.id.progressView);
        historyView = (TextView) findViewById(R.id.historyView);
        settingsView = (TextView) findViewById(R.id.settingsView);
        clientView = (TextView) findViewById(R.id.clientView);
        countersView = (TextView) findViewById(R.id.countersView);
        responseView = (TextView) findViewById(R.id.responseView);
        errorView = (TextView) findViewById(R.id.errorView);

        webView = (WebView) findViewById(R.id.webView);
        settings = webView.getSettings();

        bind(R.id.loadButton, new Runnable() {
            @Override
            public void run() {
                webView.loadUrl("about:blank");
                update();
            }
        });
        bind(R.id.htmlButton, new Runnable() {
            @Override
            public void run() {
                webView.loadDataWithBaseURL(
                        "https://bench.local/",
                        "<html><body><h1>bench</h1></body></html>",
                        "text/html",
                        "utf-8",
                        null);
                update();
            }
        });
        bind(R.id.htmlUrlButton, new Runnable() {
            @Override
            public void run() {
                webView.loadDataWithBaseURL(
                        "https://base.example/",
                        "<html><body><h1>bench</h1></body></html>",
                        "text/html",
                        "utf-8",
                        "https://bench.local/");
                update();
            }
        });
        bind(R.id.backButton, new Runnable() {
            @Override
            public void run() {
                webView.goBack();
                update();
            }
        });
        bind(R.id.forwardButton, new Runnable() {
            @Override
            public void run() {
                webView.goForward();
                update();
            }
        });
        bind(R.id.reloadButton, new Runnable() {
            @Override
            public void run() {
                webView.reload();
                update();
            }
        });
        bind(R.id.clearButton, new Runnable() {
            @Override
            public void run() {
                webView.clearHistory();
                update();
            }
        });
        bind(R.id.jsButton, new Runnable() {
            @Override
            public void run() {
                settings.setJavaScriptEnabled(!settings.getJavaScriptEnabled());
                update();
            }
        });
        bind(R.id.destroyButton, new Runnable() {
            @Override
            public void run() {
                webView.destroy();
                urlView.setText("url=destroyed");
                origView.setText("orig=destroyed");
                progressView.setText("progress=destroyed");
                historyView.setText("back=destroyed forward=destroyed");
            }
        });
        bind(R.id.fontsButton, new Runnable() {
            @Override
            public void run() {
                settings.setDefaultFontSize(100);
                settings.setDefaultFixedFontSize(80);
                settings.setMinimumFontSize(0);
                settings.setTextZoom(150);
                update();
            }
        });
        bind(R.id.clientsButton, new Runnable() {
            @Override
            public void run() {
                webView.setWebViewClient(new CountingClient());
                webView.setWebChromeClient(new CountingChrome());
                clientsSet = true;
                update();
            }
        });
        bind(R.id.responseButton, new Runnable() {
            @Override
            public void run() {
                WebResourceResponse response =
                        new WebResourceResponse("text/html", "utf-8", 200, "OK", null, null);
                try {
                    response.setStatusCodeAndReasonPhrase(404, "Not Found");
                } catch (IllegalArgumentException error) {
                    responseView.setText("response=rejected");
                    update();
                    return;
                }
                responseView.setText(
                        "response="
                                + response.getStatusCode()
                                + ":"
                                + response.getMimeType()
                                + ":"
                                + response.getReasonPhrase());
                update();
            }
        });
        bind(R.id.badResponseButton, new Runnable() {
            @Override
            public void run() {
                WebResourceResponse response =
                        new WebResourceResponse("text/html", "utf-8", null);
                try {
                    response.setStatusCodeAndReasonPhrase(302, "Found");
                    errorView.setText("bad=accepted");
                } catch (IllegalArgumentException error) {
                    errorView.setText("bad=IllegalArgumentException");
                }
                update();
            }
        });

        update();
    }

    private void bind(int id, final Runnable action) {
        Button button = (Button) findViewById(id);
        button.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                action.run();
            }
        });
    }

    private void update() {
        urlView.setText("url=" + webView.getUrl());
        origView.setText("orig=" + webView.getOriginalUrl());
        progressView.setText("progress=" + webView.getProgress());
        historyView.setText(
                "back=" + webView.canGoBack() + " forward=" + webView.canGoForward());
        settingsView.setText(
                "js="
                        + settings.getJavaScriptEnabled()
                        + " textZoom="
                        + settings.getTextZoom()
                        + " font="
                        + settings.getDefaultFontSize()
                        + " fixed="
                        + settings.getDefaultFixedFontSize()
                        + " min="
                        + settings.getMinimumFontSize());
        clientView.setText("clients=" + (clientsSet ? "set" : "unset"));
        countersView.setText(
                "counters started="
                        + pageStarted
                        + " finished="
                        + pageFinished
                        + " titles="
                        + titles
                        + " progress="
                        + progressHits);
    }

    private class CountingClient extends WebViewClient {
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            return false;
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, String url) {
            return false;
        }

        @Override
        public void onPageStarted(WebView view, String url, Bitmap favicon) {
            pageStarted++;
            update();
        }

        @Override
        public void onPageFinished(WebView view, String url) {
            pageFinished++;
            update();
        }

        @Override
        public void onReceivedError(
                WebView view, WebResourceRequest request, WebResourceError error) {
            update();
        }
    }

    private class CountingChrome extends WebChromeClient {
        @Override
        public void onProgressChanged(WebView view, int newProgress) {
            progressHits++;
            update();
        }

        @Override
        public void onReceivedTitle(WebView view, String title) {
            titles++;
            update();
        }
    }
}