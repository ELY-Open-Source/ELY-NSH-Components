# Debian 13 for the gate and the Linux window tests: NSH 0.12 needs glibc 2.39 and GTK 4.14. Rust and cargo come from the host.
FROM docker.io/library/debian:13
RUN apt-get update -q && apt-get install -y -q --no-install-recommends \
    build-essential pkg-config ca-certificates curl git python3 procps tini \
    clang llvm libclang-dev libgtk-4-dev libwebkitgtk-6.0-dev xvfb xauth at-spi2-core dbus dbus-x11 \
    gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-libav gvfs gvfs-backends fonts-noto-color-emoji \
  && rm -rf /var/lib/apt/lists/*
RUN curl -sSL --fail -o /tmp/nsh.tar.gz https://github.com/longbridge/nsh/releases/download/v0.12.0/nsh-linux-x86_64.tar.gz \
  && echo "51bfac1ad4a0cda659142aa786fb90de2f141ef26c8c93571348c13a9a693cb0  /tmp/nsh.tar.gz" | sha256sum -c - \
  && mkdir /opt/nsh && tar -xzf /tmp/nsh.tar.gz -C /opt/nsh && rm /tmp/nsh.tar.gz \
  && ln -s "$(find /opt/nsh -type f -name nsh -perm -u+x | head -n 1)" /usr/local/bin/nsh && nsh --version
