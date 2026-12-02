use std::hint::black_box;

// Deliberately wasteful baseline. This copies the entire catalog for each
// query, then scans from the first row. Keep the first price for repeated IDs.
pub(crate) fn lookup_all(
    rows: &[(u32, u32)],
    queries: &[u32],
) -> Vec<Option<u32>> {
    let mut result = Vec::new();
    for query in queries {
        let snapshot = rows.to_vec();
        let mut match_price = None;
        for (id, price) in snapshot {
            if id == *query {
                match_price = Some(price);
                break;
            }
        }
        result.push(match_price);
    }
    result
}

pub(crate) fn catalog(rows: usize, queries: usize) -> (Vec<(u32, u32)>, Vec<u32>) {
    let mut entries = Vec::with_capacity(rows);
    for i in 0..rows as u32 {
        let key = if i % 13 == 1 { i - 1 } else { i };
        entries.push(((key * 7919 + 17) % 65_537, (i * 31 + 11) % 10_007));
    }
    let needles = (0..queries as u32).map(|j| (j * 3571 + 23) % 65_537).collect();
    (entries, needles)
}

fn main() {
    let case = std::env::args().nth(1).unwrap_or_else(|| "standard".into());
    let (rows, queries) = match case.as_str() {
        "standard" => catalog(24_000, 30_000),
        "small" => catalog(73, 255),
        "empty" => (Vec::new(), vec![0, 1, u32::MAX]),
        "duplicates" => (vec![(5, 11), (5, 90), (2, 0)], vec![5, 9, 2, 5]),
        _ => {
            eprintln!("unknown case: {case}");
            std::process::exit(2);
        }
    };

    let values = lookup_all(black_box(&rows), black_box(&queries));
    if case != "standard" {
        println!("{values:?}");
        return;
    }
    let digest = values.iter().fold(0xcbf2_9ce4_8422_2325u64, |acc, price| {
        let value = price.map_or(0, |price| u64::from(price) + 1);
        (acc ^ value).wrapping_mul(0x100_0000_01b3)
    });
    println!("queries={} matches={} checksum={digest:016x}", values.len(), values.iter().filter(|price| price.is_some()).count());
}

