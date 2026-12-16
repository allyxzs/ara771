# ARA 771 — Drift Detector
.PHONY: build test demo detectar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara771 demo

detectar: build
	./bin/ara771 detectar exemplo/infra.json || test $$? -eq 2

serve: build
	./bin/ara771 serve

grafico: build
	./bin/ara771 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara771 grafico /tmp/grafico-771.svg
	diff assets/grafico.svg /tmp/grafico-771.svg
	./bin/ara771 demo > /dev/null
	./bin/ara771 detectar exemplo/infra.json > /dev/null || test $$? -eq 2

clean:
	cargo clean
