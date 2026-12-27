# syntax=docker/dockerfile:1

FROM node:24-alpine AS web
WORKDIR /src
RUN corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY apps/web/package.json apps/web/
RUN pnpm install --frozen-lockfile --filter @local-transfer/web
COPY apps/web apps/web
RUN pnpm --filter @local-transfer/web build

# On Alpine the executable is static: the final image needs nothing else.
FROM rust:1-alpine AS server
WORKDIR /src
RUN apk add --no-cache musl-dev
COPY Cargo.toml Cargo.lock ./
COPY apps/server apps/server
COPY --from=web /src/apps/web/dist apps/web/dist
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/local-transfer /local-transfer
RUN mkdir /data

# No shell, package manager or libraries: only the application.
FROM scratch
COPY --from=server /local-transfer /local-transfer
# A new volume inherits this owner.
COPY --from=server --chown=65532:65532 /data /data
USER 65532:65532
ENV LFT_DATA_DIR=/data
EXPOSE 8787
ENTRYPOINT ["/local-transfer"]
