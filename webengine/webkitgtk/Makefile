CC ?= cc
PKGS := gtk+-3.0 webkit2gtk-4.1
CFLAGS ?= -O2 -Wall -Wextra
CFLAGS += $(shell pkg-config --cflags $(PKGS))
LIBS := $(shell pkg-config --libs $(PKGS))

winedroid-webengine: webengine.c
	$(CC) $(CFLAGS) -o $@ $< $(LIBS)

clean:
	rm -f winedroid-webengine

.PHONY: clean
