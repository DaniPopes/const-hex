#![allow(clippy::format_collect)]

use const_hex::Buffer;

#[test]
fn buffer_fmt() {
    let mut buffer = Buffer::<256, true>::new();
    buffer.format(&ALL);
    let s = format!("{buffer:?}");
    let pre = "Buffer(\"0x";
    let post = "\")";
    assert_eq!(&s[..pre.len()], pre);
    assert_eq!(&s[s.len() - post.len()..], post);
    assert_lower(&s[pre.len()..s.len() - post.len()]);
}

#[test]
fn buffer_prefix() {
    let mut buffer = Buffer::<256, true>::new();
    let s = buffer.format(&ALL);
    assert_eq!(&s[..2], "0x");
    assert_lower(&s[2..]);
}

#[test]
fn buffer_array_lower() {
    let mut buffer = Buffer::<256>::new();
    let s = buffer.format(&ALL);
    assert_lower(s);
}

#[test]
fn buffer_array_upper() {
    let mut buffer = Buffer::<256>::new();
    let s = buffer.format_upper(&ALL);
    assert_upper(s);
}

#[test]
fn buffer_slice_lower() {
    let mut buffer = Buffer::<256>::new();
    let s = buffer.format_slice(ALL);
    assert_lower(s);
}

#[test]
fn buffer_slice_upper() {
    let mut buffer = Buffer::<256>::new();
    let s = buffer.format_slice_upper(ALL);
    assert_upper(s);
}

#[test]
fn buffer_const_lower() {
    const BUFFER: Buffer<256> = Buffer::new().const_format(&ALL);
    assert_lower(BUFFER.as_str());
}

#[test]
fn buffer_const_upper() {
    const BUFFER: Buffer<256> = Buffer::new().const_format_upper(&ALL);
    assert_upper(BUFFER.as_str());
}

#[test]
#[cfg(feature = "alloc")]
fn encode_lower() {
    let encoded = const_hex::encode(ALL);
    assert_lower(&encoded);
}

#[test]
#[cfg(feature = "alloc")]
fn encode_upper() {
    let encoded = const_hex::encode_upper(ALL);
    assert_upper(&encoded);
}

#[test]
#[cfg(feature = "alloc")]
fn encode_lower_prefixed() {
    let encoded = const_hex::encode_prefixed(ALL);
    assert_eq!(&encoded[0..2], "0x");
    assert_lower(&encoded[2..]);
}

#[test]
#[cfg(feature = "alloc")]
fn encode_upper_prefixed() {
    let encoded = const_hex::encode_upper_prefixed(ALL);
    assert_eq!(&encoded[0..2], "0x");
    assert_upper(&encoded[2..]);
}

#[test]
#[cfg(feature = "alloc")]
fn decode_lower() {
    let decoded = const_hex::decode(ALL_LOWER).unwrap();
    assert_eq!(decoded, ALL);
    let decoded = const_hex::decode_to_array(ALL_LOWER).unwrap();
    assert_eq!(decoded, ALL);
}

#[test]
#[cfg(feature = "alloc")]
fn decode_upper() {
    let decoded = const_hex::decode(ALL_UPPER).unwrap();
    assert_eq!(decoded, ALL);
    let decoded = const_hex::decode_to_array(ALL_UPPER).unwrap();
    assert_eq!(decoded, ALL);
}

#[test]
#[cfg(feature = "alloc")]
fn roundtrips() {
    test_roundtrip("1234");
    test_roundtrip("00000000000011");
    test_roundtrip("0000000000000022");
    test_roundtrip("000000000000000033");
    test_roundtrip("00000000000000003344");
    test_roundtrip("05161049138038061049183398181016");
}

