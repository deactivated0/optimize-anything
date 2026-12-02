#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>

enum { ROWS = 5000, QUERIES = 7000, DOMAIN = 20011, INDEXED = 0 == 1 };

int main(void) {
    int keys[ROWS], prices[ROWS], index[DOMAIN] = {0};
    for (int i = 0; i < ROWS; ++i) {
        keys[i] = (i * 7919 + 17) % DOMAIN;
        prices[i] = (i * 31 + 11) % 10007;
        if (INDEXED) index[keys[i]] = prices[i];
    }
    int64_t checksum = 0;
    for (int j = 0; j < QUERIES; ++j) {
        int target = (j * 3571 + 23) % DOMAIN;
        int price = 0;
        if (INDEXED) {
            price = index[target];
        } else {
            for (int i = 0; i < ROWS; ++i) {
                if (keys[i] == target) {
                    price = prices[i];
                    break;
                }
            }
        }
        checksum += (int64_t)price * (j + 1);
    }
    printf("%" PRId64 "\n", checksum);
}
