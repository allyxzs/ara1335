.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1335 demo
serve: build
	./bin/ara1335 serve
grafico: build
	./bin/ara1335 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1335 grafico /tmp/ara1335-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1335-grafico-check.svg
	./bin/ara1335 demo > /dev/null
	./bin/ara1335 curate exemplo/acervo.json > /dev/null
clean:
	cargo clean
