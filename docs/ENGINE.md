# Engine guide

The scripts in this repository run on [Zorro](https://zorro-project.com), a Windows program by oP group Germany for backtesting, optimizing and trading strategies written in lite-C, a simplified version of C. A copy of Zorro 2.20 is included in [`engine/`](../engine).

The repository also links to [Nexow](#nexow-the-rust-engine), a separate engine in Rust that is in early development. It doesn't run these scripts.

- [What's in the folder](#whats-in-the-folder)
- [Set up Zorro](#set-up-zorro)
- [Test, train and trade](#test-train-and-trade)
- [Configuration](#configuration)
- [Broker and data plugins](#broker-and-data-plugins)
- [Command line](#command-line)
- [R and Python](#r-and-python)
- [What Zorro can do](#what-zorro-can-do)
- [Nexow, the Rust engine](#nexow-the-rust-engine)
- [License](#license)
- [Resources](#resources)

## What's in the folder

| Path | Contents |
|---|---|
| `Zorro.exe` | The main program |
| `Zview.exe` | Chart viewer |
| `ZOptimizer.exe` | Parameter optimizer |
| `ZHistoryEditor.exe` | Price history editor |
| `ZorroControl.exe` | Example of controlling Zorro from another program |
| `include/` | lite-C headers, including this project's helper library, `nexow.h` |
| `Plugin/` | Broker and data connections |
| `Source/` | Source code for indicators, plugins and examples |
| `ZorroMT4.zip`, `ZorroMT5.zip`, `FXCM.zip` | Additional files for the MetaTrader and FXCM connections |
| `Zorro.ini`, `ZorroFix.ini` | [Configuration](#configuration) |
| `zorro.chm` | The offline manual |

`Zorro_setup_16862.exe` is an installer for an older version. Use the files in the folder, or download the current version from the [Zorro site](https://zorro-project.com/download.php). Newer versions may need small changes to these scripts.

## Set up Zorro

1. Copy `engine/` to a folder you can write to, such as `C:\Zorro`.
2. Create two folders inside it: `Strategy` for scripts and `History` for price data and asset lists.
3. Copy the scripts from `algos/c` directly into `Strategy`. Add the files from `algos/r` if you use the machine learning scripts.
4. Save a copy of `include\nexow.h` as `include\NexowFunctions.h`. Many scripts use that older name.
5. Download price history from the [Zorro site](https://zorro-project.com/download.php) and unpack it into `History`.
6. Start `Zorro.exe`, select `Workshop4` and press **Test**.

## Test, train and trade

| Button | What it does |
|---|---|
| **Test** | Runs a backtest and opens the performance report |
| **Train** | Optimizes parameters or trains rules, then saves the result for testing and trading |
| **Trade** | Trades on the selected account, demo or real |

Scripts that call `optimize(...)` or `advise...(...)` need training before a test gives meaningful results. Always use a demo account first, and allow for the costs that a script may have [set to zero](ALGOS.md#before-you-run-a-script).

## Configuration

`Zorro.ini` holds the program settings. Put your own changes in `ZorroFix.ini`: it takes priority, and updates don't overwrite it. Restart Zorro after a change.

| Setting | Purpose |
|---|---|
| `HistoryFolder`, `StrategyFolder` | Where Zorro looks for price data and scripts |
| `RTermPath` | Path to `RTerm.exe`, for scripts that use R |
| `PythonPath` | Path to a Python installation, for scripts that use Python |
| `EditorPath` | The editor that opens scripts |
| `QuandlKey`, `AVApiKey`, `IEXKey` | Your API keys for online data |
| `AutoCompile` | `1` compiles only modified scripts |

Don't commit a file that contains your keys. The manual describes [every setting](https://zorro-project.com/manual/en/ini.htm).

## Broker and data plugins

These plugins are in `engine/Plugin`:

| Type | Plugins |
|---|---|
| Brokers | Ally Invest, FXCM, IG, Interactive Brokers, OANDA |
| Platforms | MetaTrader 4 (MetaTrader 5 files are in `ZorroMT5.zip`) |
| Crypto | Binance, Bitfinex, Bittrex, Coinigy |
| Market data | IEX, NxCore |

They date from the bundled version. Broker APIs change, and some services have closed since, including Bittrex. For live trading, get the current plugin from the Zorro site and check the [list of supported brokers](https://zorro-project.com/manual/en/brokers.htm).

To test a connection, run `TradeTest.c` on a demo account.

## Command line

The paid edition, Zorro S, can run scripts from the command line:

```bat
Zorro.exe -train Alice3a
Zorro.exe -run Alice1a -a EUR/USD
```

| Option | Effect |
|---|---|
| `-run` | Test the script, then exit |
| `-train` | Train the script, then exit |
| `-trade` | Start trading with the script |
| `-a <asset>` | Select an asset |
| `-c <account>` | Select an account |
| `-d <name>` | Define a name the script can check with `#ifdef` |
| `-stay` | Keep Zorro open afterwards |
| `-quiet` | Show errors in the message window instead of a dialog |

See [all options](https://zorro-project.com/manual/en/command.htm) in the manual.

## R and Python

**R:** install R, set `RTermPath`, then run `RTest.c` to check the connection. `DeepLearn.c` shows how to train a neural network in R and use it in a strategy. See the [R bridge](https://zorro-project.com/manual/en/rbridge.htm).

**Python:** the bundled version works with 32-bit Python 3.6. Set `PythonPath`, then run `PythonTest.c`. See the [Python bridge](https://zorro-project.com/manual/en/python.htm).

The [Python tools](../README.md#python-tools) in this repository run on their own and don't use the bridge.

## What Zorro can do

- **Backtesting:** tick and bar simulation with spread, commission, swaps, slippage and leverage
- **Optimization:** ascent, brute-force and genetic methods, with walk-forward analysis
- **Validation:** Monte Carlo analysis, detrending and shuffled price curves
- **Machine learning:** decision trees, perceptrons and candle patterns built in, with other methods through R and Python
- **Portfolios:** several assets and algorithms in one script, with OptimalF or mean-variance allocation
- **Bar types:** time, range, Renko, point-and-figure or your own
- **Options and futures:** contract chains, combinations and Greeks

The vendor publishes its own feature lists and speed benchmarks on the [Zorro site](https://zorro-project.com). They haven't been reproduced here.

## Nexow, the Rust engine

[Nexow](https://github.com/alexcolls/nexow) is a git submodule in `nexow/`. Run `git submodule update --init` to download it.

| Part | What it is |
|---|---|
| `engine/` | Rust library that runs the simulation (`nexow-engine`) |
| `server/` | HTTP and WebSocket API built with Axum (`nexow-server`) |
| `cli/` | Command-line tool that starts and stops everything (`nexow`) |
| `station/` | Web interface built with Nuxt |
| `docker-compose.yml` | PostgreSQL, TimescaleDB and Qdrant |

### How it compares

| | Zorro | Nexow |
|---|---|---|
| Runs on | Windows | Anywhere Rust, Node.js and Docker run |
| Strategies | Scripts in lite-C or C++ | Rust types that implement the `Strategy` trait |
| Price data | Historical and live | Generated random prices only |
| Live trading | Yes, through broker plugins | Not yet |
| License | Proprietary | MIT |

### Current limits

- The `nexow-engine` crate has compile errors at the linked commit, so the engine and server don't build. The command-line tool does.
- The only strategy is a random forest classifier that is either long or out of the market, on the first symbol in the request.
- The `simulate`, `backtest` and `forwardtest` modes all run the same simulation.
- The Sharpe ratio is always reported as 0.
- The number of trees and the maximum depth are accepted but not used.

### Commands

From the `nexow` folder, after copying `.env.sample` to `.env` and setting your own passwords:

```bash
cargo run -p nexow -- check           # check the required tools
cargo run -p nexow -- db up           # start the databases
cargo run -p nexow -- start           # start everything (needs the server to build)
cargo run -p nexow -- stop --with-db  # stop everything
```

See Nexow's own [README](https://github.com/alexcolls/nexow#readme), [architecture](https://github.com/alexcolls/nexow/blob/main/docs/architecture.md) and [roadmap](https://github.com/alexcolls/nexow/blob/main/docs/TODO.md) for more.

## License

Zorro is not open source, and this repository's Apache license doesn't apply to it. The free edition is for private use, with limits on account size and annual profit. Some features, including the command line, need Zorro S. Check the [current terms](https://zorro-project.com/manual/en/restrictions.htm) before you trade or redistribute it.

Nexow is separate, and uses the MIT license.

Zorro and all broker names are trademarks of their owners.

## Resources

- [Zorro manual](https://zorro-project.com/manual/)
- [Zorro user forum](https://opserver.de/ubb7/)
- [The Financial Hacker](https://financial-hacker.com), a blog on strategy development with Zorro
- [Algorithm guide](ALGOS.md)
