# ⚡ [Nexow](https://nexow.io)

**An open-source trading platform in Rust, for developing, training and testing algorithmic strategies.**

[![Rust](https://img.shields.io/badge/Rust-stable-B7410E?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Nuxt](https://img.shields.io/badge/Nuxt-4-00DC82?style=flat-square&logo=nuxt&logoColor=white)](https://nuxt.com)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)

Nexow is part of [Z-Trading](../../README.md) and is in early development. Today it trains a random forest on generated prices, simulates trades and streams the results to a web interface. It doesn't load market data or connect to brokers yet: see the [roadmap](#roadmap).

## Features

- 🦀 **Rust engine:** runs a simulation in its own thread and emits bars, orders and metrics as events
- 🤖 **Machine learning:** a random forest classifier from smartcore
- 🛰️ **Axum server:** an HTTP API to start simulations, and a WebSocket to stream results
- 🎨 **Station:** a web interface built with Nuxt
- 🧰 **Command-line tool:** starts and stops the databases, server and station
- 🐳 **Docker services:** PostgreSQL, TimescaleDB and Qdrant, ready for future features

## Structure

```
src/nexow/
├── engine/     # Trading engine (library)
│   └── src/
│       ├── types.rs      # Bar, Order, Position, Metrics
│       ├── data.rs       # Generated price data
│       ├── strategy.rs   # Strategy trait and random forest
│       └── engine.rs     # Simulation loop and events
├── server/     # HTTP and WebSocket API
│   └── src/
│       ├── main.rs       # Startup and routes
│       ├── routes.rs     # Request handlers
│       ├── state.rs      # Shared state
│       └── db.rs         # Database connections
├── cli/        # The nexow command-line tool
├── station/    # Web interface
├── docker/     # Database setup scripts
└── docs/       # Documentation
```

## Quick start

You need Rust, Node.js 20.19+ or 22.12+, Yarn and Docker. See [prerequisites](docs/prerequisites.md) for installation help.

1. Get the code and create your configuration. Set your own passwords in `.env`.

   ```bash
   git clone https://github.com/alexcolls/z-trading.git
   cd z-trading/src/nexow
   cp .env.sample .env
   ```

2. Build the server and install the web interface's dependencies. Build first: `start` waits only 30 seconds for the server, and the first build takes longer.

   ```bash
   cargo build --release -p nexow-server
   cd station
   yarn install
   cd ..
   ```

3. Check your tools, then start everything.

   ```bash
   cargo run -p nexow -- check
   cargo run -p nexow -- start
   ```

| Service | Address |
|---|---|
| Station | http://127.0.0.1:3000 |
| API | http://127.0.0.1:8080 |
| Health check | http://127.0.0.1:8080/health |

To stop the server and station, run `cargo run -p nexow -- stop`. Add `--with-db` to stop the databases too.

### Run the services separately

```bash
docker compose up -d                     # databases
cargo run --release -p nexow-server      # server
cd station && yarn dev                   # web interface, in another terminal
```

The server needs both databases to be running, and exits if it can't connect.

## Run a simulation

**In the browser:** open the Station, go to **Simulate**, choose the settings and click **Start Simulation**. Then open the **Dashboard** to see the results.

**With the API:**

```bash
curl -X POST http://127.0.0.1:8080/api/sim/start \
  -H "Content-Type: application/json" \
  -d '{
    "symbols": ["BTC-USD"],
    "bar_interval_ms": 1000,
    "length_bars": 2000,
    "rf_trees": 100,
    "rf_max_depth": 8,
    "train_split": 0.7,
    "mode": "simulate",
    "starting_cash": 100000
  }'

wscat -c ws://127.0.0.1:8080/ws/stream
```

This generates 2,000 bars, trains the model on the first 70% and trades the remaining 600. The stream sends each bar with its metrics, the orders, and then `"Done"`.

> [!IMPORTANT]
> Don't judge a strategy by these results. The prices are random, and one of the model's training inputs is the price move it is asked to predict. See the [known issues](docs/TODO.md#known-issues).

## Configuration

Settings are environment variables, read from `.env`:

| Group | Variables |
|---|---|
| Logging | `RUST_LOG` |
| Server | `SERVER_HOST`, `SERVER_PORT` |
| Station | `STATION_HOST`, `STATION_PORT`, `NUXT_PUBLIC_API_BASE_URL` |
| Databases | `POSTGRES_APP_*`, `TIMESCALEDB_*`, `QDRANT_*` |

`STATION_PORT` only tells the command-line tool where to look. To move the web interface to another port, set `NUXT_PORT` to the same value.

The `ENGINE_*` variables in `.env.sample` aren't used yet. Set simulation options in the request instead.

## Development

```bash
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The tests don't need a database. The [testing guide](docs/TESTING.md) covers the whole platform.

## Roadmap

| Phase | Status |
|---|---|
| 1. Simulation with generated data, API, web interface and command-line tool | Done |
| 2. Broker connections, live data and price history | Planned |
| 3. Python SDK, more strategies, walk-forward analysis, risk and portfolio management | Planned |
| 4. Smart contract integration | Planned |

See the [full roadmap](docs/TODO.md).

## Documentation

- [Prerequisites](docs/prerequisites.md)
- [Architecture](docs/architecture.md)
- [Testing guide](docs/TESTING.md)
- [Roadmap and known issues](docs/TODO.md)

## Contributing

Report bugs and suggest changes in [GitHub Issues](https://github.com/alexcolls/z-trading/issues). Before you open a pull request, run the four commands under [Development](#development).

## License

[MIT](LICENSE). The rest of the repository has [different terms](../../README.md#license).

## Acknowledgments

Built with [Rust](https://www.rust-lang.org), [Axum](https://github.com/tokio-rs/axum), [smartcore](https://github.com/smartcorelib/smartcore), [SQLx](https://github.com/launchbadge/sqlx), [Nuxt](https://nuxt.com), [TimescaleDB](https://www.timescale.com) and [Qdrant](https://qdrant.tech).
