# 1) Compilation : pages, CSS, JS, polices, photos et vidéos sont embarqués dans le binaire
FROM rust:1-bookworm AS builder
WORKDIR /usr/src/gant
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
RUN cargo build --release --bin arthur-gant

# 2) Image d'exécution minimale, sans shell ni outil
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/src/gant/target/release/arthur-gant /usr/local/bin/arthur-gant
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/arthur-gant"]
