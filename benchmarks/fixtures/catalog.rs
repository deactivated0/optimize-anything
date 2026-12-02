const ROWS: usize = 5000;
const QUERIES: usize = 7000;
const DOMAIN: usize = 20011;
const INDEXED: bool = 0 == 1;

fn main() {
    let mut rows = Vec::with_capacity(ROWS);
    let mut index = vec![0u64; DOMAIN];
    for i in 0..ROWS {
        let key = (i * 7919 + 17) % DOMAIN;
        let price = ((i * 31 + 11) % 10007) as u64;
        rows.push((key, price));
        if INDEXED {
            index[key] = price;
        }
    }
    let mut checksum = 0u64;
    for j in 0..QUERIES {
        let target = (j * 3571 + 23) % DOMAIN;
        let price = if INDEXED {
            index[target]
        } else {
            rows.iter().find(|&&(key, _)| key == target).map_or(0, |&(_, price)| price)
        };
        checksum += price * (j as u64 + 1);
    }
    println!("{checksum}");
}