#[test]
#[cfg(feature = "alloc")]
fn roundtrip_long() {
    test_roundtrip(
        "608060405234801561001057600080fd5b506040516104913803806104918339818101604052602081101561003357600080fd5b810190808051604051939291908464010000000082111561005357600080fd5b90830190602082018581111561006857600080fd5b825164010000000081118282018810171561008257600080fd5b82525081516020918201929091019080838360005b838110156100af578181015183820152602001610097565b50505050905090810190601f1680156100dc5780820380516001836020036101000a031916815260200191505b50604052505081516100f6915060009060208401906100fd565b505061019e565b828054600181600116156101000203166002900490600052602060002090601f0160209004810192826101335760008555610179565b82601f1061014c57805160ff1916838001178555610179565b82800160010185558215610179579182015b8281111561017957825182559160200191906001019061015e565b50610185929150610189565b5090565b5b80821115610185576000815560010161018a565b6102e4806101ad6000396000f3fe608060405234801561001057600080fd5b50600436106100365760003560e01c8063a41368621461003b578063cfae3217146100e3575b600080fd5b6100e16004803603602081101561005157600080fd5b81019060208101813564010000000081111561006c57600080fd5b82018360208201111561007e57600080fd5b803590602001918460018302840111640100000000831117156100a057600080fd5b91908080601f016020809104026020016040519081016040528093929190818152602001838380828437600092019190915250929550610160945050505050565b005b6100eb610177565b6040805160208082528351818301528351919283929083019185019080838360005b8381101561012557818101518382015260200161010d565b50505050905090810190601f1680156101525780820380516001836020036101000a031916815260200191505b509250505060405180910390f35b805161017390600090602084019061020d565b5050565b60008054604080516020601f60026000196101006001881615020190951694909404938401819004810282018101909252828152606093909290918301828280156102035780601f106101d857610100808354040283529160200191610203565b820191906000526020600020905b8154815290600101906020018083116101e657829003601f168201915b5050505050905090565b828054600181600116156101000203166002900490600052602060002090601f0160209004810192826102435760008555610289565b82601f1061025c57805160ff1916838001178555610289565b82800160010185558215610289579182015b8281111561028957825182559160200191906001019061026e565b50610295929150610299565b5090565b5b80821115610295576000815560010161029a56fea26469706673582212208b9161dfd195d53618942a72a3b481d61a7b142de919925a0b34f9c986e5707e64736f6c63430007060033",
    );
}

#[cfg(feature = "alloc")]
fn test_roundtrip(s: &str) {
    const_hex::check(s).expect(s);
    let decoded = const_hex::decode(s).expect(s);
    assert_eq!(decoded, hex::decode(s).expect(s));
    assert_eq!(const_hex::encode(&decoded), s);
}

#[test]
fn check() {
    assert_eq!(const_hex::check(""), Ok(()));
    assert!(const_hex::check_raw(""));

    assert_eq!(const_hex::check(ALL_LOWER), Ok(()));
    assert_eq!(const_hex::check(ALL_UPPER), Ok(()));
    assert!(const_hex::check_raw(ALL_LOWER));
    assert!(const_hex::check_raw(ALL_UPPER));

    let error_cases = [
        ("ag", 1, 'g'),
        ("0xbz", 3, 'z'),
        ("0x12340000000n", 13, 'n'),
    ];
    for (s, index, c) in error_cases {
        assert_eq!(s[index..].chars().next(), Some(c), "{s:?}");
        assert_eq!(
            const_hex::check(s),
            Err(const_hex::FromHexError::InvalidHexCharacter { c, index })
        );
    }
}

#[test]
#[cfg(all(feature = "serde", feature = "alloc"))]
fn serde() {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct All {
        #[serde(with = "const_hex")]
        x: Vec<u8>,
        #[serde(with = "const_hex::serde::no_prefix")]
        y: Vec<u8>,
    }

    let all = All {
        x: ALL.to_vec(),
        y: ALL.to_vec(),
    };
    let encoded = serde_json::to_string(&all).unwrap();
    assert_eq!(
        encoded,
        format!(r#"{{"x":"0x{ALL_LOWER}","y":"{ALL_LOWER}"}}"#)
    );
    let decoded: All = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.x, ALL);

    // Check lengths of the encoded strings
    let decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        decoded.get("x").unwrap().as_str().unwrap().len(),
        ALL.len() * 2 + 2
    );
    assert_eq!(
        decoded.get("y").unwrap().as_str().unwrap().len(),
        ALL.len() * 2
    );
}

