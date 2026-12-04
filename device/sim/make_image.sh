#!/bin/bash

# stop script on error
set -e

"$(realpath ../../.venv)/bin/python" scripts/adj_version.py $1
cargo build
