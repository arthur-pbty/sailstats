# 1) Compilation : CSS, JS, polices et Leaflet sont embarqués dans le binaire
FROM docker.io/library/rust:1-bookworm AS builder
WORKDIR /usr/src/sailstats
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY fonts-ttf ./fonts-ttf
RUN cargo build --release --bin sailstats

# 2) Image d'exécution minimale, sans shell ni outil
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/src/sailstats/target/release/sailstats /usr/local/bin/sailstats
# /data appartient à nonroot : le volume nommé hérite de ces droits à sa création
COPY --chown=65532:65532 docker/data /data
ENV BIND_ADDR=0.0.0.0:8080 DATA_DIR=/data
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/sailstats"]