#[test]
#[cfg(feature = "serde")]
fn serde_lengths() {
    #[derive(serde::Serialize)]
    struct Lower<'a>(#[serde(serialize_with = "const_hex::serialize")] &'a [u8]);
    #[derive(serde::Serialize)]
    struct Upper<'a>(#[serde(serialize_with = "const_hex::serialize_upper")] &'a [u8]);
    #[derive(serde::Serialize)]
    struct LowerNoPrefix<'a>(
        #[serde(serialize_with = "const_hex::serde::no_prefix::serialize")] &'a [u8],
    );
    #[derive(serde::Serialize)]
    struct UpperNoPrefix<'a>(
        #[serde(serialize_with = "const_hex::serde::no_prefix::serialize_upper")] &'a [u8],
    );

    // Small-value threshold, SIMD tails, and 1 KiB chunk boundaries,
    // both with and without the two-byte prefix.
    for len in [
        0, 1, 127, 128, 129, 159, 1023, 1024, 1025, 2047, 2048, 2049, 4095, 4096, 4097, 65537,
    ] {
        // Vary the bytes per 1 KiB chunk, so a repeated or misplaced chunk is detected.
        let data = (0..len).map(|i| (i + i / 1024) as u8).collect::<Vec<u8>>();
        let quoted = |s: String| format!("\"{s}\"");
        let lower = hex::encode(&data);
        let upper = lower.to_uppercase();
        assert_eq!(
            serde_json::to_string(&Lower(&data)).unwrap(),
            quoted(format!("0x{lower}")),
            "len={len}"
        );
        assert_eq!(
            serde_json::to_string(&Upper(&data)).unwrap(),
            quoted(format!("0x{upper}")),
            "len={len}"
        );
        assert_eq!(
            serde_json::to_string(&LowerNoPrefix(&data)).unwrap(),
            quoted(lower),
            "len={len}"
        );
        assert_eq!(
            serde_json::to_string(&UpperNoPrefix(&data)).unwrap(),
            quoted(upper),
            "len={len}"
        );
    }
}

const ALL: [u8; 256] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
    0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x3F,
    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x5B, 0x5C, 0x5D, 0x5E, 0x5F,
    0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F,
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x7B, 0x7C, 0x7D, 0x7E, 0x7F,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D, 0x8E, 0x8F,
    0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F,
    0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF,
    0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xBE, 0xBF,
    0xC0, 0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xCB, 0xCC, 0xCD, 0xCE, 0xCF,
    0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xDB, 0xDC, 0xDD, 0xDE, 0xDF,
    0xE0, 0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xEB, 0xEC, 0xED, 0xEE, 0xEF,
    0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0xFA, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF,
];

const ALL_LOWER: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff";

const ALL_UPPER: &str = "000102030405060708090A0B0C0D0E0F101112131415161718191A1B1C1D1E1F202122232425262728292A2B2C2D2E2F303132333435363738393A3B3C3D3E3F404142434445464748494A4B4C4D4E4F505152535455565758595A5B5C5D5E5F606162636465666768696A6B6C6D6E6F707172737475767778797A7B7C7D7E7F808182838485868788898A8B8C8D8E8F909192939495969798999A9B9C9D9E9FA0A1A2A3A4A5A6A7A8A9AAABACADAEAFB0B1B2B3B4B5B6B7B8B9BABBBCBDBEBFC0C1C2C3C4C5C6C7C8C9CACBCCCDCECFD0D1D2D3D4D5D6D7D8D9DADBDCDDDEDFE0E1E2E3E4E5E6E7E8E9EAEBECEDEEEFF0F1F2F3F4F5F6F7F8F9FAFBFCFDFEFF";

#[test]
fn check_simd_boundaries() {
    for size in [
        1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 384,
    ] {
        let valid_lower: String = "a".repeat(size);
        let valid_upper: String = "F".repeat(size);
        let valid_mixed: String = "0aF".chars().cycle().take(size).collect();

        assert!(const_hex::check_raw(&valid_lower), "failed at size {size}");
        assert!(const_hex::check_raw(&valid_upper), "failed at size {size}");
        assert!(const_hex::check_raw(&valid_mixed), "failed at size {size}");

        for pos in [
            0,
            size / 2,
            size.saturating_sub(1),
            31,
            32,
            64,
            96,
            127,
            128,
            224,
        ] {
            if pos < size {
                let mut invalid = valid_lower.clone().into_bytes();
                invalid[pos] = b'g';
                assert!(
                    !const_hex::check_raw(&invalid),
                    "should fail at size {size}, pos {pos}"
                );
            }
        }
    }
}

/// Sequential and pseudo-random inputs around every SIMD tail and chunk boundary.
fn boundary_inputs() -> impl Iterator<Item = Vec<u8>> {
    (0..=65usize)
        .chain([100, 127, 128, 129, 255, 256])
        .flat_map(|size| {
            [
                (0..size).map(|i| i as u8).collect(),
                (0..size)
                    .map(|i| (i as u8).wrapping_mul(37).wrapping_add(11))
                    .collect(),
            ]
        })
}

