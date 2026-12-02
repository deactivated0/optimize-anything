"""Deterministic catalog lookup workload with two interchangeable strategies."""

import argparse
import json
import random


def reference(items, queries):
    return [next((price for key, price in items if key == query), None) for query in queries]


def indexed(items, queries):
    prices = {}
    for key, price in items:
        prices.setdefault(key, price)
    return [prices.get(query) for query in queries]


def fixture(count, lookups, seed):
    randomizer = random.Random(seed)
    items = [(randomizer.randrange(max(count * 2, 1)), randomizer.randrange(5000)) for _ in range(count)]
    queries = [randomizer.randrange(max(count * 3, 1)) for _ in range(lookups)]
    return items, queries


def main(strategy):
    cli = argparse.ArgumentParser()
    cli.add_argument("--seed", type=int, default=2026)
    cli.add_argument("--items", type=int, default=5000)
    cli.add_argument("--lookups", type=int, default=6000)
    options = cli.parse_args()
    items, queries = fixture(options.items, options.lookups, options.seed)
    print(json.dumps(strategy(items, queries)))


if __name__ == "__main__":
    main(reference)
