<?php
const ROWS = 5000;
const QUERIES = 7000;
const DOMAIN = 20011;
const INDEXED = 0 === 1;

$keys = [];
$prices = [];
$index = array_fill(0, DOMAIN, 0);
for ($i = 0; $i < ROWS; ++$i) {
    $key = ($i * 7919 + 17) % DOMAIN;
    $price = ($i * 31 + 11) % 10007;
    $keys[] = $key;
    $prices[] = $price;
    if (INDEXED) $index[$key] = $price;
}
$checksum = 0;
for ($j = 0; $j < QUERIES; ++$j) {
    $target = ($j * 3571 + 23) % DOMAIN;
    $price = 0;
    if (INDEXED) {
        $price = $index[$target];
    } else {
        foreach ($keys as $id => $key) {
            if ($key === $target) {
                $price = $prices[$id];
                break;
            }
        }
    }
    $checksum += $price * ($j + 1);
}
echo $checksum, PHP_EOL;