#[test]
#[cfg(feature = "alloc")]
fn encode_simd_boundaries() {
    for input in boundary_inputs() {
        let size = input.len();
        let encoded = const_hex::encode(&input);
        assert_eq!(encoded.len(), size * 2, "encode failed at size {size}");

        let expected: String = input.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(encoded, expected, "encode mismatch at size {size}");

        let encoded = const_hex::encode_upper(&input);
        let expected: String = input.iter().map(|b| format!("{b:02X}")).collect();
        assert_eq!(encoded, expected, "encode_upper mismatch at size {size}");
    }
}

#[test]
#[cfg(feature = "alloc")]
fn decode_simd_boundaries() {
    // Miri is slow; the extra sizes only reach more of the AVX2 tails.
    let sizes: &[usize] = if cfg!(miri) {
        &[1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129]
    } else {
        &[
            1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 20, 31, 32, 33, 40, 48, 49, 63, 64, 65, 88, 96, 126,
            127, 128, 129, 160,
        ]
    };
    for &size in sizes {
        let bytes: Vec<u8> = (0..size).map(|i| i as u8).collect();
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();

        let decoded = const_hex::decode(&hex).unwrap();
        assert_eq!(decoded, bytes, "decode mismatch at size {size}");

        let mut output = vec![0u8; size];
        const_hex::decode_to_slice(&hex, &mut output).unwrap();
        assert_eq!(output, bytes, "decode_to_slice mismatch at size {size}");

        // Miri is slow, so only test the edges there.
        let positions = if cfg!(miri) {
            vec![0, hex.len() - 1]
        } else {
            (0..hex.len()).collect()
        };
        let mut invalid = hex.into_bytes();
        for pos in positions {
            let byte = invalid[pos];
            invalid[pos] = b'g';
            assert_eq!(
                const_hex::decode_to_slice(&invalid, &mut output),
                Err(const_hex::FromHexError::InvalidHexCharacter { c: 'g', index: pos }),
                "should fail at size {size}, pos {pos}"
            );
            invalid[pos] = byte;
        }
    }
}

#[test]
#[cfg(feature = "alloc")]
fn decode_all_nibbles_simd_boundaries() {
    for size in [1, 7, 8, 16, 17, 32, 33, 64, 65, 129] {
        // 37 reaches every high and low nibble from size 49 up. 17 makes the first 16 bytes
        // 00, 11, .., ff, so it does from size 16 up.
        for multiplier in [37, 17] {
            let bytes: Vec<u8> = (0..size)
                .map(|i| (i as u8).wrapping_mul(multiplier))
                .collect();

            assert_eq!(
                const_hex::decode(hex::encode(&bytes)).unwrap(),
                bytes,
                "lower, size {size}, multiplier {multiplier}"
            );
            assert_eq!(
                const_hex::decode(hex::encode_upper(&bytes)).unwrap(),
                bytes,
                "upper, size {size}, multiplier {multiplier}"
            );
        }
    }
}

#[test]
#[cfg(feature = "alloc")]
fn decode_all_invalid_chars() {
    let sizes: &[usize] = if cfg!(miri) {
        &[1, 17]
    } else {
        &[1, 4, 8, 16, 32, 64, 65]
    };
    for &size in sizes {
        let mut input = vec![b'1'; size * 2];
        for pos in [0, size - 1, size, size * 2 - 1] {
            for c in 0u8..=255 {
                input[pos] = c;
                match const_hex::decode(&input) {
                    Ok(_) => assert!(
                        c.is_ascii_hexdigit(),
                        "size {size} pos {pos} char 0x{c:02x} was accepted"
                    ),
                    Err(error) => assert_eq!(
                        error,
                        const_hex::FromHexError::InvalidHexCharacter {
                            c: c as char,
                            index: pos
                        },
                        "size {size} pos {pos} char 0x{c:02x}"
                    ),
                }
            }
            input[pos] = b'1';
        }
    }
}

