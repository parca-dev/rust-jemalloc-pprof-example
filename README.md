# Rust jemalloc pprof example

## Quick Start (Parca)

1. Run the example:

``` bash
cargo run
```

Note that it will leak about 1.8 MB per second.

2. Run parca, pointing it at the scraper configuration in this directory:

``` bash
parca --config-path=/path/to/parca.yaml
```

3. Upload debug info to Parca using [parca-debuginfo](https://github.com/parca-dev/parca-debuginfo/) tool: see docs [here](https://www.parca.dev/docs/debuginfo-cli/).

``` bash
parca-debuginfo upload --store-address=localhost:7070 --insecure /path/to/target/debug/rust-jemalloc-pprof-example
```

4. Visit `localhost:7070` in your browser.
