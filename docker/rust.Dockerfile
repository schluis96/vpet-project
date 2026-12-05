# Imagen de desarrollo Rust para vpet-project.
# Todo el toolchain vive aquí: nada se instala en el equipo anfitrión.
FROM rust:1.100.1-slim

# clippy/rustfmt para lint; targets bare-metal para verificar que vpet-core
# compila sin std (riscv32imc = ESP32-C3, thumbv7em = Cortex-M genérico);
# wasm32 para la PWA.
RUN rustup component add clippy rustfmt \
 && rustup target add riscv32imc-unknown-none-elf thumbv7em-none-eabihf wasm32-unknown-unknown

WORKDIR /workspace
