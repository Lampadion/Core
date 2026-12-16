# syntax=docker/dockerfile:1

ARG MISE_VERSION=2026.12.8
FROM ghcr.io/jdx/mise:${MISE_VERSION} AS mise

FROM rust:1.100.1-bookworm

COPY --from=mise /usr/local/bin/mise /usr/local/bin/mise

ENV DEBIAN_FRONTEND=noninteractive \
	CARGO_HOME=/home/vscode/.cargo \
	CARGO_TARGET_DIR=/cargo-target \
	CARGO_TERM_COLOR=always \
	MISE_DATA_DIR=/home/vscode/.local/share/mise \
	MISE_CACHE_DIR=/home/vscode/.cache/mise \
	MISE_YES=1 \
	PATH=/home/vscode/.local/share/mise/shims:$PATH

RUN apt-get update && apt-get install -y --no-install-recommends \
	bash-completion \
	build-essential \
	ca-certificates \
	clang \
	cmake \
	curl \
	git \
	libatomic1 \
	libayatana-appindicator3-dev \
	libgtk-3-dev \
	librsvg2-dev \
	libssl-dev \
	libwebkit2gtk-4.1-dev \
	libxdo-dev \
	llvm \
	pkg-config \
	python3 \
	python3-venv \
	sudo \
	unzip \
	xz-utils \
	zstd \
	&& rm -rf /var/lib/apt/lists/*

RUN rustup component add rustfmt clippy rust-analyzer llvm-tools-preview \
	&& rustup target add wasm32-unknown-unknown

RUN useradd -m -s /bin/bash vscode \
	&& echo "vscode ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/vscode \
	&& chmod 0440 /etc/sudoers.d/vscode \
	&& mkdir -p /workspace /cargo-target \
		/home/vscode/.cargo/registry \
		/home/vscode/.cargo/git \
		/home/vscode/.local/share/mise \
		/home/vscode/.cache/mise \
	&& chown -R vscode:vscode /workspace /cargo-target /home/vscode

USER vscode
WORKDIR /workspace

COPY --chown=vscode:vscode .mise.toml mise.lock rust-toolchain.toml ./
COPY --chown=vscode:vscode .mise/locks/ .mise/locks/

RUN mise trust /workspace/.mise.toml \
	&& mise install --locked \
	&& mise lock --check \
	&& mise exec -- rustc --version \
	&& mise exec -- dx --version \
	&& mise exec -- node --version \
	&& mise exec -- python --version \
	&& mise exec -- reuse --version

RUN mkdir -p /home/vscode/.local/share/bash-completion/completions \
	&& mise completion bash > /home/vscode/.local/share/bash-completion/completions/mise \
	&& mise env -s bash >> /home/vscode/.bashrc

ENTRYPOINT ["/usr/local/bin/mise", "exec", "--"]
CMD ["bash"]
