#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <gtk/gtk.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <unistd.h>
#include <webkit2/webkit2.h>

typedef struct {
    guint32 id;
    GtkWidget *window;
    WebKitWebView *web;
    guint32 width;
    guint32 height;
} EngineView;

typedef struct {
    guint32 id;
} SnapshotRequest;

static GHashTable *views;
static GByteArray *inbuf;

static gboolean write_all(const void *data, gsize len) {
    const guchar *cursor = data;
    while (len > 0) {
        ssize_t written = write(STDOUT_FILENO, cursor, len);
        if (written < 0) {
            if (errno == EINTR) {
                continue;
            }
            return FALSE;
        }
        cursor += written;
        len -= (gsize)written;
    }
    return TRUE;
}

static gboolean send_event(const char *name, guint32 view, guint32 argc,
                           const void *const *payloads, const gsize *lengths) {
    GString *header = g_string_new(NULL);
    g_string_append_printf(header, "EVT %s %u %u", name, view, argc);
    for (guint32 i = 0; i < argc; i++) {
        g_string_append_printf(header, " %zu", lengths[i]);
    }
    g_string_append_c(header, '\n');
    gboolean ok = write_all(header->str, header->len);
    g_string_free(header, TRUE);
    if (!ok) {
        return FALSE;
    }
    for (guint32 i = 0; i < argc; i++) {
        if (!write_all(payloads[i], lengths[i])) {
            return FALSE;
        }
    }
    return TRUE;
}

static void send_text(const char *name, guint32 view, const char *text) {
    gsize length = text ? strlen(text) : 0;
    const void *payload = text ? text : "";
    send_event(name, view, 1, &payload, &length);
}

static void send_text3(const char *name, guint32 view, const char *first,
                       const char *second, const char *third) {
    gsize lengths[3] = {first ? strlen(first) : 0, second ? strlen(second) : 0,
                        third ? strlen(third) : 0};
    const void *payloads[3] = {first ? first : "", second ? second : "",
                               third ? third : ""};
    send_event(name, view, 3, payloads, lengths);
}

static cairo_status_t png_sink(void *closure, const unsigned char *data,
                               unsigned int length) {
    g_byte_array_append((GByteArray *)closure, data, length);
    return CAIRO_STATUS_SUCCESS;
}

static void snapshot_finished(GObject *object, GAsyncResult *result,
                              gpointer user_data) {
    SnapshotRequest *request = user_data;
    GError *error = NULL;
    cairo_surface_t *surface = webkit_web_view_get_snapshot_finish(
        WEBKIT_WEB_VIEW(object), result, &error);
    if (!surface) {
        if (error) {
            g_printerr("webengine: snapshot failed: %s\n", error->message);
            g_error_free(error);
        }
        g_free(request);
        return;
    }

    cairo_surface_flush(surface);
    int width = cairo_image_surface_get_width(surface);
    int height = cairo_image_surface_get_height(surface);
    if (width > 0 && height > 0 && g_hash_table_contains(views, GUINT_TO_POINTER(request->id))) {
        GByteArray *png = g_byte_array_new();
        if (cairo_surface_write_to_png_stream(surface, png_sink, png) ==
            CAIRO_STATUS_SUCCESS) {
            char width_text[16];
            char height_text[16];
            snprintf(width_text, sizeof width_text, "%d", width);
            snprintf(height_text, sizeof height_text, "%d", height);
            gsize lengths[3] = {strlen(width_text), strlen(height_text), png->len};
            const void *payloads[3] = {width_text, height_text, png->data};
            send_event("frame", request->id, 3, payloads, lengths);
        }
        g_byte_array_free(png, TRUE);
    }
    cairo_surface_destroy(surface);
    g_free(request);
}

static void request_snapshot(EngineView *view) {
    if (view->width == 0 || view->height == 0) {
        return;
    }
    SnapshotRequest *request = g_new0(SnapshotRequest, 1);
    request->id = view->id;
    webkit_web_view_get_snapshot(view->web, WEBKIT_SNAPSHOT_REGION_VISIBLE,
                                 WEBKIT_SNAPSHOT_OPTIONS_NONE, NULL,
                                 snapshot_finished, request);
}

