# Multi-stage Dockerfile for building and optionally running BeaconWeb on Linux
# Produces Ubuntu 22.04-compatible .deb and .AppImage bundles without installing
# GTK/WebKitGTK or Rust toolchains on the host machine.

FROM ubuntu:22.04 AS builder

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update -qq && apt-get install -y -qq \
    build-essential curl wget file patchelf pkg-config \
    libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
    librsvg2-dev libssl-dev libxdo-dev libfuse2 ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"

RUN cargo install tauri-cli --version "^2" --locked

WORKDIR /work
COPY . /work

RUN cargo tauri icon icon.png
RUN cd /work/src-tauri && cargo test
RUN APPIMAGE_EXTRACT_AND_RUN=1 cargo tauri build --bundles deb,appimage

# Lightweight runtime stage with the built BeaconWeb binary and GTK/WebKitGTK runtime
FROM ubuntu:22.04 AS runtime

ENV DEBIAN_FRONTEND=noninteractive
ENV WEBKIT_DISABLE_DMABUF_RENDERER=1

RUN apt-get update -qq && apt-get install -y -qq \
    libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 \
    ca-certificates xdg-utils fonts-noto-color-emoji \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /work/src-tauri/target/release/bundle/deb/*.deb /tmp/
RUN apt-get update -qq && apt-get install -y -qq /tmp/*.deb && rm -rf /tmp/*.deb /var/lib/apt/lists/*

# Also keep built distributable bundles accessible inside /dist
COPY --from=builder /work/src-tauri/target/release/bundle/deb/*.deb /dist/
COPY --from=builder /work/src-tauri/target/release/bundle/appimage/*.AppImage /dist/

ENTRYPOINT ["beaconweb"]
