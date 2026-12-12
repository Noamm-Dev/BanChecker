# BanChecker

Small Rust API that tracks Hypixel's Watchdog and staff ban counts.

It polls `https://api.hypixel.net/v2/punishmentstats` once a minute and saves every snapshot to a SQLite database, so you can see how many bans happened in the last 5 minutes.

## Config

Everything is read from environment variables. There's an example at [.env.example](.env.example).

| Variable          | Default   | Description                        |
|-------------------|-----------|------------------------------------|
| `HYPIXEL_API_KEY` | required  | your Hypixel api key               |
| `PORT`            | `3000`    | port the API listens on            |
| `DATABASE_PATH`   | `data.db` | where the SQLite database is saved |

## Endpoints

### `GET /punishments`

The latest snapshot.

```json
{
  "success": true,
  "data": {
    "fetched_at": 1765540800,
    "watchdog_last_minute": 3,
    "watchdog_rolling_daily": 4512,
    "watchdog_total": 9123456,
    "staff_rolling_daily": 1820,
    "staff_total": 4567890
  }
}
```

### `GET /punishments/5min | /punishments/15min`

Bans between the latest snapshot and the one from 5 minutes before it.
Returns `503` until it has enough minutes of data.

```json
{
  "success": true,
  "data": {
    "watchdog": 14,
    "staff": 6
  }
}
```

Errors look like this, with a `503` while there's no data yet and a `500` if the database fails:

```json
{ "success": false, "error": "No punishment stats fetched yet" }
```

## License

[BSD 3-Clause](LICENSE).