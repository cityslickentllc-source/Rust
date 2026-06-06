#!/usr/bin/env python3
from pathlib import Path

config_path = Path(__file__).with_name("bitcoin-config.toml")
if not config_path.exists():
    raise SystemExit(f"Missing config file: {config_path}")

with config_path.open("rb") as f:
    data = __import__("tomllib").load(f)

address = data.get("payout_address")
if not address:
    raise SystemExit("No payout_address found in bitcoin-config.toml")

print("Bitcoin payout address:", address)
