# BenchGUI

A web GUI on top of the Frappe **Bench** CLI.

- **Backend**: Rust with [Loco](https://loco.rs) (axum-based), shells out to the `bench` binary.
- **Frontend**: Vue 3 + [Frappe UI](https://github.com/frappe/frappe-ui) (Tailwind).
- **Single-admin**, localhost-first. Manages sites, apps, migrations, backups, maintenance/developer modes, and a generic command runner that can execute *any* bench command.

## Run

```sh
# build frontend
cd frontend && npm install && npm run build && cd ..

# run server (bench root configurable via BENCH_ROOT)
BENCH_ROOT=/path/to/bench PORT=5150 cargo run -- start
```

Open http://127.0.0.1:5150

## API

All bench operations are exposed under `/api/bench/*`:
- `GET /api/bench/info`
- `GET /api/bench/sites`, `POST /api/bench/sites` (create), `POST /api/bench/sites/drop`
- `POST /api/bench/sites/use`, `/migrate`, `/backup`, `/clear-cache`, `/maintenance`, `/developer-mode`, `/set-config`, `/apps`
- `GET /api/bench/apps`, `POST /api/bench/apps/install|remove|uninstall|get`
- `POST /api/bench/command` (generic runner)

## Notes

- The backend executes the real `bench` CLI, so behaviour matches the CLI exactly.
- `BENCH_ROOT` (default `/home/giris/bench`) and `BENCH_BIN` (default `bench`) env vars configure the target bench.
- Auth uses Loco's built-in JWT user model.
