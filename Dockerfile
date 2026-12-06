# Bode as one image: the server binary and the web app it serves.
#
# `docker build .` builds everything inside Docker. CI builds the bundle on
# the runner, where its cache works, and only packages it:
#   docker build --target prebuilt --build-context bundle=<dx bundle --out-dir> .

FROM rust:1-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends sqlite3 \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add wasm32-unknown-unknown
# Must match the dioxus version in Cargo.lock.
RUN cargo install dioxus-cli --version 0.7.10 --locked

WORKDIR /src
COPY . .
# sqlx checks its queries at compile time against a database with the schema.
RUN for m in crates/backend/migrations/*.sql; do sqlite3 /tmp/schema.db < "$m"; done
ENV DATABASE_URL=sqlite:///tmp/schema.db
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cd crates/app && dx bundle --web --release --out-dir /out

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata tini \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --system --create-home bode && mkdir /data && chown bode:bode /data
WORKDIR /app
USER bode
ENV IP=0.0.0.0 PORT=8080 STATE_DB=/data/bode.db
VOLUME /data
EXPOSE 8080
# The server ignores SIGTERM as PID 1; tini passes it on, so docker stop is quick.
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/app/server"]

FROM runtime AS prebuilt
COPY --from=bundle . /app

FROM runtime
COPY --from=build /out /app
