FROM auser/hologram-devcontainer:latest as dev

# Set environment variables for the container
ENV RUST_BACKTRACE=1

# Install mold linker for faster linking (up to 5-10x faster than default ld)
# and sccache for caching compiled crates across clean builds
USER root
ARG MOLD_VERSION=2.34.1
ARG SCCACHE_VERSION=0.12.0
RUN ARCH=$(uname -m) && \
    # Install mold
    if [ "$ARCH" = "x86_64" ]; then MOLD_ARCH="x86_64"; else MOLD_ARCH="aarch64"; fi && \
    curl -sL "https://github.com/rui314/mold/releases/download/v${MOLD_VERSION}/mold-${MOLD_VERSION}-${MOLD_ARCH}-linux.tar.gz" | tar xz -C /tmp && \
    mv /tmp/mold-${MOLD_VERSION}-${MOLD_ARCH}-linux/bin/mold /usr/local/bin/ && \
    mv /tmp/mold-${MOLD_VERSION}-${MOLD_ARCH}-linux/lib/mold /usr/local/lib/ && \
    rm -rf /tmp/mold-${MOLD_VERSION}-${MOLD_ARCH}-linux && \
    ln -sf /usr/local/bin/mold /usr/local/lib/mold/ld && \
    # Install sccache
    curl -sL "https://github.com/mozilla/sccache/releases/download/v${SCCACHE_VERSION}/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl.tar.gz" | tar xz -C /tmp && \
    mv /tmp/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl/sccache /usr/local/bin/ && \
    rm -rf /tmp/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl

# Install GitHub CLI, LaTeX, and other repository dependencies
RUN apt-get update && apt-get install -y \
    curl \
    gnupg \
    && curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg \
    | gpg --dearmor -o /usr/share/keyrings/githubcli-archive-keyring.gpg \
    && chmod go+r /usr/share/keyrings/githubcli-archive-keyring.gpg \
    && echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
    | tee /etc/apt/sources.list.d/github-cli.list > /dev/null \
    && apt-get update \
    && apt-get install -y \
    gh \
    texlive-latex-base \
    texlive-latex-extra \
    texlive-fonts-recommended \
    texlive-fonts-extra \
    texlive-bibtex-extra \
    texlive-science \
    texlive-pictures \
    biber \
    latexmk \
    make \
    && rm -rf /var/lib/apt/lists/*

# Set the default user (if not already set in base image)
USER vscode

# Install Lean4 via elan
RUN curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf \
    | sh -s -- -y --default-toolchain none \
    && echo 'export PATH="$HOME/.elan/bin:$PATH"' >> /home/vscode/.zshrc \
    && echo 'export PATH="$HOME/.elan/bin:$PATH"' >> /home/vscode/.bashrc \
    && echo 'if command -v lean &> /dev/null; then LEAN_LIB_DIR=$(cd /workspace/lean 2>/dev/null && lean --print-libdir 2>/dev/null || echo ""); [ -n "$LEAN_LIB_DIR" ] && export LD_LIBRARY_PATH="$LEAN_LIB_DIR:$LD_LIBRARY_PATH"; fi' >> /home/vscode/.bashrc

ADD .devcontainer/dev/.zshrc /home/vscode/.zshrc
ADD .devcontainer/dev/.gitconfig /home/vscode/.gitconfig

# Set the working directory
WORKDIR /workspace
