# upfmt-cli

Small command-line formatter for uptime counters. It turns a raw seconds value into days, hours, and minutes, and can export the same breakdown as CSV when you need a spreadsheet-friendly batch.

## What it does

- Accepts one seconds value: `upfmt 93784`.
- Prints a compact duration: `1d 2h 3m`.
- Drops the seconds field from the compact text while keeping it in CSV output.
- Reads newline-delimited seconds from stdin when `--csv` is used without arguments.
- Rejects empty input, non-digits, and values that overflow `u64`.

## Usage

```sh
cargo run -- 93784
# 1d 2h 3m
```

CSV export:

```sh
printf '93784\n3661\n' | cargo run -- --csv
```

```csv
total_seconds,days,hours,minutes,seconds
93784,1,2,3,4
3661,0,1,1,1
```

You can also pass values directly: `cargo run -- --csv 60 120`.

## Edge cases

- Input is trimmed before parsing.
- Values below one minute render as `0m`.
- The compact form always includes minutes, even when zero.
- CSV mode skips blank lines from stdin.

## Tests

```sh
cargo test
```
