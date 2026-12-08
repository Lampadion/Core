# syntax=docker/dockerfile:1

FROM rust:1.100.1-bookworm

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
	build-essential \
	clang \
	llvm \
	cmake \
	pkg-config \
	python3 \
	curl \
	git \
	sudo \
	libgtk-3-dev \
	libwebkit2gtk-4.1-dev \
	libayatana-appindicator3-dev \
	librsvg2-dev \
	libssl-dev \
	libxdo-dev \
	ca-certificates \
	&& rm -rf /var/lib/apt/lists/*

# Rust components
RUN rustup component add \
	rustfmt \
	clippy

# Development user
RUN useradd -m -s /bin/bash vscode \
	&& echo "vscode ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/vscode \
	&& chmod 0440 /etc/sudoers.d/vscode

# Cargo environment
ENV CARGO_HOME=/home/vscode/.cargo
ENV CARGO_TARGET_DIR=/cargo-target

RUN mkdir -p /home/vscode/.cargo /cargo-target \
	&& chown -R vscode:vscode /home/vscode /cargo-target

USER vscode

WORKDIR /workspace