#[test]
fn encode_to_slice_simd_boundaries() {
    for input in boundary_inputs() {
        let size = input.len();
        for upper in [false, true] {
            // The guard bytes before and after the output must stay untouched.
            let mut output = vec![0xAA; size * 2 + 32];
            let expected: String = if upper {
                const_hex::encode_to_slice_upper(&input, &mut output[16..16 + size * 2]).unwrap();
                input.iter().map(|b| format!("{b:02X}")).collect()
            } else {
                const_hex::encode_to_slice(&input, &mut output[16..16 + size * 2]).unwrap();
                input.iter().map(|b| format!("{b:02x}")).collect()
            };
            assert_eq!(
                &output[16..16 + size * 2],
                expected.as_bytes(),
                "mismatch at size {size}, upper: {upper}"
            );
            assert!(
                output[..16].iter().all(|&b| b == 0xAA),
                "underrun at size {size}, upper: {upper}"
            );
            assert!(
                output[16 + size * 2..].iter().all(|&b| b == 0xAA),
                "overrun at size {size}, upper: {upper}"
            );
        }
    }
}

/// `Buffer::format`, `format_upper` and `display` match `hex::encode` at every boundary size.
#[test]
fn encode_simd_boundaries_buffer_display() {
    fn buffer<const N: usize>(input: &[u8]) {
        let input: &[u8; N] = input.try_into().unwrap();
        let mut buffer = Buffer::<N, false>::new();
        assert_eq!(&*buffer.format(input), hex::encode(input), "size {N}");
        assert_eq!(
            &*buffer.format_upper(input),
            hex::encode_upper(input),
            "size {N}"
        );

        // The prefix offsets the encoded output by two bytes.
        let mut buffer = Buffer::<N, true>::new();
        assert_eq!(
            &*buffer.format(input),
            format!("0x{}", hex::encode(input)),
            "size {N}, prefixed"
        );
    }

    macro_rules! buffers {
        ($input:expr; $($n:literal)*) => {
            match $input.len() {
                $($n => buffer::<$n>($input),)*
                size => unreachable!("size {size}"),
            }
        };
    }

    for input in boundary_inputs() {
        let size = input.len();
        // Miri is slow; sizes up to 33 still reach the 16- and 32-byte tails.
        if cfg!(miri) && size > 33 {
            continue;
        }
        buffers!(&input; 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 100 127 128 129 255 256);

        assert_eq!(
            format!("{}", const_hex::display(&input)),
            hex::encode(&input),
            "size {size}"
        );
        assert_eq!(
            format!("{:#X}", const_hex::display(&input)),
            format!("0x{}", hex::encode_upper(&input)),
            "size {size}"
        );
    }
}

#[test]
fn check_all_invalid_chars() {
    // Miri is slow; 26 bytes still reaches the 16-byte, 8-byte, and tail paths.
    let lens = if cfg!(miri) {
        vec![1, 26]
    } else {
        (1..=33)
            .chain([40, 63, 64, 65, 126, 127, 128, 129, 160, 161])
            .collect()
    };
    for len in lens {
        let mut input = vec![b'a'; len];
        let mut output = vec![0u8; len / 2];
        for pos in 0..len {
            for c in 0u8..=255 {
                let is_valid = c.is_ascii_hexdigit();
                input[pos] = c;
                let expected = if is_valid { "valid" } else { "invalid" };
                assert_eq!(
                    const_hex::check_raw(&input),
                    is_valid,
                    "char {c} (0x{c:02x}) at {pos} of {len} should be {expected}"
                );
                assert_eq!(
                    const_hex::const_check_raw(&input),
                    is_valid,
                    "const: char {c} (0x{c:02x}) at {pos} of {len} should be {expected}"
                );
                if len % 2 == 0 {
                    let err = const_hex::FromHexError::InvalidHexCharacter {
                        c: c as char,
                        index: pos,
                    };
                    assert_eq!(
                        const_hex::decode_to_slice(&input, &mut output),
                        if is_valid { Ok(()) } else { Err(err) },
                        "decode: char {c} (0x{c:02x}) at {pos} of {len} should be {expected}"
                    );
                }
            }
            input[pos] = b'a';
        }
    }
}

#[test]
#[cfg(feature = "alloc")]
fn roundtrip_simd_boundaries() {
    for size in [
        1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256,
    ] {
        let input: Vec<u8> = (0..=255u8).cycle().take(size).collect();
        let encoded = const_hex::encode(&input);
        let decoded = const_hex::decode(&encoded).unwrap();
        assert_eq!(input, decoded, "roundtrip failed at size {size}");
    }
}

