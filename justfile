# Justfile

set dotenv-load := true
set dotenv-filename := ".env.test"

IMAGE_NAME := "simplevar"
REGISTRY := "registry.kifla.dev"

default:
    just --list

# General
build-and-run-app:
    docker rm -f myapp || true
    docker build -t myapp . && docker run -d --name myapp \
        -e PUBLIC_SERVER_PORT="${PUBLIC_SERVER_PORT}" \
        -e ADMIN_SERVER_PORT="${ADMIN_SERVER_PORT}" \
        -p "${PUBLIC_SERVER_PORT}:${PUBLIC_SERVER_PORT}" \
        -p "${ADMIN_SERVER_PORT}:${ADMIN_SERVER_PORT}" \
        myapp

alias bar := build-and-run-app

[group('image')]
image_rebuild image=IMAGE_NAME:
    docker image rm tests-app || true
    docker image rm {{ image }} || true
    # just dbreset

    # SET kifla.dev registry
    docker buildx build --platform linux/amd64 -t {{ IMAGE_NAME }} .

[group('image')]
image_push image=IMAGE_NAME tag="latest":
    docker tag {{ image }} {{ REGISTRY }}/{{ image }}:{{ tag }}
    docker push {{ REGISTRY }}/{{ image }}:{{ tag }}

[group('image')]
image_push_new image=IMAGE_NAME:
    # Pull existing image and tag it as :previous
    docker pull --platform linux/amd64 {{ REGISTRY }}/{{ image }}:latest
    docker tag {{ REGISTRY }}/{{ image }}:latest {{ REGISTRY }}/{{ image }}:previous
    docker push {{ REGISTRY }}/{{ image }}:previous

    # Build and push new version as :latest
    just image_rebuild
    just image_push {{ image }} latest

alias imgrb := image_rebuild
alias imgp := image_push
alias imgpn := image_push_new
