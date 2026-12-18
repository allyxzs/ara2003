.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2003 demo
serve: build
	./bin/ara2003 serve
grafico: build
	./bin/ara2003 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2003 grafico /tmp/ara2003-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2003-grafico-check.svg
	./bin/ara2003 demo > /dev/null
	./bin/ara2003 plan exemplo/entrada.json > /dev/null
clean:
	cargo clean
