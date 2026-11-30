//! Byte codecs: SHA-256 (TECHNICAL 4.2), base64 and ustar (TECHNICAL 5.11).
#![allow(dead_code)] // callers come in S222-6

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 digest (FIPS 180-4).
pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut data = bytes.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for block in data.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// Lowercase hex of the SHA-256 digest.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Standard-alphabet, padded base64 (RFC 4648).
pub(crate) fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(A[(n >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Split a path into ustar (prefix, name): the name takes at most 100 bytes, the prefix at most 155.
fn split_path(path: &str) -> Result<(&str, &str), String> {
    if path.is_empty() {
        return Err("empty path".into());
    }
    if path.len() <= 100 {
        return Ok(("", path));
    }
    for (i, _) in path.match_indices('/') {
        let (prefix, name) = (&path[..i], &path[i + 1..]);
        if !prefix.is_empty() && !name.is_empty() && prefix.len() <= 155 && name.len() <= 100 {
            return Ok((prefix, name));
        }
    }
    Err(format!("path cannot be split for ustar: {path}"))
}

fn put(block: &mut [u8], at: usize, text: &[u8]) {
    block[at..at + text.len()].copy_from_slice(text);
}

/// A POSIX ustar archive of regular files, in the given order: mode 0644, uid/gid 0, mtime 0.
pub(crate) fn ustar(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for (path, data) in files {
        let (prefix, name) = split_path(path)?;
        let mut h = [0u8; 512];
        put(&mut h, 0, name.as_bytes());
        put(&mut h, 100, b"0000644\0");
        put(&mut h, 108, b"0000000\0");
        put(&mut h, 116, b"0000000\0");
        put(&mut h, 124, format!("{:011o}\0", data.len()).as_bytes());
        put(&mut h, 136, b"00000000000\0");
        put(&mut h, 148, b"        ");
        h[156] = b'0';
        put(&mut h, 257, b"ustar\x0000");
        put(&mut h, 345, prefix.as_bytes());
        let sum: u32 = h.iter().map(|&b| b as u32).sum();
        put(&mut h, 148, format!("{sum:06o}\0 ").as_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(512) * 512, 0);
    }
    out.resize(out.len() + 1024, 0);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac1_sha256_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn ac2_base64_vectors() {
        let cases = [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")];
        for (i, o) in cases {
            assert_eq!(base64(i.as_bytes()), o);
        }
    }

    fn field(a: &[u8], from: usize, to: usize) -> &[u8] {
        let f = &a[from..to];
        &f[..f.iter().position(|&b| b == 0).unwrap_or(f.len())]
    }

    #[test]
    fn ac3_ustar_headers_and_content() {
        let files = vec![("a/b.txt".to_string(), b"hello".to_vec()), ("c".to_string(), vec![7u8; 512])];
        let t = ustar(&files).unwrap();
        // 2 headers + 1 + 1 data blocks + 2 end blocks
        assert_eq!(t.len(), 512 * 6);
        let h = &t[..512];
        assert_eq!(field(h, 0, 100), b"a/b.txt");
        assert_eq!(field(h, 100, 108), b"0000644");
        assert_eq!(field(h, 108, 116), b"0000000");
        assert_eq!(field(h, 116, 124), b"0000000");
        assert_eq!(field(h, 124, 136), b"00000000005");
        assert_eq!(field(h, 136, 148), b"00000000000");
        assert_eq!(h[156], b'0');
        assert_eq!(&h[257..265], b"ustar\x0000");
        let mut copy = h.to_vec();
        copy[148..156].fill(b' ');
        let sum: u32 = copy.iter().map(|&b| b as u32).sum();
        assert_eq!(u32::from_str_radix(std::str::from_utf8(field(h, 148, 154)).unwrap(), 8).unwrap(), sum);
        assert_eq!(&h[154..156], b"\0 ");
        assert_eq!(&t[512..517], b"hello");
        assert_eq!(t[517], 0);
        assert_eq!(field(&t, 1024, 1124), b"c");
        assert_eq!(field(&t, 1024 + 124, 1024 + 136), b"00000001000");
        assert_eq!(&t[1536..2048], &[7u8; 512][..]);
        assert!(t[2560..].iter().all(|&b| b == 0));
    }

    #[test]
    fn ac3_ustar_long_path_uses_prefix_or_refuses() {
        let dir = "d".repeat(120);
        let path = format!("{dir}/file.txt");
        let t = ustar(&[(path, vec![1])]).unwrap();
        assert_eq!(field(&t, 0, 100), b"file.txt");
        assert_eq!(field(&t, 345, 500), dir.as_bytes());
        assert!(ustar(&[("x".repeat(101), vec![])]).is_err());
        assert!(ustar(&[(format!("{}/{}", "p".repeat(156), "n"), vec![])]).is_err());
        assert!(ustar(&[("".to_string(), vec![])]).is_err());
    }

    #[test]
    fn p1_1_ustar_split_bounds() {
        let (n100, n101, p155, p156) = ("n".repeat(100), "n".repeat(101), "p".repeat(155), "p".repeat(156));
        assert_eq!(split_path(&n100).unwrap(), ("", n100.as_str()));
        let path = format!("{p155}/{n100}");
        assert_eq!(split_path(&path).unwrap(), (p155.as_str(), n100.as_str()));
        let t = ustar(&[(path, vec![])]).unwrap();
        assert_eq!((&t[0..100], &t[345..500]), (n100.as_bytes(), p155.as_bytes()));
        for bad in [format!("{p156}/{n100}"), format!("{p155}/{n101}"), format!("/{n100}"), format!("{n100}/"), n101] {
            assert_eq!(split_path(&bad).unwrap_err(), format!("path cannot be split for ustar: {bad}"));
        }
    }
}
