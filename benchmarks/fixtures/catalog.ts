const rows = 5000;
const queries = 7000;
const domain = 20011;
const indexed = 0 === 1;

const keys = new Int32Array(rows);
const prices = new Int32Array(rows);
const index = new Int32Array(domain);
for (let i = 0; i < rows; i++) {
    keys[i] = (i * 7919 + 17) % domain;
    prices[i] = (i * 31 + 11) % 10007;
    if (indexed) index[keys[i]] = prices[i];
}
let checksum = 0;
for (let j = 0; j < queries; j++) {
    const target = (j * 3571 + 23) % domain;
    let price = 0;
    if (indexed) {
        price = index[target];
    } else {
        for (let i = 0; i < rows; i++) {
            if (keys[i] === target) {
                price = prices[i];
                break;
            }
        }
    }
    checksum += price * (j + 1);
}
console.log(checksum);