static gboolean snapshot_timeout(gpointer user_data) {
    guint32 id = GPOINTER_TO_UINT(user_data);
    EngineView *view = g_hash_table_lookup(views, GUINT_TO_POINTER(id));
    if (view) {
        request_snapshot(view);
    }
    return G_SOURCE_REMOVE;
}

static void view_load_changed(WebKitWebView *web, WebKitLoadEvent event,
                              gpointer user_data) {
    EngineView *view = user_data;
    const char *uri = webkit_web_view_get_uri(web);
    if (event == WEBKIT_LOAD_STARTED) {
        send_text("started", view->id, uri ? uri : "about:blank");
    } else if (event == WEBKIT_LOAD_COMMITTED) {
        send_text("url", view->id, uri ? uri : "about:blank");
    } else if (event == WEBKIT_LOAD_FINISHED) {
        send_text("finished", view->id, uri ? uri : "about:blank");
        request_snapshot(view);
    }
}

static void view_load_failed(WebKitWebView *web, WebKitLoadEvent event,
                             const char *uri, GError *error,
                             gpointer user_data) {
    (void)web;
    (void)event;
    (void)uri;
    EngineView *view = user_data;
    char code[16];
    snprintf(code, sizeof code, "%d", error->code);
    send_text3("failed", view->id, code, error->message ? error->message : "",
               uri ? uri : "");
}

static void view_progress_changed(GObject *object, GParamSpec *spec,
                                  gpointer user_data) {
    (void)object;
    (void)spec;
    EngineView *view = user_data;
    double progress = webkit_web_view_get_estimated_load_progress(view->web);
    char text[16];
    snprintf(text, sizeof text, "%d", (int)(progress * 100.0));
    send_text("progress", view->id, text);
}

static void view_title_changed(GObject *object, GParamSpec *spec,
                               gpointer user_data) {
    (void)object;
    (void)spec;
    EngineView *view = user_data;
    send_text("title", view->id, webkit_web_view_get_title(view->web));
}

static void view_uri_changed(GObject *object, GParamSpec *spec,
                             gpointer user_data) {
    (void)object;
    (void)spec;
    EngineView *view = user_data;
    send_text("url", view->id, webkit_web_view_get_uri(view->web));
}

static EngineView *ensure_view(guint32 id) {
    EngineView *existing = g_hash_table_lookup(views, GUINT_TO_POINTER(id));
    if (existing) {
        return existing;
    }

    EngineView *view = g_new0(EngineView, 1);
    view->id = id;
    view->window = gtk_offscreen_window_new();
    view->web = WEBKIT_WEB_VIEW(webkit_web_view_new());
    gtk_widget_set_size_request(GTK_WIDGET(view->web), 0, 0);
    gtk_container_add(GTK_CONTAINER(view->window), GTK_WIDGET(view->web));
    gtk_widget_show_all(view->window);

    g_signal_connect(view->web, "load-changed", G_CALLBACK(view_load_changed), view);
    g_signal_connect(view->web, "load-failed", G_CALLBACK(view_load_failed), view);
    g_signal_connect(view->web, "notify::estimated-load-progress",
                     G_CALLBACK(view_progress_changed), view);
    g_signal_connect(view->web, "notify::title", G_CALLBACK(view_title_changed), view);
    g_signal_connect(view->web, "notify::uri", G_CALLBACK(view_uri_changed), view);

    g_hash_table_insert(views, GUINT_TO_POINTER(id), view);
    return view;
}

static void resize_view(EngineView *view, guint32 width, guint32 height) {
    if (view->width == width && view->height == height) {
        return;
    }
    view->width = width;
    view->height = height;
    gtk_widget_set_size_request(GTK_WIDGET(view->web), (int)width, (int)height);
    gtk_widget_set_size_request(view->window, (int)width, (int)height);
    gtk_window_resize(GTK_WINDOW(view->window), (int)width, (int)height);
    g_timeout_add(100, snapshot_timeout, GUINT_TO_POINTER(view->id));
}

