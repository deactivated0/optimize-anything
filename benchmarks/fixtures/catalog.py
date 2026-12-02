"""Standalone benchmark workload. The CLI and runner are Rust binaries."""

ROWS, QUERIES, DOMAIN = 5000, 7000, 20011
INDEXED = 0 == 1


def main():
    keys, prices = [], []
    index = [0] * DOMAIN
    for i in range(ROWS):
        key = (i * 7919 + 17) % DOMAIN
        price = (i * 31 + 11) % 10007
        keys.append(key)
        prices.append(price)
        if INDEXED:
            index[key] = price
    checksum = 0
    for j in range(QUERIES):
        target = (j * 3571 + 23) % DOMAIN
        price = 0
        if INDEXED:
            price = index[target]
        else:
            for i, key in enumerate(keys):
                if key == target:
                    price = prices[i]
                    break
        checksum += price * (j + 1)
    print(checksum)


if __name__ == "__main__":
    main()
