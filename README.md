## To build wasm file use:
```json
    rustup target add wasm32-unknown-unknown
    cargo install wasm-pack
    wasm-pack build --target web
```
Then directly import and use in project.