static void destroy_view(guint32 id) {
    EngineView *view = g_hash_table_lookup(views, GUINT_TO_POINTER(id));
    if (!view) {
        return;
    }
    g_hash_table_remove(views, GUINT_TO_POINTER(id));
    gtk_widget_destroy(view->window);
    g_free(view);
}

static char *inject_base_tag(const char *data, const char *base) {
    GString *out = g_string_new(NULL);
    const char *head = g_strstr_len(data, -1, "<head");
    if (head) {
        const char *close = strchr(head, '>');
        if (close) {
            g_string_append_len(out, data, (gssize)(close - data + 1));
            g_string_append_printf(out, "<base href=\"%s\">", base);
            g_string_append(out, close + 1);
            return g_string_free(out, FALSE);
        }
    }
    g_string_append_printf(out, "<base href=\"%s\">", base);
    g_string_append(out, data);
    return g_string_free(out, FALSE);
}

static void load_data(EngineView *view, const char *base, const char *data,
                      const char *mime_type, const char *encoding,
                      const char *history_url) {
    const char *effective_mime = (mime_type && *mime_type) ? mime_type : "text/html";
    GBytes *bytes = NULL;
    if (encoding && strcmp(encoding, "base64") == 0) {
        gsize length = 0;
        guchar *raw = g_base64_decode(data, &length);
        bytes = g_bytes_new_take(raw, length);
    } else if (base && *base) {
        char *with_base = inject_base_tag(data, base);
        bytes = g_bytes_new_take(with_base, strlen(with_base));
    } else {
        bytes = g_bytes_new(data, strlen(data));
    }
    const char *base_uri = (history_url && *history_url) ? history_url : NULL;
    webkit_web_view_load_bytes(view->web, bytes, effective_mime,
                               (encoding && *encoding && strcmp(encoding, "base64") != 0)
                                   ? encoding
                                   : "utf-8",
                               base_uri);
    g_bytes_unref(bytes);
}

static void dispatch_command(const char *name, guint32 id, guint32 argc,
                             char **args) {
    if (strcmp(name, "shutdown") == 0) {
        gtk_main_quit();
        return;
    }
    if (strcmp(name, "destroy") == 0) {
        destroy_view(id);
        return;
    }
    if (strcmp(name, "resize") == 0) {
        if (argc >= 2) {
            resize_view(ensure_view(id), (guint32)strtoul(args[0], NULL, 10),
                        (guint32)strtoul(args[1], NULL, 10));
        }
        return;
    }

    EngineView *view = ensure_view(id);
    if (strcmp(name, "load_url") == 0 && argc >= 1) {
        webkit_web_view_load_uri(view->web, args[0]);
    } else if (strcmp(name, "load_data") == 0 && argc >= 5) {
        load_data(view, args[0], args[1], args[2], args[3], args[4]);
    } else if (strcmp(name, "reload") == 0) {
        webkit_web_view_reload(view->web);
    } else if (strcmp(name, "stop") == 0) {
        webkit_web_view_stop_loading(view->web);
    } else if (strcmp(name, "back") == 0) {
        if (webkit_web_view_can_go_back(view->web)) {
            webkit_web_view_go_back(view->web);
        }
    } else if (strcmp(name, "forward") == 0) {
        if (webkit_web_view_can_go_forward(view->web)) {
            webkit_web_view_go_forward(view->web);
        }
    } else if (strcmp(name, "snapshot") == 0) {
        request_snapshot(view);
    }
}

