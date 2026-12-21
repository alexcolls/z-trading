# Nexow Architecture

## Overview

Nexow is a modular, event-driven trading platform built with Rust and Nuxt. This document describes how it works today, and marks what is planned.

## System Components

### 1. Engine (Rust Library)

**Purpose**: Core trading engine with strategy execution, synthetic data generation, and event streaming.

**Key Modules**:
- `types.rs`: Domain types (Bar, Order, Trade, Position, Metrics, etc.)
- `data.rs`: Synthetic data generation for simulation
- `strategy.rs`: Trading strategies (currently Random Forest classifier)
- `engine.rs`: Event loop, execution logic, and control flow

**Architecture Pattern**: Event-driven with channel-based communication

**Key Features**:
- Thread-based execution for CPU-intensive operations
- Crossbeam channels for lock-free communication
- Synthetic random-walk bar generation with configurable volatility
- ML-based strategy using smartcore Random Forest classifier
- Metrics after every bar: PnL, drawdown, win rate and trade count (Sharpe is a placeholder and always 0)

### 2. Server (Axum Binary)

**Purpose**: HTTP/WebSocket API server integrating the engine with databases.

**Key Modules**:
- `main.rs`: Server setup, routing, and lifecycle management
- `routes.rs`: API endpoints and WebSocket handlers
- `state.rs`: Application state (engine handle, DB pools)
- `db.rs`: Database connection management

**API Endpoints**:
- `GET /health` - Health check
- `GET /api/assets` - List available assets (placeholder)
- `POST /api/sim/start` - Start simulation/backtest
- `GET /api/sim/status` - Whether a simulation has been started since the server launched
- `GET /ws/stream` - WebSocket for real-time event streaming

**Database Connections**:
The server connects to PostgreSQL and TimescaleDB at startup, but doesn't store or read anything yet.

- **PostgreSQL (App)**: Planned for application data (runs, assets, users)
- **TimescaleDB**: Planned for time-series data (bars, trades, metrics)
- **Qdrant**: Vector database (reserved for ML features)

### 3. CLI (Rust Binary)

**Purpose**: Orchestrator for managing the entire platform lifecycle.

**Commands**:
- `nexow start` - Start all services (databases, server, station)
- `nexow stop` - Stop all services
- `nexow db up` - Start database containers
- `nexow db down` - Stop database containers
- `nexow db status` - Check database health
- `nexow check` - Verify prerequisites

**Responsibilities**:
- Docker Compose management
- Process spawning and monitoring
- Health checking and readiness probes
- PID file management for graceful shutdown

### 4. Station (Nuxt SPA)

**Purpose**: Web-based user interface for trading, analysis, and monitoring.

**Key Features**:
- SSR disabled (pure SPA for performance)
- Pinia state management
- WebSocket integration for real-time updates
- Tailwind CSS for styling
- Absolute imports via path aliases

**Pages**:
- `/dashboard` - Latest bar and metrics
- `/assets` - Available assets (empty for now)
- `/simulate` - Start simulations

**Planned pages**:
- `/strategies` - Strategy management
- `/portfolio` - Portfolio overview

## Data Flow

### Simulation/Backtest Flow

```
User (Station) 
  → POST /api/sim/start 
  → Server spawns Engine thread
  → Engine generates synthetic bars
  → Engine trains RF strategy
  → Engine executes strategy on test data
  → Engine emits events (Bar, Order, Metrics)
  → Server streams events via WebSocket
  → Station receives and displays updates
```

### Event Streaming

```
Engine Thread
  ↓ (Crossbeam channel)
EngineHandle.rx_evt
  ↓ (WebSocket upgrade)
Server WebSocket handler
  ↓ (JSON serialization)
Station WebSocket client
  ↓ (Pinia store)
Vue Components
```

## Process Boundaries

### Local Development

```
┌─────────────────────────────────────────┐
│  Docker Compose                          │
│  ┌──────────┐ ┌──────────┐ ┌────────┐  │
│  │Postgres  │ │TimescaleDB│ │Qdrant  │  │
│  │(app)     │ │(ts data)  │ │(vector)│  │
│  └──────────┘ └──────────┘ └────────┘  │
└─────────────────────────────────────────┘
            ↕ (SQL/gRPC)
┌─────────────────────────────────────────┐
│  Nexow Server (Axum)                     │
│  ┌────────────────────────────────────┐ │
│  │  Engine Thread                     │ │
│  │  (Random Forest Strategy)          │ │
│  └────────────────────────────────────┘ │
└─────────────────────────────────────────┘
            ↕ (HTTP/WS)
┌─────────────────────────────────────────┐
│  Station (Nuxt SPA)                      │
│  - Vue 3 Composition API                 │
│  - Pinia Stores                          │
│  - WebSocket Client                      │
└─────────────────────────────────────────┘
```

### Future: Distributed Deployment

```
┌──────────┐      ┌──────────┐      ┌──────────┐
│  Engine  │      │  Engine  │      │  Engine  │
│  Worker  │      │  Worker  │      │  Worker  │
└──────────┘      └──────────┘      └──────────┘
       ↕                ↕                 ↕
  ┌────────────────────────────────────────────┐
  │         Message Queue (Redis/NATS)          │
  └────────────────────────────────────────────┘
       ↕                ↕                 ↕
┌──────────┐      ┌──────────┐      ┌──────────┐
│  API     │      │  API     │      │  API     │
│  Server  │      │  Server  │      │  Server  │
└──────────┘      └──────────┘      └──────────┘
```

