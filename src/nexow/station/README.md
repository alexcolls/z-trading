# Nexow Station

The web interface for [Nexow](../README.md), built with Nuxt, Pinia and Tailwind CSS. It runs entirely in the browser, without server-side rendering.

| Page | What it does |
|---|---|
| `/simulate` | Starts a simulation |
| `/dashboard` | Shows the latest bar and metrics over a WebSocket |
| `/assets` | Lists assets. Empty until data connections exist. |

## Commands

You need Node.js 22.22+ or 24.15+ and Yarn.

```bash
yarn install
yarn dev        # http://127.0.0.1:3000
yarn build      # production build
yarn preview    # serve the production build
```

The interface connects to the server at `http://127.0.0.1:8080`. To change that, set `NUXT_PUBLIC_API_BASE_URL`.
