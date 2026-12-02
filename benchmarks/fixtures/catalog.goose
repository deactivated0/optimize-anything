fn main() {
    let indexed = 0 == 1;
    let rows = 5000;
    let queries = 7000;
    let domain = 20011;
    var keys: i64[5000] = [0; 5000];
    var prices: i64[5000] = [0; 5000];
    var index: i64[20011] = [0; 20011];
    for i in rows {
        keys[i] = (i * 7919 + 17) % domain;
        prices[i] = (i * 31 + 11) % 10007;
        if indexed { index[keys[i]] = prices[i]; }
    }
    var checksum: i64 = 0;
    for j in queries {
        let target = (j * 3571 + 23) % domain;
        var price: i64 = 0;
        if indexed {
            price = index[target];
        } else {
            for i in rows {
                if keys[i] == target {
                    price = prices[i];
                    break;
                }
            }
        }
        checksum += price * (j + 1);
    }
    print(checksum, "\n");
}
