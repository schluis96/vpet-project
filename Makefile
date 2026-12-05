# Todos los comandos se ejecutan dentro de Docker (ver compose.yaml).
COMPOSE ?= docker compose
RUN     := $(COMPOSE) run --rm rust

.PHONY: build-image test nostd lint fmt ci shell up down exec sprites sprites-check web serve evolution-tree

build-image: ## Construye la imagen de desarrollo
	$(COMPOSE) build rust

test: ## cargo test (warnings = error)
	$(RUN) sh -c 'RUSTFLAGS="-D warnings" cargo test --workspace --all-features'

nostd: ## Verifica que vpet-core compila sin std (targets bare-metal)
	$(RUN) sh -c 'RUSTFLAGS="-D warnings" cargo build -p vpet-core --target riscv32imc-unknown-none-elf \
	  && RUSTFLAGS="-D warnings" cargo build -p vpet-core --target riscv32imc-unknown-none-elf --features serde \
	  && RUSTFLAGS="-D warnings" cargo build -p vpet-core --target thumbv7em-none-eabihf --all-features \
	  && RUSTFLAGS="-D warnings" cargo build -p vpet-sprites --target riscv32imc-unknown-none-elf'

lint: ## clippy + rustfmt --check
	$(RUN) sh -c 'cargo fmt --all -- --check && cargo clippy --workspace --all-targets --all-features -- -D warnings'

fmt: ## Formatea el código
	$(RUN) cargo fmt --all

sprites: ## Regenera código, SVG y demo desde assets/sprites/*.png
	$(RUN) cargo run -q -p spritegen -- build

sprites-check: ## Falla si los sprites generados no están al día
	$(RUN) cargo run -q -p spritegen -- check

web: ## Compila vpet-wasm y lo empaqueta en apps/web/vpet_wasm.js
	$(RUN) sh -c 'set -e; cargo build -q --release -p vpet-wasm --target wasm32-unknown-unknown \
	  && { printf "// @generated por make web. NO EDITAR.\nwindow.VPET_WASM_B64 = \""; \
	       base64 -w0 target/wasm32-unknown-unknown/release/vpet_wasm.wasm; printf "\";\n"; } > apps/web/vpet_wasm.js'
	@echo "Abre apps/web/index.html (o: make serve -> http://localhost:8080)"

serve: web ## Sirve apps/web en http://localhost:8080
	$(COMPOSE) up -d web
	@echo "http://localhost:8080"

ci: sprites-check test nostd lint ## Todo lo que debe pasar antes de integrar

evolution-tree: web ## Genera docs/art/arbol-evolutivo.html (sprites + reglas del core)
	docker build -q -f tools/evolution-tree/Dockerfile -t vpet-evolution-tree .
	docker run --rm -v "$(CURDIR):/workspace" vpet-evolution-tree

shell: ## Shell interactiva efímera en el contenedor
	$(RUN) bash

up: ## Arranca un contenedor persistente
	$(COMPOSE) up -d rust

exec: ## Shell dentro del contenedor persistente (tras `make up`)
	$(COMPOSE) exec rust bash

down:
	$(COMPOSE) down
