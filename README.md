# ⚡ Z-Trading

[![Zorro](https://img.shields.io/badge/Zorro-2.20-orange?style=flat-square)](https://zorro-project.com)
[![lite-C](https://img.shields.io/badge/lite--C-326_scripts-A8B9CC?style=flat-square&logo=c&logoColor=white)](algos/c)
[![Python](https://img.shields.io/badge/Python-3.8–3.11-3776AB?style=flat-square&logo=python&logoColor=white)](algos/py)
[![Rust](https://img.shields.io/badge/Rust-Nexow-B7410E?style=flat-square&logo=rust&logoColor=white)](https://github.com/alexcolls/nexow)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue?style=flat-square)](LICENSE)

A library of algorithmic trading research built on the [Zorro](https://zorro-project.com) engine: 326 lite-C scripts for backtesting, training and trading, plus Python tools for OANDA account monitoring and position sizing, and R scripts for machine learning.

It also includes [Nexow](#nexow), a new trading platform in Rust that is in early development.

It covers forex, equity indices, commodities, bonds, crypto and options. Most of the scripts date from 2019–2020 and are research code: expect to adapt paths and asset lists, and add your own credentials, before a script runs on your machine.

> [!WARNING]
> For education and research only. Trading leveraged products can lose more than you deposit. Read the [risk disclaimer](#risk-disclaimer) before connecting a live account.

## Contents

- [What's inside](#whats-inside)
- [Requirements](#requirements)
- [Quick start: run a strategy](#quick-start-run-a-strategy)
- [Python tools](#python-tools)
- [Nexow](#nexow)
- [Troubleshooting](#troubleshooting)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## What's inside

```
z-trading/
├── algos/
│   ├── c/          326 lite-C scripts: strategies, indicators, data tools
│   ├── py/         12 Python scripts: market statistics, risk sizing
│   │   └── oanda/  23 Python scripts: OANDA API, live dashboard, MySQL export
│   ├── r/          R scripts: neural-network training, plots
│   ├── data/       sample prices, spreads and Zorro script binaries (.x)
│   └── config/     Zorro settings (z.ini)
├── engine/         Zorro 2.20 for Windows, with headers and broker plugins
├── nexow/          Nexow, a trading platform in Rust (git submodule)
└── docs/           guides to the algorithms and the engine
```

Some places to start:

| If you want to… | Look at |
|---|---|
| Learn Zorro scripting | `Workshop1.c` – `Workshop8.c` |
| See one strategy evolve, from trend following to pattern learning | `Alice1a.c` – `Alice5b.c` |
| Compare trend filters on equal terms | `TrendSMA.c`, `TrendALMA.c`, `TrendLaguerre.c`… |
| Trade relative currency strength | `G12.c`, `FXG10_LongShort_v2.c` |
| Use positioning or macro data | `COT*.c`, `Eco*.c` |
| Size positions by volatility and correlation | `algos/py/oanda/TraderDashboard.py` |

The [algorithm guide](docs/ALGOS.md) describes every family.

## Requirements

| For | You need |
|---|---|
| lite-C scripts | Windows and Zorro (bundled in `engine/`, or the [current release](https://zorro-project.com)) |
| Python tools | Python 3.8–3.11, an [OANDA v20](https://developer.oanda.com/rest-live-v20/introduction/) API token, a Google service account and a MySQL server |
| Nexow | Rust (stable), Node.js 18+ with Yarn, and Docker |
| R scripts | R, with `deepnet` and `caret` (`h2o`, `keras` or `mxnet` for those variants) |

## Quick start: run a strategy

1. Clone the repository.

   ```bash
   git clone https://github.com/alexcolls/z-trading.git
   ```

2. Copy `engine/` to a folder Zorro can write to, such as `C:\Zorro`. Avoid `Program Files`.

3. Inside that folder, create `Strategy` and `History`, then copy the scripts directly into `Strategy`, without subfolders. Some scripts include each other by path, for example `Strategy\TrendMMI.c`.

   ```bat
   mkdir C:\Zorro\Strategy C:\Zorro\History
   copy z-trading\algos\c\*.* C:\Zorro\Strategy
   copy z-trading\algos\r\*.r C:\Zorro\Strategy
   ```

4. Add price data to `History`. This repository doesn't include price history or asset lists: download them from the [Zorro site](https://zorro-project.com/download.php), or fetch them from your broker with `Download.c`.

5. Start `Zorro.exe`, select `Alice1a` and press **Test**.

`Alice1a.c` is a complete trend-following system. Its core is:

```c
vars Price = series(price());
vars Trend = series(LowPass(Price,500));

Stop = 4*ATR(100);

if(valley(Trend))
	enterLong();
else if(peak(Trend))
	enterShort();
```

The [engine guide](docs/ENGINE.md) covers configuration, broker plugins and the command line.

## Python tools

### Install

The scripts use APIs that pandas 2 removed, so the versions are capped:

```bash
python3.11 -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install oandapyV20 "pandas<2" "numpy<2" "sqlalchemy<2" pymysql \
            pygsheets gspread oauth2client
```

`GoogleService.py` also needs `google-auth-oauthlib` and `google-api-python-client`. `Volatility.py` needs `statsmodels`.

### Configure

Set your credentials as environment variables before you run a script:

```bash
export OANDA_TOKEN="your-api-token"
export OANDA_ACCOUNT_ID="your-account-id"
export MYSQL_URL="mysql+pymysql://user:password@host"
```

Leave the database name out of `MYSQL_URL`, and [URL-encode](https://docs.sqlalchemy.org/en/14/core/engines.html#escaping-special-characters-such-as-signs-in-passwords) any special characters in the password. `TraderDashboard.py` prompts for the OANDA token and account instead, but still needs `MYSQL_URL`.

For Google Sheets, each script loads a service account key from a path in its source, passed to `pygsheets.authorize(...)` or `from_json_keyfile_name(...)`. Change it to where you keep yours. In `OandaLib.py`, the paths are in `GSapi`.

Share your Google Sheet with the service account's email address so the scripts can write to it. Git ignores `.env` and files named `GS_*.json`, but keep any other tokens, keys and passwords out of your commits.

### Run the live dashboard

`TraderDashboard.py` reads your OANDA account, calculates the largest long and short position for each of about 120 instruments, and writes the results to a Google Sheet.

It needs:

- a Google Sheet with at least two tabs. On the first, `F3` holds the hard stop (such as `2%`) and `H2` the initial balance;
- the average volatilities and daily correlations in MySQL. Create the empty databases `OandaEurope_Correlations` and `OandaEurope_Statistics`, then run `OandaEuropeStatsDB.py` to fill them;
- your service account key saved as `GS_main.json` in the folder you run it from.

```bash
python algos/py/oanda/OandaEuropeStatsDB.py   # refresh the statistics
python algos/py/oanda/TraderDashboard.py      # prompts for token, account, sheet and interval
```

### Run the market statistics

The `Intraday*.py`, `IntraweekVolume.py` and `Stats.py` scripts import `OandaLib`, which is in `algos/py/oanda`. Add that folder to the Python path:

```bash
PYTHONPATH=algos/py/oanda python algos/py/IntradayATR.py
```

## Nexow

[Nexow](https://github.com/alexcolls/nexow) is a separate project, included here as a git submodule. It has a Rust engine, an HTTP and WebSocket server, a command-line tool and a web interface built with Nuxt.

It's an early prototype: it simulates a random forest strategy on generated prices, and doesn't yet connect to brokers, load market data or run the scripts in `algos/`.

> [!NOTE]
> At the commit linked here, the `nexow-engine` crate has compile errors, so the engine and server don't build yet. The command-line tool does.

To download it:

```bash
git submodule update --init
```

The [engine guide](docs/ENGINE.md#nexow-the-rust-engine) describes its parts and commands.

## Troubleshooting

**The `nexow` folder is empty.** Git doesn't download submodules by default. Run `git submodule update --init`.

**`NexowFunctions.h` can't be opened.** 83 scripts include this older name for the shared helper library, which is now `nexow.h`. Save a copy of `include\nexow.h` as `include\NexowFunctions.h`.

**`reverseLong` or `reverseShort` is undefined.** Zorro 2.20 moved these functions to a compatibility header. Add `#include <legacy.h>` at the top of the script.

**An asset list or symbol is missing.** Scripts refer to lists such as `AssetsFix`, `FX28` and `OandaEuropeIndex`, which aren't included. Create a list with that name in `History`, or change the `assetList(...)` call to one you have.

**`COT*.c` or `Eco*.c` get no data.** These scripts download datasets from Quandl, now Nasdaq Data Link. They need your own `QuandlKey` in `Zorro.ini`, and some of the dataset codes may no longer be available.

## Documentation

- [Algorithm guide](docs/ALGOS.md): the C, Python and R scripts, by family
- [Engine guide](docs/ENGINE.md): Zorro setup, configuration, plugins and command line, plus an overview of Nexow
- [Zorro manual](https://zorro-project.com/manual/): the official reference, also bundled as `engine/zorro.chm`

## Contributing

Bug reports and pull requests are welcome on [GitHub](https://github.com/alexcolls/z-trading/issues).

1. Fork the repository and create a branch.
2. Put scripts in the folder for their language, and start each one with a comment that says what it trades, on which timeframe and with which data.
3. Backtest with realistic spread, commission and slippage, and say what you assumed.
4. Use [Conventional Commits](https://www.conventionalcommits.org), for example `feat(algos): add volatility breakout`.
5. Check that the diff contains no credentials, then open a pull request.

## Risk disclaimer

This software is provided for educational and research purposes, without warranty of any kind. It is not financial advice.

- Backtests don't predict future results. More than 30 scripts here set trading costs to zero, which overstates returns.
- Leverage magnifies losses as well as gains.
- Software, data and broker connections fail, sometimes while positions are open.
- `Alice5a.c`, `Alice5b.c` and `Martingale.c` demonstrate dangerous techniques on purpose. Never trade them.

Test on a demo account first, follow the regulations that apply to you, and never risk money you can't afford to lose. The authors accept no liability for trading losses.

## License

The code in this repository is licensed under the [Apache License 2.0](LICENSE), except where a file states its own copyright or terms.

The software in `engine/` is not covered by that license. Zorro belongs to oP group Germany and has [its own terms](https://zorro-project.com/manual/en/restrictions.htm), which limit account size and annual profit in the free edition. Other bundled components are listed in [`engine/Source/licenses.txt`](engine/Source/licenses.txt).

Nexow has its own [MIT license](https://github.com/alexcolls/nexow/blob/main/LICENSE).

## Contact

Questions and collaboration: [@fxmozart_sol](https://twitter.com/fxmozart_sol) or [GitHub Issues](https://github.com/alexcolls/z-trading/issues).
