# rbtop as a container image: the static release binary, nothing else.
#   docker build -t rbtop --build-arg VERSION=0.6.1 .
# The first stage always runs on the build machine and only downloads and checks
# the archive, so arm64 images need no emulation.
FROM --platform=$BUILDPLATFORM alpine:3@sha256:deacde40308b959536d03736c06b3d40e090189155a25fe244ec5c606cf9dc2e AS fetch
ARG VERSION
ARG TARGETARCH
WORKDIR /dl
RUN set -eu; \
    [ -n "$VERSION" ] || { echo "missing --build-arg VERSION=x.y.z"; exit 1; }; \
    case "$TARGETARCH" in \
      amd64) t=x86_64-unknown-linux-musl ;; \
      arm64) t=aarch64-unknown-linux-musl ;; \
      *) echo "no release binary for $TARGETARCH"; exit 1 ;; \
    esac; \
    f="rbtop-v$VERSION-$t.tar.gz"; \
    u="https://github.com/gbomacfly/rbtop/releases/download/v$VERSION"; \
    wget -q "$u/$f" "$u/$f.sha256"; \
    sha256sum -c "$f.sha256"; \
    mkdir -p x /out/usr/bin /out/usr/share/rbtop /out/usr/share/doc/rbtop /out/root/.config/rbtop /out/etc; \
    tar xzf "$f" -C x; \
    install -m755 x/rbtop /out/usr/bin/rbtop; \
    cp -r x/themes /out/usr/share/rbtop/; \
    cp x/LICENSE /out/usr/share/doc/rbtop/; \
    echo 'root:x:0:0:root:/root:/usr/bin/rbtop' > /out/etc/passwd

FROM scratch
COPY --from=fetch /out/ /
ENV HOME=/root TERM=xterm-256color
ENTRYPOINT ["/usr/bin/rbtop"]
