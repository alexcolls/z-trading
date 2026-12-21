# Algorithm guide

This guide describes the scripts in [`algos/`](../algos), grouped by family. Most are research scripts written in 2019–2020, and they range from finished trading systems to one-off plots and API tests. Read a script before you run it.

- [Folders](#folders)
- [Before you run a script](#before-you-run-a-script)
- [Where to start](#where-to-start)
- [Strategies](#strategies): [Alice](#alice-series) · [Trend filters](#trend-filter-comparison) · [Currency strength](#currency-strength) · [Long-short and z-score](#long-short-and-z-score-portfolios) · [Intraday FX](#intraday-fx) · [Cointegration](#cointegration) · [Options](#options) · [Machine learning](#machine-learning)
- [Data-driven research](#data-driven-research): [COT](#cot-positioning) · [Macro](#macroeconomic-data) · [FX futures](#fx-futures) · [Crypto](#crypto)
- [Learning and utilities](#learning-and-utilities)
- [Python scripts](#python-scripts)
- [R scripts](#r-scripts)
- [Adding a script](#adding-a-script)

## Folders

| Folder | Contents |
|---|---|
| `algos/c/` | 326 lite-C scripts, plus 4 C++ files |
| `algos/py/` | 12 Python scripts for market statistics and risk sizing |
| `algos/py/oanda/` | 23 Python scripts for the OANDA API, dashboards and MySQL |
| `algos/r/` | R scripts for machine learning and plots |
| `algos/data/` | Sample CSV data and compiled Zorro scripts (`.x`) |
| `algos/config/` | Zorro settings (`z.ini`) |

## Before you run a script

- **Copy scripts directly into Zorro's `Strategy` folder.** The trend filter scripts include `Strategy\TrendMMI.c`, so subfolders break them.
- **Provide the asset list.** Many scripts call `assetList(...)` with a list that isn't in this repository, such as `AssetsFix`, `AssetsFix45`, `FX28` or `OandaEuropeIndex`. Create it in `History`, or point the script to a list you have.
- **Provide the shared header.** 83 scripts include `NexowFunctions.h`, an older name for [`engine/include/nexow.h`](../engine/include/nexow.h). Save a copy of `nexow.h` under that name.
- **Check the trading costs.** More than 30 scripts set `Spread`, `Commission` or swaps to zero. Remove that line before you trust a backtest.

## Where to start

| Level | Scripts |
|---|---|
| New to Zorro | `Workshop1.c` to `Workshop8.c`, then `Alice1a.c` |
| Comfortable with backtests | `Alice2*.c` and `Alice3*.c`, then the trend filter comparison |
| Building portfolios | `FXG10_LongShort_v2.c`, `GRAVITY_v1.1.c`, `MVO.c` |
| Exploring new data | `COT.c`, `Eco0.c`, `DeepLearn.c` |

## Strategies

### Alice series

A sequence that develops from a simple trend system to optimization, portfolios and pattern learning.

| Script | What it does |
|---|---|
| `Alice1a.c` | Trend following: trades the turning points of a 500-bar low-pass filter, with a 4×ATR stop |
| `Alice1b.c` | Adds a Market Meanness Index filter to skip markets that aren't trending |
| `Alice2a.c`, `Alice2b.c` | Counter-trend: band-pass filter and Fisher transform on 4-hour bars |
| `Alice2c.c`, `Alice2d.c` | The counter-trend system with optimized parameters |
| `Alice3a.c` | Runs the trend and counter-trend systems together on EUR/USD and USD/JPY, with walk-forward optimization |
| `Alice3b.c` | The same portfolio with three ways to allocate capital: fixed 1%, half of OptimalF, and square-root reinvestment |
| `Alice4a.c`, `Alice4a_2.c` | Learns candle patterns on daily EUR/USD bars with Zorro's `PATTERN` method |
| `Alice4b.c` | Tests the pattern system against 1,000 shuffled price curves |
| `Alice5a.c`, `Alice5b.c` | **Do not trade.** Show how "scam robots" fake a high win rate, the second with martingale sizing |

### Trend filter comparison

`TrendMMI.c` is a test harness. It trades the turning points of a smoothed price on EUR/USD, SPX500 and XAG/USD over three timeframes, with an optional Market Meanness Index filter. Each of these scripts supplies a different filter:

| Script | Filter |
|---|---|
| `TrendSMA.c` | Simple moving average |
| `TrendEMA.c` | Exponential moving average |
| `TrendHMA.c` | Hull moving average |
| `TrendALMA.c` | Arnaud Legoux moving average |
| `TrendZMA.c` | Zero-lag moving average |
| `TrendLinearReg.c` | Linear regression |
| `TrendLaguerre.c` | Laguerre filter |
| `TrendLowPass.c` | Second-order low-pass filter |
| `TrendSmooth.c` | Ehlers' smoothing filter |
| `TrendDecycle.c` | Ehlers' decycler |

The harness defines `NO_COSTS`, so results exclude trading costs. `algos/data/TrendTest.bat` trains the filters one after another.

Related scripts: `Trend.c` (a variant of the harness), `TrendCounter.c`, `ZLMAtrend.c`, `ZigZag*.c` and `SuperTrendDAX*.c`.

### Currency strength

The `G12` scripts estimate the strength of 12 currencies and metals (AUD, CAD, CHF, EUR, GBP, HKD, JPY, NZD, SGD, USD, XAG, XAU). Each currency adds up the log returns of all its pairs:

```c
#define R log(price(0))-log(price(1))

asset("AUD/CAD"); r = R; AUD += r; CAD -= r;
asset("AUD/CHF"); r = R; AUD += r; CHF -= r;
```

A pair is traded when one currency rises above its own average while the other falls below it.

| Scripts | What they do |
|---|---|
| `G12.c`, `G12x.c`, `Strategy_G12.c` | The multi-currency system |
| `G12_EURUSD.c`, `G12_GBPJPY.c`… | Versions for a single pair (7 pairs) |
| `CurrencyIndex*.c`, `Currency_Index.c`, `FXindex*.c` | The currency indices alone, for charts and other signals |

### Long-short and z-score portfolios

| Scripts | Approach |
|---|---|
| `LongShort*.c`, `FXG10_LongShort_*.c` | Rank FX pairs by their distance from two moving averages, then trade the strongest against the weakest |
| `FXG8_LongShort_COT.c` | A long-short system that adds COT positioning |
| `FX_G8_USD_Zstar*.c`, `FXG10_Zstar.c` | Trade against turning points in each pair's 120-bar z-score |
| `FXG3_SuperNova*.c` | The z-score signal on EUR/USD, GBP/USD and EUR/GBP, combined with weekly ranges |
| `GRAVITY_v1.c`, `GRAVITY_v1.1.c` | The z-score signal on 45 instruments, with portfolio risk limits that switch to phantom trades during drawdowns |

### Intraday FX

All of these use 1-minute bars with **trading costs set to zero**. Real spreads can remove the entire edge.

| Scripts | Approach |
|---|---|
| `FXmarketmaking1.c` to `FXmarketmaking6.c` | Limit orders around the middle of the weekly range, during set trading hours |
| `LiquidityGapsStrat1.c`, `LiquidityGapsStrat2.c` | Fade breakouts from the overnight range with limit orders |

`TradingSessions*.c` measures how returns differ between the Asian, European and American sessions.

### Cointegration

`Coint Eq Ind Oanda.c` and `Coint Eq Ind Oanda2.c` trade every pair among 16 equity indices long-short. `Sebas.c` and `Sebas2.c` are variants of the same system.

### Options

| Script | What it does |
|---|---|
| `Workshop8.c`, `OptionsSimple.c` | Basic option-selling systems |
| `OptionsSellRandom.c` | Sells random calls and puts, as a baseline for comparison |
| `OptionsSimulate.c` | Generates artificial option chains from the price of the underlying |
| `OptionsCalculator.c` | Calculates price and delta (pricing needs the R package RQuantLib) |
| `OptionsCurve.c`, `OptionsCurve2.c`, `PayOff.c` | Payoff diagrams for option combinations |
| `TradeOptions.c` | Tests option orders with a broker connection |

### Machine learning

| Scripts | Method |
|---|---|
| `Alice4*.c`, `Workshop7.c` | Candle patterns (`PATTERN`) |
| `Perceptron.c`, `DTree.c` | Zorro's built-in perceptron and decision tree |
| `DeepLearn.c`, `DeepSignals.c` | A neural network trained in R through `advise(NEURAL)` |

`DeepLearn.c` uses `DeepLearn.r`, which must be in the same folder. To try another library, replace that file with [`DeepLearnH2O.r`, `DeepLearnKeras.r` or `DeepLearnMX.r`](#r-scripts).

## Data-driven research

These scripts download data from Quandl, now Nasdaq Data Link, and need your own `QuandlKey` in `Zorro.ini`. Some dataset codes may no longer be available.

### COT positioning

`COT.c` to `COT11.c` study the positions of commercial, non-commercial and retail traders from the CFTC's weekly Commitments of Traders reports. Most only plot them; `COT5.c`, `COT9.c`, `COT11.c` and `COTstrat3.c` place trades. `COTstrat1.c` and `COTstrat2.c` calculate signals without trading them.

```c
var Fast = COT_CommercialIndex(1,COT_Code,6*20);
var Slow = COT_CommercialIndex(1,COT_Code,12*20);
```

### Macroeconomic data

`Eco0.c` to `Eco13.c` and `Economics1.c` compare indicators such as GDP growth, inflation, interest rates, unemployment and trade balance between two economies. Most of them trade on the result; `Eco0.c`, `Eco3.c`, `Eco5.c`, `Eco10.c` and `Eco11.c` only plot it.

### FX futures

`FXfutures*.c` and `FXmajFutvsSpot*.c` compare CME currency futures with spot prices.

### Crypto

`BTCUSD_v1.c`, `BTCUSD_vol.c`, `CryptoFac1.c` and `CryptoFac2.c` explore Bitcoin data and place no trades. `Deribittest.c` is an empty placeholder.

## Learning and utilities

| Purpose | Scripts |
|---|---|
| Tutorials | `Workshop1.c`–`Workshop8.c`: variables, functions, loops, trend trading, counter-trend, money management, machine learning, options |
| Example charts | `Image1.c`–`Image10.c`: Renko bars, random walks, spectral analysis, filters |
| Indicators and filters | `Ehlers.c`, `SpectralFilters.c`, `Spectrum.c`, `Filter.c`, `ImpulseResponse.c`, `Regime.c` |
| Capital allocation | `MVO.c`, `MVOTest.c`, `MarkowitzTest.c`, `EFrontier.c`, `Allocation*.c`, `LotsAlloc.c` |
| Testing for overfitting | `Bootstrap.c`, `BootstrapMMI.c` (White's Reality Check), `Detrend.c` |
| Price data | `Download.c`, `DownloadEOD.c`, `CSVtoHistory.c`, `CSVtoOptions.c`, `History.c`, `GapFinder.c`, `RecordT1.c` |
| Trading costs | `OandaSpreads*.c`, `TradeCosts.c`, `HistoricalSwaps.c`, `MinWinRate.c` |
| Market statistics | `OandaVolatility*.c`, `OandaCorrelations.c`, `Heatmap.c`, `Distribution.c` |
| Broker checks | `TradeTest.c`, `BrokerArb.c` |
| R and Python bridges | `RTest.c`, `R1.c`–`R3.c`, `PythonTest*.c`, `DataToPython.c` |
| Experiments | `X1.c`–`X15.c` and other single scripts |

`X10.c` contains R code despite its extension, and `Edgar.c` only plots a moving average.

## Python scripts

The [README](../README.md#python-tools) covers installation, credentials and running the dashboard.

### Risk and monitoring

| Script | What it does |
|---|---|
| `oanda/TraderDashboard.py` | Updates a Google Sheet with account details, positions, and the largest long and short size per instrument. **Start here.** |
| `oanda/TraderDashboard2.py`, `oanda/TraderDashboard_backup.py`, `oanda/Trader6.py` | Other versions of the dashboard |
| `RiskManager.py`, `oanda/Trader.py` | A one-time version of the position sizing |
| `oanda/OandaAccount.py`, `oanda/OandaPostions.py` | Account details and open positions |

The dashboard calculates sizes in two steps:

1. Each instrument gets a maximum size based on your hard stop and its average volatility.
2. That maximum shrinks as open positions in correlated instruments use up the risk budget.

### Market statistics

| Script | Writes to the sheet |
|---|---|
| `IntradayATR.py` | True range by hour of day |
| `IntradayCorrelation.py` | How often consecutive hours move in the same direction |
| `IntradaySpreads.py` | Spread by hour of day |
| `IntradayVolume.py`, `IntraweekVolume.py` | Volume by hour and by weekday |
| `Stats.py` | Average volatility, return and standard deviation over 12 periods |
| `oanda/OandaEuropeStatsDB.py` | Correlations, volatilities, returns and Sharpe ratios, saved to MySQL. The dashboard needs these tables. |

### OandaLib

`oanda/OandaLib.py` is the shared module. It creates its OANDA client when imported, so set `OANDA_TOKEN` and `OANDA_ACCOUNT_ID` first.

| Function | Returns |
|---|---|
| `Oanda_Prices(accountID, params)` | Bid, ask, mid and relative spread per instrument |
| `Oanda_Candles(Symbol, params)` | Price history with return, volatility and volume |
| `Oanda_Spreads(params)` | Historical average spreads |
| `GSapi(GSname, GSsheet)` | A Google Sheets worksheet |

```python
import OandaLib as lib    # needs algos/py/oanda on the Python path

candles = lib.Oanda_Candles('EUR_USD', {'granularity': 'H1', 'count': '500'})
print(candles[['Close', 'Return', 'Volatility']].tail())
```

### Other scripts

- `oanda/Oanda1.py` to `oanda/Oanda8.py`, `oanda/Trader1.py` and `oanda/OandaCorrelations*.py` are earlier experiments that led to `OandaLib`.
- `oanda/OandaSymbolsToSQL.py` exports price history to MySQL. It is unfinished and has a syntax error.
- `GoogleService.py`, `GoogleService2.py` and `GSOA_Overview.py` are Google Sheets examples.
- `Permutation.py` and `Permutation2.py` list the possible asset combinations for a portfolio.

## R scripts

| Script | What it does |
|---|---|
| `DeepLearn.r`, `DeepLearn2.r`, `DeepSignals.r` | Neural networks with `deepnet` |
| `DeepLearnH2O.r`, `DeepLearnKeras.r`, `DeepLearnMX.r` | The same interface with H2O, Keras and MXNet |
| `data_pipeline.r` | Downloads and stores prices with `quantmod` |
| `R4.r`, `R_Dash*.r`, `Rplot.r`, `TimeSeriesPlot.r` | Plots and dashboards |
| `TestR.r`, `r_test*.r` | Checks for the R installation and the bridge |

The Quandl scripts read their key from `QUANDL_API_KEY`, and `data_pipeline.r` reads `ALPHAVANTAGE_API_KEY`.

## Adding a script

1. Put it in the folder for its language: `algos/c`, `algos/py` or `algos/r`.
2. Name related versions consistently, for example `Breakout1.c` and `Breakout2.c`.
3. Start with a comment that gives the idea, instruments, timeframe and data it needs.
4. State the spread, commission and slippage you tested with.
5. Read credentials from a prompt or an environment variable, never from the source.
6. Add it to the matching table in this guide.
