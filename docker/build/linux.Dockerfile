# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.100.1
ARG DEBIAN_CODENAME=bookworm
ARG CARGO_ABOUT_VERSION=0.9.3

FROM rust:${RUST_VERSION}-${DEBIAN_CODENAME} AS builder

ENV DEBIAN_FRONTEND=noninteractive \
	CARGO_TERM_COLOR=always \
	CARGO_INCREMENTAL=0

RUN apt-get update && apt-get install -y --no-install-recommends \
	build-essential \
	ca-certificates \
	clang \
	cmake \
	libayatana-appindicator3-dev \
	libgtk-3-dev \
	librsvg2-dev \
	libssl-dev \
	libwebkit2gtk-4.1-dev \
	libxdo-dev \
	llvm \
	pkg-config \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY about.toml about.hbs ./
COPY crates/ ./crates/
COPY apps/desktop/ ./apps/desktop/
COPY apps/web/ ./apps/web/
COPY xtask/ ./xtask/

ARG CARGO_ABOUT_VERSION
RUN --mount=type=cache,target=/usr/local/cargo/registry \
	--mount=type=cache,target=/usr/local/cargo/git \
	--mount=type=cache,target=/workspace/target \
	mkdir -p /out \
	&& cargo install --locked cargo-about --version "${CARGO_ABOUT_VERSION}" --features cli \
	&& cargo build --release --locked \
		--package lampadion-launcher \
		--package lampadion-host \
		--package lampadion-gui \
		--package lampadion-cli \
	&& cargo about generate --locked \
		--output-file /out/THIRD-PARTY-LICENSES.html about.hbs \
	&& install -Dm755 -t /out/bin \
		target/release/lampadion \
		target/release/lampadion-host \
		target/release/lampadion-gui \
		target/release/lampadion-cli

FROM debian:${DEBIAN_CODENAME}-slim AS runtime

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
	ca-certificates \
	libayatana-appindicator3-1 \
	libgtk-3-0 \
	librsvg2-2 \
	libssl3 \
	libwebkit2gtk-4.1-0 \
	libxdo3 \
	&& rm -rf /var/lib/apt/lists/* \
	&& useradd --create-home --shell /usr/sbin/nologin lampadion

COPY --from=builder /out/bin/ /usr/local/bin/
COPY --from=builder /out/THIRD-PARTY-LICENSES.html /usr/local/share/doc/lampadion/
COPY LICENSE /usr/local/share/doc/lampadion/

USER lampadion
WORKDIR /home/lampadion

CMD ["lampadion"]
