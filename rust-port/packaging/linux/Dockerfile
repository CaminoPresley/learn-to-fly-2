# Ubuntu 22.04's glibc (2.35) lets the game run on every distribution released since then.
FROM ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f
RUN apt-get update -q && apt-get install -qy --no-install-recommends \
    ca-certificates gcc g++ libc6-dev pkg-config libasound2-dev libudev-dev libwayland-dev \
    && rm -rf /var/lib/apt/lists/*
