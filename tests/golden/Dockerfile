FROM debian:bookworm-slim
RUN dpkg --add-architecture i386 \
 && apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends wine wine32 xvfb xauth ca-certificates \
 && rm -rf /var/lib/apt/lists/*
ENV WINEDEBUG=-all WINEPREFIX=/wine TZ=UTC
RUN xvfb-run -a wineboot --init && wineserver -w || true
WORKDIR /work
