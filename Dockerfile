FROM rust:1.88-alpine AS builder

WORKDIR /app

RUN apk add --no-cache musl-dev

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM alpine:3.22

RUN apk add --no-cache ca-certificates

RUN adduser -D -H -s /sbin/nologin appuser

COPY --from=builder /app/target/release/widiadocmost-mcp /usr/local/bin/widiadocmost-mcp

ENV DOCMOST_HOST=0.0.0.0
ENV DOCMOST_PORT=8080

EXPOSE 8080

USER appuser

ENTRYPOINT ["widiadocmost-mcp"]
CMD ["--mode", "http"]