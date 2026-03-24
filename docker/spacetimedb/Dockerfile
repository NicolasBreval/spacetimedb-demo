FROM ubuntu:22.04

RUN apt-get update && apt-get install -y curl && rm -rf /var/lib/apt/lists/*

RUN curl -sSL https://install.spacetimedb.com | sh -s -- --yes

EXPOSE 3000

CMD ["/root/.local/bin/spacetime", "start", "--listen-addr", "0.0.0.0:3000"]
