# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.100.1
ARG DEBIAN_CODENAME=bookworm

FROM rust:${RUST_VERSION}-${DEBIAN_CODENAME} AS builder

ENV DEBIAN_FRONTEND=noninteractive \
	CARGO_TERM_COLOR=always \
	CARGO_INCREMENTAL=0

RUN apt-get update && apt-get install -y --no-install-recommends \
	build-essential \
	clang \
	llvm \
	cmake \
	pkg-config \
	libgtk-3-dev \
	libwebkit2gtk-4.1-dev \
	libayatana-appindicator3-dev \
	librsvg2-dev \
	libssl-dev \
	libxdo-dev \
	ca-certificates \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

COPY Cargo.toml Cargo.lock* rust-toolchain.toml ./

COPY crates/ ./crates/
COPY apps/ ./apps/
COPY xtask/ ./xtask/

RUN find crates apps xtask -name "*.rs" -type f -delete \
	&& for dir in crates/*/* apps/* xtask; do \
	if [ -f "$dir/Cargo.toml" ]; then \
	mkdir -p "$dir/src"; \
	if grep -q '\[\[bin\]\]' "$dir/Cargo.toml"; then \
	echo "fn main() {}" > "$dir/src/main.rs"; \
	else \
	echo "" > "$dir/src/lib.rs"; \
	fi; \
	fi; \
	done

RUN --mount=type=cache,target=/usr/local/cargo/registry \
	--mount=type=cache,target=/usr/local/cargo/git \
	--mount=type=cache,target=/workspace/target \
	cargo build --workspace --release --locked

COPY crates/ ./crates/
COPY apps/ ./apps/
COPY xtask/ ./xtask/

RUN --mount=type=cache,target=/usr/local/cargo/registry \
	--mount=type=cache,target=/usr/local/cargo/git \
	--mount=type=cache,target=/workspace/target \
	find crates apps xtask -name "*.rs" -exec touch {} + \
	&& cargo build --workspace --release --locked \
	&& mkdir -p /out/bin \
	&& find /workspace/target/release -maxdepth 1 -type f -executable ! -name "*.d" ! -name "*.so" -exec cp -t /out/bin/ {} +

FROM debian:${DEBIAN_CODENAME}-slim AS runtime

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
	libgtk-3-0 \
	libwebkit2gtk-4.1-0 \
	libayatana-appindicator3-1 \
	librsvg2-2 \
	libssl3 \
	libxdo3 \
	ca-certificates \
	&& rm -rf /var/lib/apt/lists/*

COPY --from=builder /out/bin/ /usr/local/bin/

WORKDIR /app
