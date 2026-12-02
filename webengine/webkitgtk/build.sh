#!/bin/sh
set -e
PKGS="gtk+-3.0 webkit2gtk-4.1"
CFLAGS=${CFLAGS:--O2 -Wall -Wextra}
cc $CFLAGS $(pkg-config --cflags $PKGS) -o winedroid-webengine webengine.c $(pkg-config --libs $PKGS)
