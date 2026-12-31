# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#   make                  build
#   make test             unit tests
#   make selftest         is the box closed on this PC? (only looks)
#   make proof            the whole thing in a real box, against tests/site (needs mutter)
#   sudo make install     install (the RPM uses this too)
#   sudo make uninstall
#
# Phosphor Local AI only trusts programs in /usr/bin and /usr/libexec, and the tools file
# names /usr/bin/phosphor-search, so the default prefix is /usr.

PREFIX  ?= /usr
LIBEXEC := $(PREFIX)/libexec
ID      := io.github.the_cate_tech.PhosphorSearch
# Where cargo puts the programs: its own folder, unless the builder has set another.
OUT     := $(or $(CARGO_TARGET_DIR),target)/release
SIZES   := 16 24 32 48 64 128 256 512
CARGO_FLAGS ?= --locked

.PHONY: all test selftest proof licenses install uninstall tarballs clean

all:
	cargo build --release --workspace $(CARGO_FLAGS)

test:
	cargo test --workspace $(CARGO_FLAGS)

selftest: all
	$(OUT)/phosphor-search --selftest

proof: all
	bash tests/proof.sh $(OUT)/phosphor-search

licenses:
	bash build-aux/gen-third-party.sh

install:
	install -Dm755 $(OUT)/phosphor-search $(DESTDIR)$(PREFIX)/bin/phosphor-search
	install -Dm755 $(OUT)/phosphor-search-window $(DESTDIR)$(LIBEXEC)/phosphor-search-window
	install -Dm755 $(OUT)/phosphor-search-notice $(DESTDIR)$(LIBEXEC)/phosphor-search-notice
	install -Dm644 data/$(ID).desktop $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop
	install -Dm644 data/$(ID).metainfo.xml $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml
	install -Dm644 data/phosphor-search.tools.json $(DESTDIR)/usr/share/phosphor/tools/phosphor-search.json
	install -Dm644 docs/guide.md $(DESTDIR)/usr/share/phosphor/guides/phosphor-search.md
	install -Dm644 docs/phosphor-search.1 $(DESTDIR)$(PREFIX)/share/man/man1/phosphor-search.1
	install -Dm644 data/icons/hicolor/scalable/apps/$(ID).svg $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	for z in $(SIZES); do \
		install -Dm644 data/icons/hicolor/$${z}x$${z}/apps/$(ID).png \
			$(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; \
	done

uninstall:
	rm -f $(DESTDIR)$(PREFIX)/bin/phosphor-search $(DESTDIR)$(LIBEXEC)/phosphor-search-window $(DESTDIR)$(LIBEXEC)/phosphor-search-notice \
	      $(DESTDIR)$(PREFIX)/share/applications/$(ID).desktop $(DESTDIR)$(PREFIX)/share/metainfo/$(ID).metainfo.xml \
	      $(DESTDIR)$(PREFIX)/share/man/man1/phosphor-search.1 $(DESTDIR)/usr/share/phosphor/tools/phosphor-search.json \
	      $(DESTDIR)/usr/share/phosphor/guides/phosphor-search.md \
	      $(DESTDIR)$(PREFIX)/share/icons/hicolor/scalable/apps/$(ID).svg
	for z in $(SIZES); do rm -f $(DESTDIR)$(PREFIX)/share/icons/hicolor/$${z}x$${z}/apps/$(ID).png; done

tarballs:
	bash build-aux/make-tarballs.sh

clean:
	cargo clean
