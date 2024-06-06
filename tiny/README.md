# Tiny Compiler

## Usage

If you're running on Linux or Mac arm64, you should be able to simply run `cargo test` to run the tests, and `cargo run -- [ARGS]` to run the compiler.

If you're on a different platform or non-arm64 platform, you can use Docker to run the compiler:

```sh
docker build -t tiny-compiler .
docker run -it tiny-compiler
```
