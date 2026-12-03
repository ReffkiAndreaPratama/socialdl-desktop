.PHONY: install dev build doctor
install:
	npm install
	cargo fetch
dev:
	npm run tauri dev
build:
	npm run tauri build
doctor:
	socialdl --doctor
