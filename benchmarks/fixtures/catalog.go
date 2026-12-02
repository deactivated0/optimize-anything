package main

import "fmt"

const rows = 5000
const queries = 7000
const domain = 20011
const indexed = 0 == 1

func main() {
	var keys, prices [rows]int
	var index [domain]int
	for i := 0; i < rows; i++ {
		keys[i] = (i*7919 + 17) % domain
		prices[i] = (i*31 + 11) % 10007
		if indexed {
			index[keys[i]] = prices[i]
		}
	}
	var checksum int64
	for j := 0; j < queries; j++ {
		target := (j*3571 + 23) % domain
		price := 0
		if indexed {
			price = index[target]
		} else {
			for i, key := range keys {
				if key == target {
					price = prices[i]
					break
				}
			}
		}
		checksum += int64(price) * int64(j+1)
	}
	fmt.Println(checksum)
}
