# Benchmarks

How fast [Quillo](https://github.com/quillolang/quillo) is, in two suites: the
browser side (components updating the page) against plain JavaScript and other
frameworks, and the server side (answering requests) against Node, Bun and PHP.

Both run a checkout of [quillolang/quillo](https://github.com/quillolang/quillo)
beside this one (`../quillo`, or `QUILLO_DIR=/path/to/quillo`), built with
`cargo build --release`. The browser suite also uses its headless-Chrome runner,
`tests/browser/run.js`. `ui/sample-run.log` and `server/sample-run.log` are the output
of the runs the figures below come from.

## In the browser: `ui`

The [js-framework-benchmark](https://github.com/krausest/js-framework-benchmark)
app, keyed: a table of rows and buttons for the usual operations, in Quillo
(`quillo.qwe`), plain JavaScript (`vanilla.html`, as vanillajs-keyed writes it)
and, under `frameworks/`, Solid, Svelte 5, Vue 3, Preact and React 19, each
written as that framework's own entry writes it and built for production with
its own compiler. All have the same markup, labels and button ids.
`driver.js` clicks the buttons in headless Chrome and times each operation from
the click until the update is done and laid out (and, in the `…Js` rows, until
the update is done, before layout; small operations are timed 20 at a time).
Medians of 15 runs per page load, then the median of the loads.

```sh
(cd ../quillo && cargo build --release)
(cd ui/frameworks && npm install --ignore-scripts && node build.mjs)
node ui/run.js 3                      # or: node ui/run.js 3 vanilla,quillo,solid
```

Quillo 0.8.27 (`13c1c2d`, the release build), on an Apple M-series laptop (10 cores),
Chrome 158 headless, December 2026:

| | vanilla | **Quillo** | Solid | Svelte | Vue | Preact | React |
|---|---:|---:|---:|---:|---:|---:|---:|
| create 1,000 rows | 10.5 | **10.9** | 10.2 | 10.4 | 11.7 | 12.9 | 12.2 |
| replace 1,000 rows | 11.0 | **11.6** | 11.4 | 11.7 | 12.7 | 15.4 | 15.4 |
| update every 10th row | 2.3 | **2.5** | 2.3 | 2.4 | 3.4 | 3.0 | 2.7 |
| select a row | 0.1 | **0.1** | 0.1 | 0.2 | 1.0 | 0.4 | 0.3 |
| swap two rows | 0.8 | **1.0** | 0.9 | 1.0 | 1.7 | 10.2 | 11.2 |
| remove a row | 0.8 | **0.8** | 0.9 | 0.9 | 1.6 | 1.1 | 1.0 |
| create 10,000 rows | 107 | **117** | 115 | 112 | 123 | 141 | 210 |
| append 1,000 rows | 11.7 | **12.0** | 11.9 | 12.2 | 14.3 | 15.3 | 14.4 |
| clear 1,000 rows | 1.0 | **1.1** | 1.2 | 1.2 | 1.3 | 1.3 | 2.4 |
| **geometric mean** (over the fastest) | 1.00 | **1.07** | 1.06 | 1.17 | 1.75 | 1.92 | 2.03 |
| script only, geometric mean | 1.00 | **2.02** | 1.89 | 2.04 | 8.83 | 6.32 | 7.07 |
| JS heap with 1,000 rows (MB) | 0.79 | **2.17** | 1.72 | 2.05 | 3.34 | 3.17 | 3.70 |
| scripts, compressed (KB) | 0 | **29.2** | 6.5 | 13.1 | 64.1 | 8.5 | 58.2 |

Times in milliseconds. Quillo's script includes its whole runtime (standard
library, resuming the server's HTML, live updates), gzipped as Quillo serves it.

A time under the clock's resolution reads 0.0 and is counted as 0.005 ms in the means,
so a run where vanilla's `select` reads 0.0 makes every other page's mean higher (one
of the two runs that day had it, and each mean rose by about 1.4×); the figures above
are from a run where it did not.

## On the server: `server`

The same five answers from Quillo (`quillo.qwe`), Node's `http` (`node.js`),
`Bun.serve` (`bun.js`) and PHP (`php/`): plain text, JSON, TechEmpower's Fortunes
without a database (the list, one more added per request, sorted, as an escaped
HTML table; computed on every request), the same page with the list read from
SQLite (`fortunes.db`, written by `run.cjs` at the start of each run), and a loop
of arithmetic in the language itself. `load.rs` (built with `rustc -O` on first
use) keeps 64 connections busy from 4 threads on the same machine.

PHP runs two ways, both with OPcache and its JIT on and files never checked for
changes: `fpm`, php-fpm behind nginx (static workers, a Unix socket between them),
as most PHP is served; and `franken`, FrankenPHP in worker mode, where the program
stays loaded between requests, as Quillo's does. Each keeps its SQLite connection
open between requests.

```sh
(cd ../quillo && cargo build --release)
node server/run.cjs 8                                 # Quillo, Node and Bun
node server/run.cjs 5 quillo,node,bun,fpm,franken     # and PHP: php-fpm, nginx and frankenphp on the PATH
```

`run.cjs` prints requests a second (and p99 latency) for each runtime and answer,
on one process each and then on several (`--instances`, Node's cluster, Bun's
`reusePort`, as many PHP workers); `BENCH_JSON=file` also writes every figure.

Figures are published here only when measured with a current Quillo build, named
by its commit, all runtimes in one run on an otherwise idle machine. Quillo 0.8.27
(`13c1c2d`, the release build), Node 24.11, Bun 1.4.3, PHP 8.6 with php-fpm behind
nginx, on an Apple M-series laptop (10 cores), December 2026, 8 seconds each
(`node server/run.cjs 8 quillo,node,bun,fpm`; FrankenPHP was not installed).
Requests a second, and p99 latency in milliseconds:

| one process | **Quillo** | Node | Bun | php-fpm |
|---|---:|---:|---:|---:|
| text | **247.2k** (0.3) | 153.2k (0.8) | 225.0k (0.5) | 25.3k (2.8) |
| JSON | **242.7k** (0.3) | 152.1k (0.8) | 229.8k (0.5) | 25.3k (2.6) |
| fortunes | **178.5k** (0.4) | 85.9k (1.4) | 170.5k (0.7) | 23.1k (2.9) |
| fortunes from SQLite | **124.7k** (0.6) | 55.3k (2.1) | 114.6k (1.0) | 20.8k (3.2) |
| compute | **26.1k** (2.5) | 24.1k (5.0) | 23.6k (4.9) | 14.2k (4.7) |

| 6 processes | **Quillo** | Node | Bun | php-fpm |
|---|---:|---:|---:|---:|
| text | **194.7k** (0.4) | 193.2k (0.5) | 225.8k (0.5) | 64.4k (1.2) |
| JSON | **195.4k** (0.4) | 194.0k (0.5) | 227.1k (0.5) | 62.5k (1.3) |
| fortunes | **194.8k** (0.4) | 186.0k (0.6) | 171.6k (0.7) | 55.7k (1.4) |
| fortunes from SQLite | **193.1k** (0.5) | 148.7k (0.8) | 114.6k (1.0) | 54.8k (1.3) |
| compute | **133.6k** (0.6) | 108.3k (1.1) | 23.7k (4.9) | 49.8k (1.4) |

Reading them: with several processes, macOS does not spread connections across
Bun's `reusePort` sockets, so Bun stays at one process's figures; and for text and
JSON the load generator, on the same cores as the servers, is what limits several
processes, so those figures say more about the machine than about the servers.
Each PHP figure includes the server in front of PHP (nginx, or FrankenPHP's Go
HTTP server), as it does in production. A benchmark measures one machine at one
time: run it on yours, with nothing else busy, before quoting a figure.
