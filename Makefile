CONTAINER=yt-gif-dev-1

up:
	docker compose up -d

down:
	docker compose down

shell:
	docker exec -it $(CONTAINER) bash

cargo:
	docker exec -it $(CONTAINER) cargo $(ARGS)

init:
	docker exec -it $(CONTAINER) cargo init --name yt-gif

check:
	docker exec -it $(CONTAINER) cargo check

build:
	docker exec -it $(CONTAINER) cargo build

run:
	docker exec -it $(CONTAINER) cargo run
