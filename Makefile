.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara262 demo

serve: build
	./bin/ara262 serve

grafico: build
	./bin/ara262 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara262 grafico /tmp/grafico-262.svg
	diff assets/grafico.svg /tmp/grafico-262.svg
	./bin/ara262 demo > /dev/null
	./bin/ara262 programar exemplo/cineclube-exemplo.json > /dev/null

clean:
	cargo clean
