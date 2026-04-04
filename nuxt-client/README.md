# Nuxt Frontend

This Nuxt app renders fun moon stats:
- Leaderboard
- Biggest moons
- Last moons

## Run locally

```bash
npm install
npm run dev
```

By default it requests backend data from:

```bash
http://127.0.0.1:8080/api/dashboard
```

Override with:

```bash
NUXT_PUBLIC_MOON_API_BASE=http://your-api-host
```
