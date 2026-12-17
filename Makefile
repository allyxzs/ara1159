.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1159 demo
serve: build
	./bin/ara1159 serve
grafico: build
	./bin/ara1159 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1159 grafico /tmp/ara1159-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1159-grafico-check.svg
	./bin/ara1159 demo > /dev/null
	./bin/ara1159 plan exemplo/plano.json > /dev/null
clean:
	cargo clean