static void process_commands(void) {
    for (;;) {
        gsize header_end = 0;
        while (header_end < inbuf->len && inbuf->data[header_end] != '\n') {
            header_end++;
        }
        if (header_end >= inbuf->len) {
            return;
        }

        char *header = g_strndup((const char *)inbuf->data, header_end);
        char **tokens = g_strsplit_set(header, " ", -1);
        guint token_count = g_strv_length(tokens);
        gboolean valid = token_count >= 4 && strcmp(tokens[0], "CMD") == 0;
        char *name = valid ? g_strdup(tokens[1]) : NULL;
        guint32 id = valid ? (guint32)strtoul(tokens[2], NULL, 10) : 0;
        guint32 argc = valid ? (guint32)strtoul(tokens[3], NULL, 10) : 0;

        gsize payload_length = 0;
        gsize *lengths = g_new0(gsize, argc ? argc : 1);
        if (valid) {
            if (token_count < 4 + argc) {
                valid = FALSE;
            } else {
                for (guint32 i = 0; i < argc; i++) {
                    lengths[i] = (gsize)strtoul(tokens[4 + i], NULL, 10);
                    payload_length += lengths[i];
                }
            }
        }
        g_strfreev(tokens);
        g_free(header);

        if (!valid) {
            g_printerr("webengine: dropping malformed command\n");
            g_byte_array_remove_range(inbuf, 0, header_end + 1);
            g_free(lengths);
            g_free(name);
            continue;
        }
        if (inbuf->len < header_end + 1 + payload_length) {
            g_free(lengths);
            g_free(name);
            return;
        }

        char **args = g_new0(char *, argc ? argc : 1);
        gsize offset = header_end + 1;
        for (guint32 i = 0; i < argc; i++) {
            args[i] = g_strndup((const char *)inbuf->data + offset, lengths[i]);
            offset += lengths[i];
        }
        dispatch_command(name, id, argc, args);
        for (guint32 i = 0; i < argc; i++) {
            g_free(args[i]);
        }
        g_free(args);
        g_free(lengths);
        g_free(name);
        g_byte_array_remove_range(inbuf, 0, offset);
    }
}

static gboolean on_stdin_ready(GIOChannel *source, GIOCondition condition,
                               gpointer user_data) {
    (void)source;
    (void)user_data;
    static gboolean processing = FALSE;

    if (condition & (G_IO_ERR | G_IO_NVAL)) {
        gtk_main_quit();
        return FALSE;
    }
    if (processing) {
        return TRUE;
    }
    processing = TRUE;

    guchar buffer[65536];
    ssize_t read_count = read(STDIN_FILENO, buffer, sizeof buffer);
    if (read_count > 0) {
        g_byte_array_append(inbuf, buffer, (guint)read_count);
        process_commands();
    }

    processing = FALSE;
    if (read_count == 0) {
        gtk_main_quit();
        return FALSE;
    }
    if (read_count < 0 && errno != EINTR && errno != EAGAIN) {
        gtk_main_quit();
        return FALSE;
    }
    return TRUE;
}

static void start_xvfb(const char *display) {
    int number = atoi(display + (display[0] == ':' ? 1 : 0));
    char socket_path[64];
    snprintf(socket_path, sizeof socket_path, "/tmp/.X11-unix/X%d", number);
    if (access(socket_path, F_OK) == 0) {
        return;
    }

    pid_t pid = fork();
    if (pid == 0) {
        execlp("Xvfb", "Xvfb", display, "-screen", "0", "1280x1024x24",
               "-nolisten", "tcp", (char *)NULL);
        _exit(127);
    }
    for (int attempt = 0; attempt < 100; attempt++) {
        if (access(socket_path, F_OK) == 0) {
            return;
        }
        usleep(50000);
    }
    g_printerr("webengine: Xvfb did not start on %s\n", display);
}

int main(int argc, char **argv) {
    const char *display = NULL;
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--display") == 0 && i + 1 < argc) {
            display = argv[++i];
        }
    }

    prctl(PR_SET_PDEATHSIG, SIGTERM);

    if (display && display[0] == ':') {
        start_xvfb(display);
        setenv("DISPLAY", display, 1);
    }

    if (!gtk_init_check(&argc, &argv)) {
        g_printerr("webengine: gtk_init failed\n");
        return 1;
    }

    views = g_hash_table_new(g_direct_hash, g_direct_equal);
    inbuf = g_byte_array_new();
    GIOChannel *channel = g_io_channel_unix_new(STDIN_FILENO);
    g_io_add_watch(channel, G_IO_IN | G_IO_HUP | G_IO_ERR, on_stdin_ready, NULL);

    g_printerr("webengine: ready (webkit2gtk %d.%d.%d)\n", webkit_get_major_version(),
               webkit_get_minor_version(), webkit_get_micro_version());
    gtk_main();
    return 0;
}