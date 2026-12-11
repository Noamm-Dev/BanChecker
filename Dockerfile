FROM rust:alpine AS builder
RUN apk add --no-cache musl-dev ca-certificates
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --target x86_64-unknown-linux-musl

FROM scratch

COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=builder /src/target/x86_64-unknown-linux-musl/release/BanCheker /BanCheker

WORKDIR /data
ENTRYPOINT ["/BanCheker"]