FROM rust:1.88-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

# Cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

COPY src ./src

# Invalidate only the application crate's cached artifact.
RUN cargo clean -p widiadocmost-mcp && \
    cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Run the service without root privileges.
RUN useradd --system --no-create-home --shell /usr/sbin/nologin appuser

COPY --from=builder /app/target/release/widiadocmost-mcp /usr/local/bin/widiadocmost-mcp

ENV DOCMOST_HOST=0.0.0.0
ENV DOCMOST_PORT=8080

EXPOSE 8080

USER appuser

ENTRYPOINT ["widiadocmost-mcp"]
CMD ["--mode", "http"]