## Database Schema (planned)

These tables don't exist yet. The setup script only enables the TimescaleDB extension.

### PostgreSQL (App Database)

```sql
-- Simulation/backtest runs
CREATE TABLE runs (
  id UUID PRIMARY KEY,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  mode TEXT NOT NULL,              -- 'simulate' | 'backtest' | 'forwardtest'
  symbols TEXT[] NOT NULL,
  config JSONB,                     -- Engine configuration
  status TEXT NOT NULL              -- 'running' | 'completed' | 'failed'
);

-- Trading assets
CREATE TABLE assets (
  symbol TEXT PRIMARY KEY,
  lot_size DOUBLE PRECISION NOT NULL DEFAULT 1.0,
  tick_size DOUBLE PRECISION NOT NULL DEFAULT 0.01,
  asset_type TEXT,                  -- 'crypto' | 'stock' | 'forex' | etc.
  metadata JSONB
);
```

### TimescaleDB (Time-Series Data)

```sql
-- OHLCV bars (hypertable)
CREATE TABLE bars (
  ts TIMESTAMPTZ NOT NULL,
  symbol TEXT NOT NULL,
  open DOUBLE PRECISION,
  high DOUBLE PRECISION,
  low DOUBLE PRECISION,
  close DOUBLE PRECISION,
  volume DOUBLE PRECISION,
  PRIMARY KEY (ts, symbol)
);

SELECT create_hypertable('bars', 'ts', if_not_exists => TRUE);

-- Trade history (hypertable)
CREATE TABLE trades (
  ts TIMESTAMPTZ NOT NULL,
  run_id UUID NOT NULL,
  symbol TEXT NOT NULL,
  side TEXT NOT NULL,              -- 'buy' | 'sell'
  price DOUBLE PRECISION NOT NULL,
  quantity DOUBLE PRECISION NOT NULL,
  PRIMARY KEY (ts, run_id, symbol)
);

SELECT create_hypertable('trades', 'ts', if_not_exists => TRUE);
```

### Qdrant (Vector Database)

Reserved for future ML features:
- Strategy embeddings
- Pattern recognition
- Similar trade search
- Market regime classification

## Security Considerations

### Current (Development)

- No authentication (local development only)
- CORS allows all origins
- Database credentials in `.env`
- WebSocket connections unauthenticated

### Future (Production)

- [ ] JWT-based authentication
- [ ] CORS restricted to known origins
- [ ] Secrets managed via vault (HashiCorp Vault, AWS Secrets Manager)
- [ ] WebSocket authentication with tokens
- [ ] Rate limiting on API endpoints
- [ ] TLS/SSL for all connections
- [ ] Database connection pooling with limits
- [ ] Input validation and sanitization

## Performance

There are no benchmarks yet. Each simulation runs in its own thread and processes bars as fast as it can, without waiting for the bar interval. The server keeps up to 5 connections to each database.

## Scalability (planned)

### Vertical Scaling

- Increase server resources (CPU, RAM)
- Optimize database queries and indices
- Tune connection pool sizes

### Horizontal Scaling

- Deploy multiple API servers behind load balancer
- Distribute engine workers across machines
- Use message queue for engine coordination
- Shard databases by symbol or time range

## Technology Stack

| Component | Technology | Purpose |
|-----------|-----------|---------|
| Engine | Rust (std, smartcore) | Low-latency execution |
| Server | Axum, Tokio, SQLx | Async HTTP/WS API |
| CLI | Clap, Tokio | Process orchestration |
| Station | Nuxt 4, Vue 3, Pinia | User interface |
| Databases | PostgreSQL, TimescaleDB, Qdrant | Data persistence |
| Infrastructure | Docker, Docker Compose | Local development |

## Future Enhancements

### Python SDK

- PyO3-based Python bindings
- Poetry for dependency management
- Strategy development in Python
- Backtesting API wrapper
- Jupyter notebook integration

### Broker Integration

- Interactive Brokers (TWS API)
- Binance (REST + WebSocket)
- Coinbase, Kraken
- Alpaca, Charles Schwab
- Generic FIX protocol adapter

### Smart Contract Integration

- Solana program integration
- Ethereum smart contracts (Solidity)
- Bitcoin Script (limited)
- Cross-chain bridges
- On-chain settlement and liquidation

## Development Workflow

1. **Local Development**: Docker Compose + cargo + yarn
2. **Testing**: `cargo test`
3. **Linting**: rustfmt, clippy
4. **CI/CD**: a GitHub Actions workflow, [currently inactive](TESTING.md#continuous-integration)
5. **Deployment**: Docker images, Kubernetes (future)

## Monitoring & Observability

### Current

- Server logs via `tracing` crate
- Health check endpoint
- Manual database queries

### Future

- [ ] Prometheus metrics export
- [ ] Grafana dashboards
- [ ] Distributed tracing (Jaeger/Zipkin)
- [ ] Error tracking (Sentry)
- [ ] Performance profiling

## References

- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Axum Documentation](https://docs.rs/axum)
- [Nuxt Documentation](https://nuxt.com/docs)
- [TimescaleDB Best Practices](https://docs.timescale.com/timescaledb/latest/how-to-guides/)