#[test]
fn check_empty_input() {
    assert!(const_hex::check_raw(""));
    assert!(const_hex::check("").is_ok());
}

#[test]
#[cfg(feature = "alloc")]
fn encode_decode_empty() {
    assert_eq!(const_hex::encode([]), "");
    assert_eq!(const_hex::decode("").unwrap(), Vec::<u8>::new());
}

#[test]
fn check_boundary_chars() {
    assert!(!const_hex::check_raw("/"));
    assert!(!const_hex::check_raw(":"));
    assert!(!const_hex::check_raw("@"));
    assert!(!const_hex::check_raw("G"));
    assert!(!const_hex::check_raw("`"));
    assert!(!const_hex::check_raw("g"));

    assert!(const_hex::check_raw("0"));
    assert!(const_hex::check_raw("9"));
    assert!(const_hex::check_raw("A"));
    assert!(const_hex::check_raw("F"));
    assert!(const_hex::check_raw("a"));
    assert!(const_hex::check_raw("f"));
}

#[test]
fn check_high_bytes() {
    for c in 0x80u8..=0xFF {
        let input = [c];
        assert!(
            !const_hex::check_raw(input),
            "byte 0x{c:02x} should be invalid"
        );
    }
}

#[test]
fn check_special_values() {
    assert!(!const_hex::check_raw([0x00]));
    assert!(!const_hex::check_raw(" "));
    assert!(!const_hex::check_raw("\n"));
    assert!(!const_hex::check_raw("\t"));
    assert!(!const_hex::check_raw([0x7F]));
}

#[test]
#[cfg(feature = "alloc")]
fn decode_odd_length_error() {
    assert!(const_hex::decode("a").is_err());
    assert!(const_hex::decode("abc").is_err());
    assert!(const_hex::decode("0x1").is_err());
}

#[test]
#[cfg(feature = "alloc")]
fn encode_all_byte_values() {
    let input: Vec<u8> = (0..=255u8).collect();
    let encoded = const_hex::encode(&input);

    for (i, byte) in input.iter().enumerate() {
        let hex_pair = &encoded[i * 2..i * 2 + 2];
        let expected = format!("{byte:02x}");
        assert_eq!(hex_pair, expected, "byte {byte} at index {i}");
    }
}

#[test]
fn display_propagates_write_errors() {
    use core::fmt::{self, Write};

    /// A sink that fails once `budget` bytes have been written.
    struct Failing {
        budget: usize,
        written: usize,
    }

    impl fmt::Write for Failing {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            if s.len() > self.budget {
                return Err(fmt::Error);
            }
            self.budget -= s.len();
            self.written += s.len();
            Ok(())
        }
    }

    // Sizes below, at, and above the SIMD chunk sizes, so every encode path is
    // covered.
    let all = [0xde_u8; 129];
    for len in [1, 8, 16, 31, 32, 64, 129] {
        let bytes = &all[..len];

        // Fails on the first write.
        let mut sink = Failing {
            budget: 0,
            written: 0,
        };
        assert_eq!(
            write!(sink, "{}", const_hex::display(&bytes)),
            Err(fmt::Error),
            "len {len}: error not propagated"
        );

        // Fails partway through, after the `0x` prefix has been written.
        let mut sink = Failing {
            budget: 2,
            written: 0,
        };
        assert_eq!(
            write!(sink, "{:#x}", const_hex::display(&bytes)),
            Err(fmt::Error),
            "len {len}: error not propagated after prefix"
        );

        // A sink with enough room still succeeds.
        let mut sink = Failing {
            budget: len * 2 + 2,
            written: 0,
        };
        assert_eq!(write!(sink, "{:#X}", const_hex::display(&bytes)), Ok(()));
        assert_eq!(sink.written, len * 2 + 2, "len {len}: short write");
    }
}

