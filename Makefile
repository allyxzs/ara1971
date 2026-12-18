.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1971 demo
grafico:
	./bin/ara1971 grafico assets/grafico.svg
serve:
	./bin/ara1971 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1971 grafico /tmp/ara1971-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1971-grafico-check.svg
	./bin/ara1971 demo > /dev/null
	./bin/ara1971 ferment exemplo/ferment.json > /dev/null
clean:
	cargo clean