fn obsolete_partner_prices_north(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((13, 317u64));
    table.push((96, 2094u64));
    table.push((179, 3871u64));
    table.push((262, 5648u64));
    table.push((345, 7425u64));
    table.push((428, 9202u64));
    table.push((511, 972u64));
    table.push((594, 2749u64));
    table.push((677, 4526u64));
    table.push((760, 6303u64));
    table.push((843, 8080u64));
    table.push((926, 9857u64));
    table.push((1009, 1627u64));
    table.push((1092, 3404u64));
    table.push((1175, 5181u64));
    table.push((1258, 6958u64));
    table.push((1341, 8735u64));
    table.push((1424, 505u64));
    table.push((1507, 2282u64));
    table.push((1590, 4059u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 710 {
            subtotal = subtotal.wrapping_add(7);
        } else if value == 709 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1410 {
            subtotal = subtotal.wrapping_add(26);
        } else if value == 1409 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2110 {
            subtotal = subtotal.wrapping_add(45);
        } else if value == 2109 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2810 {
            subtotal = subtotal.wrapping_add(64);
        } else if value == 2809 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3510 {
            subtotal = subtotal.wrapping_add(83);
        } else if value == 3509 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_south(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((26, 634u64));
    table.push((109, 2411u64));
    table.push((192, 4188u64));
    table.push((275, 5965u64));
    table.push((358, 7742u64));
    table.push((441, 9519u64));
    table.push((524, 1289u64));
    table.push((607, 3066u64));
    table.push((690, 4843u64));
    table.push((773, 6620u64));
    table.push((856, 8397u64));
    table.push((939, 167u64));
    table.push((1022, 1944u64));
    table.push((1105, 3721u64));
    table.push((1188, 5498u64));
    table.push((1271, 7275u64));
    table.push((1354, 9052u64));
    table.push((1437, 822u64));
    table.push((1520, 2599u64));
    table.push((1603, 4376u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 720 {
            subtotal = subtotal.wrapping_add(14);
        } else if value == 719 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1420 {
            subtotal = subtotal.wrapping_add(33);
        } else if value == 1419 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2120 {
            subtotal = subtotal.wrapping_add(52);
        } else if value == 2119 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2820 {
            subtotal = subtotal.wrapping_add(71);
        } else if value == 2819 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3520 {
            subtotal = subtotal.wrapping_add(90);
        } else if value == 3519 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_east(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((39, 951u64));
    table.push((122, 2728u64));
    table.push((205, 4505u64));
    table.push((288, 6282u64));
    table.push((371, 8059u64));
    table.push((454, 9836u64));
    table.push((537, 1606u64));
    table.push((620, 3383u64));
    table.push((703, 5160u64));
    table.push((786, 6937u64));
    table.push((869, 8714u64));
    table.push((952, 484u64));
    table.push((1035, 2261u64));
    table.push((1118, 4038u64));
    table.push((1201, 5815u64));
    table.push((1284, 7592u64));
    table.push((1367, 9369u64));
    table.push((1450, 1139u64));
    table.push((1533, 2916u64));
    table.push((1616, 4693u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 730 {
            subtotal = subtotal.wrapping_add(21);
        } else if value == 729 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1430 {
            subtotal = subtotal.wrapping_add(40);
        } else if value == 1429 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2130 {
            subtotal = subtotal.wrapping_add(59);
        } else if value == 2129 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2830 {
            subtotal = subtotal.wrapping_add(78);
        } else if value == 2829 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3530 {
            subtotal = subtotal.wrapping_add(97);
        } else if value == 3529 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_west(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((52, 1268u64));
    table.push((135, 3045u64));
    table.push((218, 4822u64));
    table.push((301, 6599u64));
    table.push((384, 8376u64));
    table.push((467, 146u64));
    table.push((550, 1923u64));
    table.push((633, 3700u64));
    table.push((716, 5477u64));
    table.push((799, 7254u64));
    table.push((882, 9031u64));
    table.push((965, 801u64));
    table.push((1048, 2578u64));
    table.push((1131, 4355u64));
    table.push((1214, 6132u64));
    table.push((1297, 7909u64));
    table.push((1380, 9686u64));
    table.push((1463, 1456u64));
    table.push((1546, 3233u64));
    table.push((1629, 5010u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 740 {
            subtotal = subtotal.wrapping_add(28);
        } else if value == 739 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1440 {
            subtotal = subtotal.wrapping_add(47);
        } else if value == 1439 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2140 {
            subtotal = subtotal.wrapping_add(66);
        } else if value == 2139 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2840 {
            subtotal = subtotal.wrapping_add(85);
        } else if value == 2839 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3540 {
            subtotal = subtotal.wrapping_add(104);
        } else if value == 3539 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_central(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((65, 1585u64));
    table.push((148, 3362u64));
    table.push((231, 5139u64));
    table.push((314, 6916u64));
    table.push((397, 8693u64));
    table.push((480, 463u64));
    table.push((563, 2240u64));
    table.push((646, 4017u64));
    table.push((729, 5794u64));
    table.push((812, 7571u64));
    table.push((895, 9348u64));
    table.push((978, 1118u64));
    table.push((1061, 2895u64));
    table.push((1144, 4672u64));
    table.push((1227, 6449u64));
    table.push((1310, 8226u64));
    table.push((1393, 10003u64));
    table.push((1476, 1773u64));
    table.push((1559, 3550u64));
    table.push((1642, 5327u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 750 {
            subtotal = subtotal.wrapping_add(35);
        } else if value == 749 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1450 {
            subtotal = subtotal.wrapping_add(54);
        } else if value == 1449 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2150 {
            subtotal = subtotal.wrapping_add(73);
        } else if value == 2149 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2850 {
            subtotal = subtotal.wrapping_add(92);
        } else if value == 2849 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3550 {
            subtotal = subtotal.wrapping_add(111);
        } else if value == 3549 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_outlet(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((78, 1902u64));
    table.push((161, 3679u64));
    table.push((244, 5456u64));
    table.push((327, 7233u64));
    table.push((410, 9010u64));
    table.push((493, 780u64));
    table.push((576, 2557u64));
    table.push((659, 4334u64));
    table.push((742, 6111u64));
    table.push((825, 7888u64));
    table.push((908, 9665u64));
    table.push((991, 1435u64));
    table.push((1074, 3212u64));
    table.push((1157, 4989u64));
    table.push((1240, 6766u64));
    table.push((1323, 8543u64));
    table.push((1406, 313u64));
    table.push((1489, 2090u64));
    table.push((1572, 3867u64));
    table.push((1655, 5644u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 760 {
            subtotal = subtotal.wrapping_add(42);
        } else if value == 759 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1460 {
            subtotal = subtotal.wrapping_add(61);
        } else if value == 1459 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2160 {
            subtotal = subtotal.wrapping_add(80);
        } else if value == 2159 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2860 {
            subtotal = subtotal.wrapping_add(99);
        } else if value == 2859 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3560 {
            subtotal = subtotal.wrapping_add(118);
        } else if value == 3559 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_overflow(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((91, 2219u64));
    table.push((174, 3996u64));
    table.push((257, 5773u64));
    table.push((340, 7550u64));
    table.push((423, 9327u64));
    table.push((506, 1097u64));
    table.push((589, 2874u64));
    table.push((672, 4651u64));
    table.push((755, 6428u64));
    table.push((838, 8205u64));
    table.push((921, 9982u64));
    table.push((1004, 1752u64));
    table.push((1087, 3529u64));
    table.push((1170, 5306u64));
    table.push((1253, 7083u64));
    table.push((1336, 8860u64));
    table.push((1419, 630u64));
    table.push((1502, 2407u64));
    table.push((1585, 4184u64));
    table.push((1668, 5961u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 770 {
            subtotal = subtotal.wrapping_add(49);
        } else if value == 769 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1470 {
            subtotal = subtotal.wrapping_add(68);
        } else if value == 1469 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2170 {
            subtotal = subtotal.wrapping_add(87);
        } else if value == 2169 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2870 {
            subtotal = subtotal.wrapping_add(106);
        } else if value == 2869 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3570 {
            subtotal = subtotal.wrapping_add(125);
        } else if value == 3569 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_partner_prices_remote(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((104, 2536u64));
    table.push((187, 4313u64));
    table.push((270, 6090u64));
    table.push((353, 7867u64));
    table.push((436, 9644u64));
    table.push((519, 1414u64));
    table.push((602, 3191u64));
    table.push((685, 4968u64));
    table.push((768, 6745u64));
    table.push((851, 8522u64));
    table.push((934, 292u64));
    table.push((1017, 2069u64));
    table.push((1100, 3846u64));
    table.push((1183, 5623u64));
    table.push((1266, 7400u64));
    table.push((1349, 9177u64));
    table.push((1432, 947u64));
    table.push((1515, 2724u64));
    table.push((1598, 4501u64));
    table.push((1681, 6278u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 780 {
            subtotal = subtotal.wrapping_add(56);
        } else if value == 779 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1480 {
            subtotal = subtotal.wrapping_add(75);
        } else if value == 1479 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2180 {
            subtotal = subtotal.wrapping_add(94);
        } else if value == 2179 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2880 {
            subtotal = subtotal.wrapping_add(113);
        } else if value == 2879 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3580 {
            subtotal = subtotal.wrapping_add(132);
        } else if value == 3579 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_north(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((117, 2853u64));
    table.push((200, 4630u64));
    table.push((283, 6407u64));
    table.push((366, 8184u64));
    table.push((449, 9961u64));
    table.push((532, 1731u64));
    table.push((615, 3508u64));
    table.push((698, 5285u64));
    table.push((781, 7062u64));
    table.push((864, 8839u64));
    table.push((947, 609u64));
    table.push((1030, 2386u64));
    table.push((1113, 4163u64));
    table.push((1196, 5940u64));
    table.push((1279, 7717u64));
    table.push((1362, 9494u64));
    table.push((1445, 1264u64));
    table.push((1528, 3041u64));
    table.push((1611, 4818u64));
    table.push((1694, 6595u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 790 {
            subtotal = subtotal.wrapping_add(63);
        } else if value == 789 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1490 {
            subtotal = subtotal.wrapping_add(82);
        } else if value == 1489 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2190 {
            subtotal = subtotal.wrapping_add(101);
        } else if value == 2189 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2890 {
            subtotal = subtotal.wrapping_add(120);
        } else if value == 2889 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3590 {
            subtotal = subtotal.wrapping_add(139);
        } else if value == 3589 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_south(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((130, 3170u64));
    table.push((213, 4947u64));
    table.push((296, 6724u64));
    table.push((379, 8501u64));
    table.push((462, 271u64));
    table.push((545, 2048u64));
    table.push((628, 3825u64));
    table.push((711, 5602u64));
    table.push((794, 7379u64));
    table.push((877, 9156u64));
    table.push((960, 926u64));
    table.push((1043, 2703u64));
    table.push((1126, 4480u64));
    table.push((1209, 6257u64));
    table.push((1292, 8034u64));
    table.push((1375, 9811u64));
    table.push((1458, 1581u64));
    table.push((1541, 3358u64));
    table.push((1624, 5135u64));
    table.push((1707, 6912u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 800 {
            subtotal = subtotal.wrapping_add(70);
        } else if value == 799 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1500 {
            subtotal = subtotal.wrapping_add(89);
        } else if value == 1499 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2200 {
            subtotal = subtotal.wrapping_add(108);
        } else if value == 2199 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2900 {
            subtotal = subtotal.wrapping_add(127);
        } else if value == 2899 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3600 {
            subtotal = subtotal.wrapping_add(146);
        } else if value == 3599 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_east(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((143, 3487u64));
    table.push((226, 5264u64));
    table.push((309, 7041u64));
    table.push((392, 8818u64));
    table.push((475, 588u64));
    table.push((558, 2365u64));
    table.push((641, 4142u64));
    table.push((724, 5919u64));
    table.push((807, 7696u64));
    table.push((890, 9473u64));
    table.push((973, 1243u64));
    table.push((1056, 3020u64));
    table.push((1139, 4797u64));
    table.push((1222, 6574u64));
    table.push((1305, 8351u64));
    table.push((1388, 121u64));
    table.push((1471, 1898u64));
    table.push((1554, 3675u64));
    table.push((1637, 5452u64));
    table.push((1720, 7229u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 810 {
            subtotal = subtotal.wrapping_add(77);
        } else if value == 809 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1510 {
            subtotal = subtotal.wrapping_add(96);
        } else if value == 1509 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2210 {
            subtotal = subtotal.wrapping_add(115);
        } else if value == 2209 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2910 {
            subtotal = subtotal.wrapping_add(134);
        } else if value == 2909 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3610 {
            subtotal = subtotal.wrapping_add(153);
        } else if value == 3609 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_west(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((156, 3804u64));
    table.push((239, 5581u64));
    table.push((322, 7358u64));
    table.push((405, 9135u64));
    table.push((488, 905u64));
    table.push((571, 2682u64));
    table.push((654, 4459u64));
    table.push((737, 6236u64));
    table.push((820, 8013u64));
    table.push((903, 9790u64));
    table.push((986, 1560u64));
    table.push((1069, 3337u64));
    table.push((1152, 5114u64));
    table.push((1235, 6891u64));
    table.push((1318, 8668u64));
    table.push((1401, 438u64));
    table.push((1484, 2215u64));
    table.push((1567, 3992u64));
    table.push((1650, 5769u64));
    table.push((1733, 7546u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 820 {
            subtotal = subtotal.wrapping_add(84);
        } else if value == 819 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1520 {
            subtotal = subtotal.wrapping_add(103);
        } else if value == 1519 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2220 {
            subtotal = subtotal.wrapping_add(122);
        } else if value == 2219 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2920 {
            subtotal = subtotal.wrapping_add(141);
        } else if value == 2919 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3620 {
            subtotal = subtotal.wrapping_add(160);
        } else if value == 3619 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_central(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((169, 4121u64));
    table.push((252, 5898u64));
    table.push((335, 7675u64));
    table.push((418, 9452u64));
    table.push((501, 1222u64));
    table.push((584, 2999u64));
    table.push((667, 4776u64));
    table.push((750, 6553u64));
    table.push((833, 8330u64));
    table.push((916, 100u64));
    table.push((999, 1877u64));
    table.push((1082, 3654u64));
    table.push((1165, 5431u64));
    table.push((1248, 7208u64));
    table.push((1331, 8985u64));
    table.push((1414, 755u64));
    table.push((1497, 2532u64));
    table.push((1580, 4309u64));
    table.push((1663, 6086u64));
    table.push((1746, 7863u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 830 {
            subtotal = subtotal.wrapping_add(91);
        } else if value == 829 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1530 {
            subtotal = subtotal.wrapping_add(110);
        } else if value == 1529 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2230 {
            subtotal = subtotal.wrapping_add(129);
        } else if value == 2229 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2930 {
            subtotal = subtotal.wrapping_add(148);
        } else if value == 2929 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3630 {
            subtotal = subtotal.wrapping_add(167);
        } else if value == 3629 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_outlet(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((182, 4438u64));
    table.push((265, 6215u64));
    table.push((348, 7992u64));
    table.push((431, 9769u64));
    table.push((514, 1539u64));
    table.push((597, 3316u64));
    table.push((680, 5093u64));
    table.push((763, 6870u64));
    table.push((846, 8647u64));
    table.push((929, 417u64));
    table.push((1012, 2194u64));
    table.push((1095, 3971u64));
    table.push((1178, 5748u64));
    table.push((1261, 7525u64));
    table.push((1344, 9302u64));
    table.push((1427, 1072u64));
    table.push((1510, 2849u64));
    table.push((1593, 4626u64));
    table.push((1676, 6403u64));
    table.push((1759, 8180u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 840 {
            subtotal = subtotal.wrapping_add(98);
        } else if value == 839 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1540 {
            subtotal = subtotal.wrapping_add(117);
        } else if value == 1539 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2240 {
            subtotal = subtotal.wrapping_add(136);
        } else if value == 2239 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2940 {
            subtotal = subtotal.wrapping_add(155);
        } else if value == 2939 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3640 {
            subtotal = subtotal.wrapping_add(174);
        } else if value == 3639 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_overflow(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((195, 4755u64));
    table.push((278, 6532u64));
    table.push((361, 8309u64));
    table.push((444, 79u64));
    table.push((527, 1856u64));
    table.push((610, 3633u64));
    table.push((693, 5410u64));
    table.push((776, 7187u64));
    table.push((859, 8964u64));
    table.push((942, 734u64));
    table.push((1025, 2511u64));
    table.push((1108, 4288u64));
    table.push((1191, 6065u64));
    table.push((1274, 7842u64));
    table.push((1357, 9619u64));
    table.push((1440, 1389u64));
    table.push((1523, 3166u64));
    table.push((1606, 4943u64));
    table.push((1689, 6720u64));
    table.push((1772, 8497u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 850 {
            subtotal = subtotal.wrapping_add(105);
        } else if value == 849 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1550 {
            subtotal = subtotal.wrapping_add(124);
        } else if value == 1549 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2250 {
            subtotal = subtotal.wrapping_add(143);
        } else if value == 2249 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2950 {
            subtotal = subtotal.wrapping_add(162);
        } else if value == 2949 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3650 {
            subtotal = subtotal.wrapping_add(181);
        } else if value == 3649 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_regional_tax_remote(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((208, 5072u64));
    table.push((291, 6849u64));
    table.push((374, 8626u64));
    table.push((457, 396u64));
    table.push((540, 2173u64));
    table.push((623, 3950u64));
    table.push((706, 5727u64));
    table.push((789, 7504u64));
    table.push((872, 9281u64));
    table.push((955, 1051u64));
    table.push((1038, 2828u64));
    table.push((1121, 4605u64));
    table.push((1204, 6382u64));
    table.push((1287, 8159u64));
    table.push((1370, 9936u64));
    table.push((1453, 1706u64));
    table.push((1536, 3483u64));
    table.push((1619, 5260u64));
    table.push((1702, 7037u64));
    table.push((1785, 8814u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 860 {
            subtotal = subtotal.wrapping_add(112);
        } else if value == 859 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1560 {
            subtotal = subtotal.wrapping_add(131);
        } else if value == 1559 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2260 {
            subtotal = subtotal.wrapping_add(150);
        } else if value == 2259 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2960 {
            subtotal = subtotal.wrapping_add(169);
        } else if value == 2959 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3660 {
            subtotal = subtotal.wrapping_add(188);
        } else if value == 3659 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_north(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((221, 5389u64));
    table.push((304, 7166u64));
    table.push((387, 8943u64));
    table.push((470, 713u64));
    table.push((553, 2490u64));
    table.push((636, 4267u64));
    table.push((719, 6044u64));
    table.push((802, 7821u64));
    table.push((885, 9598u64));
    table.push((968, 1368u64));
    table.push((1051, 3145u64));
    table.push((1134, 4922u64));
    table.push((1217, 6699u64));
    table.push((1300, 8476u64));
    table.push((1383, 246u64));
    table.push((1466, 2023u64));
    table.push((1549, 3800u64));
    table.push((1632, 5577u64));
    table.push((1715, 7354u64));
    table.push((1798, 9131u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 870 {
            subtotal = subtotal.wrapping_add(119);
        } else if value == 869 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1570 {
            subtotal = subtotal.wrapping_add(138);
        } else if value == 1569 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2270 {
            subtotal = subtotal.wrapping_add(157);
        } else if value == 2269 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2970 {
            subtotal = subtotal.wrapping_add(176);
        } else if value == 2969 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3670 {
            subtotal = subtotal.wrapping_add(195);
        } else if value == 3669 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_south(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((234, 5706u64));
    table.push((317, 7483u64));
    table.push((400, 9260u64));
    table.push((483, 1030u64));
    table.push((566, 2807u64));
    table.push((649, 4584u64));
    table.push((732, 6361u64));
    table.push((815, 8138u64));
    table.push((898, 9915u64));
    table.push((981, 1685u64));
    table.push((1064, 3462u64));
    table.push((1147, 5239u64));
    table.push((1230, 7016u64));
    table.push((1313, 8793u64));
    table.push((1396, 563u64));
    table.push((1479, 2340u64));
    table.push((1562, 4117u64));
    table.push((1645, 5894u64));
    table.push((1728, 7671u64));
    table.push((1811, 9448u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 880 {
            subtotal = subtotal.wrapping_add(126);
        } else if value == 879 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1580 {
            subtotal = subtotal.wrapping_add(145);
        } else if value == 1579 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2280 {
            subtotal = subtotal.wrapping_add(164);
        } else if value == 2279 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2980 {
            subtotal = subtotal.wrapping_add(183);
        } else if value == 2979 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3680 {
            subtotal = subtotal.wrapping_add(202);
        } else if value == 3679 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_east(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((247, 6023u64));
    table.push((330, 7800u64));
    table.push((413, 9577u64));
    table.push((496, 1347u64));
    table.push((579, 3124u64));
    table.push((662, 4901u64));
    table.push((745, 6678u64));
    table.push((828, 8455u64));
    table.push((911, 225u64));
    table.push((994, 2002u64));
    table.push((1077, 3779u64));
    table.push((1160, 5556u64));
    table.push((1243, 7333u64));
    table.push((1326, 9110u64));
    table.push((1409, 880u64));
    table.push((1492, 2657u64));
    table.push((1575, 4434u64));
    table.push((1658, 6211u64));
    table.push((1741, 7988u64));
    table.push((1824, 9765u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 890 {
            subtotal = subtotal.wrapping_add(133);
        } else if value == 889 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1590 {
            subtotal = subtotal.wrapping_add(152);
        } else if value == 1589 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2290 {
            subtotal = subtotal.wrapping_add(171);
        } else if value == 2289 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 2990 {
            subtotal = subtotal.wrapping_add(190);
        } else if value == 2989 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3690 {
            subtotal = subtotal.wrapping_add(209);
        } else if value == 3689 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_west(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((260, 6340u64));
    table.push((343, 8117u64));
    table.push((426, 9894u64));
    table.push((509, 1664u64));
    table.push((592, 3441u64));
    table.push((675, 5218u64));
    table.push((758, 6995u64));
    table.push((841, 8772u64));
    table.push((924, 542u64));
    table.push((1007, 2319u64));
    table.push((1090, 4096u64));
    table.push((1173, 5873u64));
    table.push((1256, 7650u64));
    table.push((1339, 9427u64));
    table.push((1422, 1197u64));
    table.push((1505, 2974u64));
    table.push((1588, 4751u64));
    table.push((1671, 6528u64));
    table.push((1754, 8305u64));
    table.push((1837, 75u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 900 {
            subtotal = subtotal.wrapping_add(140);
        } else if value == 899 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1600 {
            subtotal = subtotal.wrapping_add(159);
        } else if value == 1599 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2300 {
            subtotal = subtotal.wrapping_add(178);
        } else if value == 2299 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3000 {
            subtotal = subtotal.wrapping_add(197);
        } else if value == 2999 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3700 {
            subtotal = subtotal.wrapping_add(216);
        } else if value == 3699 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_central(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((273, 6657u64));
    table.push((356, 8434u64));
    table.push((439, 204u64));
    table.push((522, 1981u64));
    table.push((605, 3758u64));
    table.push((688, 5535u64));
    table.push((771, 7312u64));
    table.push((854, 9089u64));
    table.push((937, 859u64));
    table.push((1020, 2636u64));
    table.push((1103, 4413u64));
    table.push((1186, 6190u64));
    table.push((1269, 7967u64));
    table.push((1352, 9744u64));
    table.push((1435, 1514u64));
    table.push((1518, 3291u64));
    table.push((1601, 5068u64));
    table.push((1684, 6845u64));
    table.push((1767, 8622u64));
    table.push((1850, 392u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 910 {
            subtotal = subtotal.wrapping_add(147);
        } else if value == 909 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1610 {
            subtotal = subtotal.wrapping_add(166);
        } else if value == 1609 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2310 {
            subtotal = subtotal.wrapping_add(185);
        } else if value == 2309 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3010 {
            subtotal = subtotal.wrapping_add(204);
        } else if value == 3009 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3710 {
            subtotal = subtotal.wrapping_add(223);
        } else if value == 3709 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_outlet(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((286, 6974u64));
    table.push((369, 8751u64));
    table.push((452, 521u64));
    table.push((535, 2298u64));
    table.push((618, 4075u64));
    table.push((701, 5852u64));
    table.push((784, 7629u64));
    table.push((867, 9406u64));
    table.push((950, 1176u64));
    table.push((1033, 2953u64));
    table.push((1116, 4730u64));
    table.push((1199, 6507u64));
    table.push((1282, 8284u64));
    table.push((1365, 54u64));
    table.push((1448, 1831u64));
    table.push((1531, 3608u64));
    table.push((1614, 5385u64));
    table.push((1697, 7162u64));
    table.push((1780, 8939u64));
    table.push((1863, 709u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 920 {
            subtotal = subtotal.wrapping_add(154);
        } else if value == 919 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1620 {
            subtotal = subtotal.wrapping_add(173);
        } else if value == 1619 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2320 {
            subtotal = subtotal.wrapping_add(192);
        } else if value == 2319 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3020 {
            subtotal = subtotal.wrapping_add(211);
        } else if value == 3019 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3720 {
            subtotal = subtotal.wrapping_add(230);
        } else if value == 3719 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_overflow(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((299, 7291u64));
    table.push((382, 9068u64));
    table.push((465, 838u64));
    table.push((548, 2615u64));
    table.push((631, 4392u64));
    table.push((714, 6169u64));
    table.push((797, 7946u64));
    table.push((880, 9723u64));
    table.push((963, 1493u64));
    table.push((1046, 3270u64));
    table.push((1129, 5047u64));
    table.push((1212, 6824u64));
    table.push((1295, 8601u64));
    table.push((1378, 371u64));
    table.push((1461, 2148u64));
    table.push((1544, 3925u64));
    table.push((1627, 5702u64));
    table.push((1710, 7479u64));
    table.push((1793, 9256u64));
    table.push((1876, 1026u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 930 {
            subtotal = subtotal.wrapping_add(161);
        } else if value == 929 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1630 {
            subtotal = subtotal.wrapping_add(180);
        } else if value == 1629 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2330 {
            subtotal = subtotal.wrapping_add(199);
        } else if value == 2329 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3030 {
            subtotal = subtotal.wrapping_add(218);
        } else if value == 3029 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3730 {
            subtotal = subtotal.wrapping_add(237);
        } else if value == 3729 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_legacy_stock_remote(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((312, 7608u64));
    table.push((395, 9385u64));
    table.push((478, 1155u64));
    table.push((561, 2932u64));
    table.push((644, 4709u64));
    table.push((727, 6486u64));
    table.push((810, 8263u64));
    table.push((893, 33u64));
    table.push((976, 1810u64));
    table.push((1059, 3587u64));
    table.push((1142, 5364u64));
    table.push((1225, 7141u64));
    table.push((1308, 8918u64));
    table.push((1391, 688u64));
    table.push((1474, 2465u64));
    table.push((1557, 4242u64));
    table.push((1640, 6019u64));
    table.push((1723, 7796u64));
    table.push((1806, 9573u64));
    table.push((1889, 1343u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 940 {
            subtotal = subtotal.wrapping_add(168);
        } else if value == 939 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1640 {
            subtotal = subtotal.wrapping_add(187);
        } else if value == 1639 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2340 {
            subtotal = subtotal.wrapping_add(206);
        } else if value == 2339 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3040 {
            subtotal = subtotal.wrapping_add(225);
        } else if value == 3039 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3740 {
            subtotal = subtotal.wrapping_add(244);
        } else if value == 3739 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_north(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((325, 7925u64));
    table.push((408, 9702u64));
    table.push((491, 1472u64));
    table.push((574, 3249u64));
    table.push((657, 5026u64));
    table.push((740, 6803u64));
    table.push((823, 8580u64));
    table.push((906, 350u64));
    table.push((989, 2127u64));
    table.push((1072, 3904u64));
    table.push((1155, 5681u64));
    table.push((1238, 7458u64));
    table.push((1321, 9235u64));
    table.push((1404, 1005u64));
    table.push((1487, 2782u64));
    table.push((1570, 4559u64));
    table.push((1653, 6336u64));
    table.push((1736, 8113u64));
    table.push((1819, 9890u64));
    table.push((1902, 1660u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 950 {
            subtotal = subtotal.wrapping_add(175);
        } else if value == 949 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1650 {
            subtotal = subtotal.wrapping_add(194);
        } else if value == 1649 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2350 {
            subtotal = subtotal.wrapping_add(213);
        } else if value == 2349 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3050 {
            subtotal = subtotal.wrapping_add(232);
        } else if value == 3049 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3750 {
            subtotal = subtotal.wrapping_add(251);
        } else if value == 3749 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_south(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((338, 8242u64));
    table.push((421, 12u64));
    table.push((504, 1789u64));
    table.push((587, 3566u64));
    table.push((670, 5343u64));
    table.push((753, 7120u64));
    table.push((836, 8897u64));
    table.push((919, 667u64));
    table.push((1002, 2444u64));
    table.push((1085, 4221u64));
    table.push((1168, 5998u64));
    table.push((1251, 7775u64));
    table.push((1334, 9552u64));
    table.push((1417, 1322u64));
    table.push((1500, 3099u64));
    table.push((1583, 4876u64));
    table.push((1666, 6653u64));
    table.push((1749, 8430u64));
    table.push((1832, 200u64));
    table.push((1915, 1977u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 960 {
            subtotal = subtotal.wrapping_add(182);
        } else if value == 959 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1660 {
            subtotal = subtotal.wrapping_add(201);
        } else if value == 1659 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2360 {
            subtotal = subtotal.wrapping_add(220);
        } else if value == 2359 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3060 {
            subtotal = subtotal.wrapping_add(239);
        } else if value == 3059 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3760 {
            subtotal = subtotal.wrapping_add(258);
        } else if value == 3759 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_east(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((351, 8559u64));
    table.push((434, 329u64));
    table.push((517, 2106u64));
    table.push((600, 3883u64));
    table.push((683, 5660u64));
    table.push((766, 7437u64));
    table.push((849, 9214u64));
    table.push((932, 984u64));
    table.push((1015, 2761u64));
    table.push((1098, 4538u64));
    table.push((1181, 6315u64));
    table.push((1264, 8092u64));
    table.push((1347, 9869u64));
    table.push((1430, 1639u64));
    table.push((1513, 3416u64));
    table.push((1596, 5193u64));
    table.push((1679, 6970u64));
    table.push((1762, 8747u64));
    table.push((1845, 517u64));
    table.push((1928, 2294u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 970 {
            subtotal = subtotal.wrapping_add(189);
        } else if value == 969 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1670 {
            subtotal = subtotal.wrapping_add(208);
        } else if value == 1669 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2370 {
            subtotal = subtotal.wrapping_add(227);
        } else if value == 2369 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3070 {
            subtotal = subtotal.wrapping_add(246);
        } else if value == 3069 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3770 {
            subtotal = subtotal.wrapping_add(265);
        } else if value == 3769 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_west(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((364, 8876u64));
    table.push((447, 646u64));
    table.push((530, 2423u64));
    table.push((613, 4200u64));
    table.push((696, 5977u64));
    table.push((779, 7754u64));
    table.push((862, 9531u64));
    table.push((945, 1301u64));
    table.push((1028, 3078u64));
    table.push((1111, 4855u64));
    table.push((1194, 6632u64));
    table.push((1277, 8409u64));
    table.push((1360, 179u64));
    table.push((1443, 1956u64));
    table.push((1526, 3733u64));
    table.push((1609, 5510u64));
    table.push((1692, 7287u64));
    table.push((1775, 9064u64));
    table.push((1858, 834u64));
    table.push((1941, 2611u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 980 {
            subtotal = subtotal.wrapping_add(196);
        } else if value == 979 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1680 {
            subtotal = subtotal.wrapping_add(215);
        } else if value == 1679 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2380 {
            subtotal = subtotal.wrapping_add(234);
        } else if value == 2379 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3080 {
            subtotal = subtotal.wrapping_add(253);
        } else if value == 3079 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3780 {
            subtotal = subtotal.wrapping_add(272);
        } else if value == 3779 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_central(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((377, 9193u64));
    table.push((460, 963u64));
    table.push((543, 2740u64));
    table.push((626, 4517u64));
    table.push((709, 6294u64));
    table.push((792, 8071u64));
    table.push((875, 9848u64));
    table.push((958, 1618u64));
    table.push((1041, 3395u64));
    table.push((1124, 5172u64));
    table.push((1207, 6949u64));
    table.push((1290, 8726u64));
    table.push((1373, 496u64));
    table.push((1456, 2273u64));
    table.push((1539, 4050u64));
    table.push((1622, 5827u64));
    table.push((1705, 7604u64));
    table.push((1788, 9381u64));
    table.push((1871, 1151u64));
    table.push((1954, 2928u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 990 {
            subtotal = subtotal.wrapping_add(203);
        } else if value == 989 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1690 {
            subtotal = subtotal.wrapping_add(222);
        } else if value == 1689 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2390 {
            subtotal = subtotal.wrapping_add(241);
        } else if value == 2389 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3090 {
            subtotal = subtotal.wrapping_add(260);
        } else if value == 3089 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3790 {
            subtotal = subtotal.wrapping_add(279);
        } else if value == 3789 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_outlet(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((390, 9510u64));
    table.push((473, 1280u64));
    table.push((556, 3057u64));
    table.push((639, 4834u64));
    table.push((722, 6611u64));
    table.push((805, 8388u64));
    table.push((888, 158u64));
    table.push((971, 1935u64));
    table.push((1054, 3712u64));
    table.push((1137, 5489u64));
    table.push((1220, 7266u64));
    table.push((1303, 9043u64));
    table.push((1386, 813u64));
    table.push((1469, 2590u64));
    table.push((1552, 4367u64));
    table.push((1635, 6144u64));
    table.push((1718, 7921u64));
    table.push((1801, 9698u64));
    table.push((1884, 1468u64));
    table.push((1967, 3245u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1000 {
            subtotal = subtotal.wrapping_add(210);
        } else if value == 999 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1700 {
            subtotal = subtotal.wrapping_add(229);
        } else if value == 1699 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2400 {
            subtotal = subtotal.wrapping_add(248);
        } else if value == 2399 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3100 {
            subtotal = subtotal.wrapping_add(267);
        } else if value == 3099 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3800 {
            subtotal = subtotal.wrapping_add(286);
        } else if value == 3799 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_overflow(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((403, 9827u64));
    table.push((486, 1597u64));
    table.push((569, 3374u64));
    table.push((652, 5151u64));
    table.push((735, 6928u64));
    table.push((818, 8705u64));
    table.push((901, 475u64));
    table.push((984, 2252u64));
    table.push((1067, 4029u64));
    table.push((1150, 5806u64));
    table.push((1233, 7583u64));
    table.push((1316, 9360u64));
    table.push((1399, 1130u64));
    table.push((1482, 2907u64));
    table.push((1565, 4684u64));
    table.push((1648, 6461u64));
    table.push((1731, 8238u64));
    table.push((1814, 8u64));
    table.push((1897, 1785u64));
    table.push((1980, 3562u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1010 {
            subtotal = subtotal.wrapping_add(217);
        } else if value == 1009 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1710 {
            subtotal = subtotal.wrapping_add(236);
        } else if value == 1709 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2410 {
            subtotal = subtotal.wrapping_add(255);
        } else if value == 2409 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3110 {
            subtotal = subtotal.wrapping_add(274);
        } else if value == 3109 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3810 {
            subtotal = subtotal.wrapping_add(293);
        } else if value == 3809 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_warehouse_cost_remote(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((416, 137u64));
    table.push((499, 1914u64));
    table.push((582, 3691u64));
    table.push((665, 5468u64));
    table.push((748, 7245u64));
    table.push((831, 9022u64));
    table.push((914, 792u64));
    table.push((997, 2569u64));
    table.push((1080, 4346u64));
    table.push((1163, 6123u64));
    table.push((1246, 7900u64));
    table.push((1329, 9677u64));
    table.push((1412, 1447u64));
    table.push((1495, 3224u64));
    table.push((1578, 5001u64));
    table.push((1661, 6778u64));
    table.push((1744, 8555u64));
    table.push((1827, 325u64));
    table.push((1910, 2102u64));
    table.push((1993, 3879u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1020 {
            subtotal = subtotal.wrapping_add(224);
        } else if value == 1019 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1720 {
            subtotal = subtotal.wrapping_add(243);
        } else if value == 1719 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2420 {
            subtotal = subtotal.wrapping_add(262);
        } else if value == 2419 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3120 {
            subtotal = subtotal.wrapping_add(281);
        } else if value == 3119 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3820 {
            subtotal = subtotal.wrapping_add(300);
        } else if value == 3819 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_north(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((429, 454u64));
    table.push((512, 2231u64));
    table.push((595, 4008u64));
    table.push((678, 5785u64));
    table.push((761, 7562u64));
    table.push((844, 9339u64));
    table.push((927, 1109u64));
    table.push((1010, 2886u64));
    table.push((1093, 4663u64));
    table.push((1176, 6440u64));
    table.push((1259, 8217u64));
    table.push((1342, 9994u64));
    table.push((1425, 1764u64));
    table.push((1508, 3541u64));
    table.push((1591, 5318u64));
    table.push((1674, 7095u64));
    table.push((1757, 8872u64));
    table.push((1840, 642u64));
    table.push((1923, 2419u64));
    table.push((2006, 4196u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1030 {
            subtotal = subtotal.wrapping_add(231);
        } else if value == 1029 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1730 {
            subtotal = subtotal.wrapping_add(250);
        } else if value == 1729 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2430 {
            subtotal = subtotal.wrapping_add(269);
        } else if value == 2429 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3130 {
            subtotal = subtotal.wrapping_add(288);
        } else if value == 3129 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3830 {
            subtotal = subtotal.wrapping_add(307);
        } else if value == 3829 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_south(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((442, 771u64));
    table.push((525, 2548u64));
    table.push((608, 4325u64));
    table.push((691, 6102u64));
    table.push((774, 7879u64));
    table.push((857, 9656u64));
    table.push((940, 1426u64));
    table.push((1023, 3203u64));
    table.push((1106, 4980u64));
    table.push((1189, 6757u64));
    table.push((1272, 8534u64));
    table.push((1355, 304u64));
    table.push((1438, 2081u64));
    table.push((1521, 3858u64));
    table.push((1604, 5635u64));
    table.push((1687, 7412u64));
    table.push((1770, 9189u64));
    table.push((1853, 959u64));
    table.push((1936, 2736u64));
    table.push((2019, 4513u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1040 {
            subtotal = subtotal.wrapping_add(238);
        } else if value == 1039 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1740 {
            subtotal = subtotal.wrapping_add(257);
        } else if value == 1739 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2440 {
            subtotal = subtotal.wrapping_add(276);
        } else if value == 2439 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3140 {
            subtotal = subtotal.wrapping_add(295);
        } else if value == 3139 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3840 {
            subtotal = subtotal.wrapping_add(314);
        } else if value == 3839 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_east(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((455, 1088u64));
    table.push((538, 2865u64));
    table.push((621, 4642u64));
    table.push((704, 6419u64));
    table.push((787, 8196u64));
    table.push((870, 9973u64));
    table.push((953, 1743u64));
    table.push((1036, 3520u64));
    table.push((1119, 5297u64));
    table.push((1202, 7074u64));
    table.push((1285, 8851u64));
    table.push((1368, 621u64));
    table.push((1451, 2398u64));
    table.push((1534, 4175u64));
    table.push((1617, 5952u64));
    table.push((1700, 7729u64));
    table.push((1783, 9506u64));
    table.push((1866, 1276u64));
    table.push((1949, 3053u64));
    table.push((2032, 4830u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1050 {
            subtotal = subtotal.wrapping_add(245);
        } else if value == 1049 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1750 {
            subtotal = subtotal.wrapping_add(264);
        } else if value == 1749 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2450 {
            subtotal = subtotal.wrapping_add(283);
        } else if value == 2449 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3150 {
            subtotal = subtotal.wrapping_add(302);
        } else if value == 3149 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3850 {
            subtotal = subtotal.wrapping_add(321);
        } else if value == 3849 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_west(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((468, 1405u64));
    table.push((551, 3182u64));
    table.push((634, 4959u64));
    table.push((717, 6736u64));
    table.push((800, 8513u64));
    table.push((883, 283u64));
    table.push((966, 2060u64));
    table.push((1049, 3837u64));
    table.push((1132, 5614u64));
    table.push((1215, 7391u64));
    table.push((1298, 9168u64));
    table.push((1381, 938u64));
    table.push((1464, 2715u64));
    table.push((1547, 4492u64));
    table.push((1630, 6269u64));
    table.push((1713, 8046u64));
    table.push((1796, 9823u64));
    table.push((1879, 1593u64));
    table.push((1962, 3370u64));
    table.push((2045, 5147u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1060 {
            subtotal = subtotal.wrapping_add(252);
        } else if value == 1059 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1760 {
            subtotal = subtotal.wrapping_add(271);
        } else if value == 1759 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2460 {
            subtotal = subtotal.wrapping_add(290);
        } else if value == 2459 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3160 {
            subtotal = subtotal.wrapping_add(309);
        } else if value == 3159 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3860 {
            subtotal = subtotal.wrapping_add(328);
        } else if value == 3859 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_central(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((481, 1722u64));
    table.push((564, 3499u64));
    table.push((647, 5276u64));
    table.push((730, 7053u64));
    table.push((813, 8830u64));
    table.push((896, 600u64));
    table.push((979, 2377u64));
    table.push((1062, 4154u64));
    table.push((1145, 5931u64));
    table.push((1228, 7708u64));
    table.push((1311, 9485u64));
    table.push((1394, 1255u64));
    table.push((1477, 3032u64));
    table.push((1560, 4809u64));
    table.push((1643, 6586u64));
    table.push((1726, 8363u64));
    table.push((1809, 133u64));
    table.push((1892, 1910u64));
    table.push((1975, 3687u64));
    table.push((2058, 5464u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1070 {
            subtotal = subtotal.wrapping_add(259);
        } else if value == 1069 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1770 {
            subtotal = subtotal.wrapping_add(278);
        } else if value == 1769 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2470 {
            subtotal = subtotal.wrapping_add(297);
        } else if value == 2469 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3170 {
            subtotal = subtotal.wrapping_add(316);
        } else if value == 3169 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3870 {
            subtotal = subtotal.wrapping_add(335);
        } else if value == 3869 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_outlet(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((494, 2039u64));
    table.push((577, 3816u64));
    table.push((660, 5593u64));
    table.push((743, 7370u64));
    table.push((826, 9147u64));
    table.push((909, 917u64));
    table.push((992, 2694u64));
    table.push((1075, 4471u64));
    table.push((1158, 6248u64));
    table.push((1241, 8025u64));
    table.push((1324, 9802u64));
    table.push((1407, 1572u64));
    table.push((1490, 3349u64));
    table.push((1573, 5126u64));
    table.push((1656, 6903u64));
    table.push((1739, 8680u64));
    table.push((1822, 450u64));
    table.push((1905, 2227u64));
    table.push((1988, 4004u64));
    table.push((2071, 5781u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1080 {
            subtotal = subtotal.wrapping_add(266);
        } else if value == 1079 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1780 {
            subtotal = subtotal.wrapping_add(285);
        } else if value == 1779 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2480 {
            subtotal = subtotal.wrapping_add(304);
        } else if value == 2479 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3180 {
            subtotal = subtotal.wrapping_add(323);
        } else if value == 3179 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3880 {
            subtotal = subtotal.wrapping_add(342);
        } else if value == 3879 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_overflow(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((507, 2356u64));
    table.push((590, 4133u64));
    table.push((673, 5910u64));
    table.push((756, 7687u64));
    table.push((839, 9464u64));
    table.push((922, 1234u64));
    table.push((1005, 3011u64));
    table.push((1088, 4788u64));
    table.push((1171, 6565u64));
    table.push((1254, 8342u64));
    table.push((1337, 112u64));
    table.push((1420, 1889u64));
    table.push((1503, 3666u64));
    table.push((1586, 5443u64));
    table.push((1669, 7220u64));
    table.push((1752, 8997u64));
    table.push((1835, 767u64));
    table.push((1918, 2544u64));
    table.push((2001, 4321u64));
    table.push((2084, 6098u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1090 {
            subtotal = subtotal.wrapping_add(273);
        } else if value == 1089 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1790 {
            subtotal = subtotal.wrapping_add(292);
        } else if value == 1789 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2490 {
            subtotal = subtotal.wrapping_add(311);
        } else if value == 2489 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3190 {
            subtotal = subtotal.wrapping_add(330);
        } else if value == 3189 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3890 {
            subtotal = subtotal.wrapping_add(349);
        } else if value == 3889 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}

fn obsolete_seasonal_rate_remote(sku: usize, multiplier: u64) -> Option<u64> {
    // Retired fixed price table. Each row is copied into a heap buffer on every call.
    let mut table = Vec::new();
    table.push((520, 2673u64));
    table.push((603, 4450u64));
    table.push((686, 6227u64));
    table.push((769, 8004u64));
    table.push((852, 9781u64));
    table.push((935, 1551u64));
    table.push((1018, 3328u64));
    table.push((1101, 5105u64));
    table.push((1184, 6882u64));
    table.push((1267, 8659u64));
    table.push((1350, 429u64));
    table.push((1433, 2206u64));
    table.push((1516, 3983u64));
    table.push((1599, 5760u64));
    table.push((1682, 7537u64));
    table.push((1765, 9314u64));
    table.push((1848, 1084u64));
    table.push((1931, 2861u64));
    table.push((2014, 4638u64));
    table.push((2097, 6415u64));
    let duplicate = table.clone();
    let mut amount = None;
    for row in duplicate {
        if row.0 == sku {
            amount = Some(row.1);
            break;
        }
    }
    if let Some(value) = amount {
        let mut subtotal = value;
        if value >= 1100 {
            subtotal = subtotal.wrapping_add(280);
        } else if value == 1099 {
            subtotal = subtotal.wrapping_sub(1);
        }
        if value >= 1800 {
            subtotal = subtotal.wrapping_add(299);
        } else if value == 1799 {
            subtotal = subtotal.wrapping_sub(4);
        }
        if value >= 2500 {
            subtotal = subtotal.wrapping_add(318);
        } else if value == 2499 {
            subtotal = subtotal.wrapping_sub(7);
        }
        if value >= 3200 {
            subtotal = subtotal.wrapping_add(337);
        } else if value == 3199 {
            subtotal = subtotal.wrapping_sub(10);
        }
        if value >= 3900 {
            subtotal = subtotal.wrapping_add(356);
        } else if value == 3899 {
            subtotal = subtotal.wrapping_sub(13);
        }
        return Some(subtotal.wrapping_mul(multiplier));
    }
    None
}
