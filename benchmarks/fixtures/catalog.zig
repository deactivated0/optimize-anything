const std = @import("std");
const rows = 5000;
const queries = 7000;
const domain = 20011;
const indexed = 0 == 1;

pub fn main() !void {
    var keys: [rows]usize = undefined;
    var prices: [rows]u64 = undefined;
    var index = [_]u64{0} ** domain;
    for (0..rows) |i| {
        keys[i] = (i * 7919 + 17) % domain;
        prices[i] = (i * 31 + 11) % 10007;
        if (indexed) index[keys[i]] = prices[i];
    }
    var checksum: u64 = 0;
    for (0..queries) |j| {
        const target = (j * 3571 + 23) % domain;
        var price: u64 = 0;
        if (indexed) {
            price = index[target];
        } else {
            for (keys, prices) |key, entry_price| {
                if (key == target) {
                    price = entry_price;
                    break;
                }
            }
        }
        checksum += price * (j + 1);
    }
    var output: [64]u8 = undefined;
    const text = try std.fmt.bufPrint(&output, "{d}\n", .{checksum});
    try std.fs.File.stdout().writeAll(text);
}