#[test]
#[cfg(feature = "alloc")]
fn display_lengths() {
    use core::fmt::{self, Write};

    /// A sink that records each `write_str` and fails at the `fail_at`-th one.
    struct Sink {
        writes: Vec<usize>,
        fail_at: usize,
    }

    impl fmt::Write for Sink {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            self.writes.push(s.len());
            if self.writes.len() >= self.fail_at {
                return Err(fmt::Error);
            }
            Ok(())
        }
    }

    // Inputs around the 1 KiB chunk size, with and without the prefix.
    for len in [
        0_usize, 1, 31, 32, 33, 1023, 1024, 1025, 2047, 2048, 2049, 3073,
    ] {
        // Vary the bytes per chunk, so a repeated or misplaced chunk is detected.
        let data = (0..len)
            .map(|i| (i * 7 + i / 1024) as u8)
            .collect::<Vec<u8>>();
        let lower = hex::encode(&data);
        let upper = lower.to_uppercase();
        let display = const_hex::display(&data);
        assert_eq!(format!("{display}"), lower, "len={len}");
        assert_eq!(format!("{display:x}"), lower, "len={len}");
        assert_eq!(format!("{display:#x}"), format!("0x{lower}"), "len={len}");
        assert_eq!(format!("{display:X}"), upper, "len={len}");
        assert_eq!(format!("{display:#X}"), format!("0x{upper}"), "len={len}");

        // One write per chunk, with the prefix in the first.
        let mut sink = Sink {
            writes: vec![],
            fail_at: usize::MAX,
        };
        write!(sink, "{display:#x}").unwrap();
        assert_eq!(sink.writes.len(), len.div_ceil(1024).max(1), "len={len}");
        assert_eq!(sink.writes.iter().sum::<usize>(), len * 2 + 2, "len={len}");

        // An error in any chunk stops further writes.
        for fail_at in 1..=sink.writes.len() {
            let mut sink = Sink {
                writes: vec![],
                fail_at,
            };
            assert_eq!(write!(sink, "{display:#x}"), Err(fmt::Error), "len={len}");
            assert_eq!(sink.writes.len(), fail_at, "len={len}");
        }
    }
}

#[test]
fn in_place_block_boundaries() {
    for size in [
        0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 255, 256, 257, 1000, 4097,
    ] {
        let input: Vec<u8> = (0..size).map(|i| (i * 7) as u8).collect();
        let lower: String = input.iter().map(|b| format!("{b:02x}")).collect();

        let mut buf = input.clone();
        buf.resize(size * 2, 0xAA);
        assert_eq!(
            const_hex::encode_in_place(&mut buf).unwrap(),
            &*lower,
            "{size}"
        );
        assert_eq!(
            const_hex::decode_in_place(&mut buf).unwrap(),
            input,
            "{size}"
        );

        let mut buf = input.clone();
        buf.resize(size * 2, 0xAA);
        let upper = const_hex::encode_in_place_upper(&mut buf).unwrap();
        assert_eq!(upper, &*lower.to_uppercase(), "{size}");

        let mut buf = format!("0X{upper}").into_bytes();
        assert_eq!(
            const_hex::decode_in_place(&mut buf).unwrap(),
            input,
            "{size}"
        );

        // Report the first invalid character, relative to the stripped input.
        for pos in [
            0,
            size,
            (size * 2).saturating_sub(1),
            (size * 2).saturating_sub(2),
        ] {
            if pos < size * 2 {
                let mut buf = format!("0x{lower}").into_bytes();
                buf[2 + pos] = b'g';
                if pos + 1 < size * 2 {
                    buf[3 + pos] = b'h';
                }
                assert_eq!(
                    const_hex::decode_in_place(&mut buf),
                    Err(const_hex::FromHexError::InvalidHexCharacter { c: 'g', index: pos }),
                    "{size} {pos}"
                );
            }
        }
    }

    assert_eq!(
        const_hex::encode_in_place(&mut [0; 3]),
        Err(const_hex::FromHexError::InvalidStringLength)
    );
    assert_eq!(
        const_hex::decode_in_place(&mut { *b"0x1" }),
        Err(const_hex::FromHexError::OddLength)
    );
    assert_eq!(
        const_hex::decode_in_place(&mut { *b"0x0x" }),
        Err(const_hex::FromHexError::InvalidHexCharacter { c: 'x', index: 1 })
    );
}

#[track_caller]
fn assert_lower(s: &str) {
    let expected = (0..=u8::MAX)
        .map(|i| format!("{i:02x}"))
        .collect::<String>();
    assert_eq!(ALL_LOWER, expected);
    assert_eq!(s, expected);
}

#[track_caller]
fn assert_upper(s: &str) {
    let expected = (0..=u8::MAX)
        .map(|i| format!("{i:02X}"))
        .collect::<String>();
    assert_eq!(ALL_UPPER, expected);
    assert_eq!(s, expected);
}
