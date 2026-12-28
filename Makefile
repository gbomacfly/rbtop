PREFIX ?= /usr/local

build:
	cargo build --release

# portable: works with GNU install (Linux) and BSD install (macOS, no -D there)
install: build
	install -d $(DESTDIR)$(PREFIX)/bin
	install -m755 target/release/rbtop $(DESTDIR)$(PREFIX)/bin/rbtop
	install -d $(DESTDIR)$(PREFIX)/share/rbtop/themes
	install -m644 themes/*.theme $(DESTDIR)$(PREFIX)/share/rbtop/themes/
	install -d $(DESTDIR)$(PREFIX)/share/man/man1
	install -m644 rbtop.1 $(DESTDIR)$(PREFIX)/share/man/man1/rbtop.1
	install -d $(DESTDIR)$(PREFIX)/share/man/de/man1
	install -m644 rbtop.de.1 $(DESTDIR)$(PREFIX)/share/man/de/man1/rbtop.1
	# app menu entry (opens rbtop in a terminal), Linux desktops only
	if [ "$$(uname)" = Linux ]; then \
		install -d $(DESTDIR)$(PREFIX)/share/applications && \
		install -m644 packaging/linux/rbtop.desktop $(DESTDIR)$(PREFIX)/share/applications/rbtop.desktop; \
	fi

uninstall:
	rm -f $(DESTDIR)$(PREFIX)/bin/rbtop
	rm -rf $(DESTDIR)$(PREFIX)/share/rbtop
	rm -f $(DESTDIR)$(PREFIX)/share/man/man1/rbtop.1
	rm -f $(DESTDIR)$(PREFIX)/share/man/de/man1/rbtop.1
	rm -f $(DESTDIR)$(PREFIX)/share/applications/rbtop.desktop

.PHONY: build install uninstall
