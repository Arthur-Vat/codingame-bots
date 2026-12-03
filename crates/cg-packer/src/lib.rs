//! Packs bytes into characters outside ASCII, 127 bytes to 64 characters,
//! in the format that `cg_pack::unpack` decodes (docs/research/utf16-packing.md).
//!
//! This is a tool, for trainers and other programs that write data into
//! bots; bots never depend on it. The alphabet comes from `cg-pack`, so the
//! encoder and the decoder cannot disagree on it.

use cg_pack::{in_alphabet, BASE, BLOCK_BYTES, BLOCK_CHARS};

/// Packs `data`: its length as 4 bytes little-endian, the data, then zero
/// bytes up to a whole number of blocks of 127 bytes, each written as 64
/// base-[`BASE`] digits, most significant first.
///
/// # Panics
///
/// If `data` has 2^32 bytes or more, which the 4-byte length cannot hold.
pub fn pack(data: &[u8]) -> String {
    let len = u32::try_from(data.len()).expect("cg-pack's format holds less than 4 GiB");
    let alphabet: Vec<char> = (0..0x10000u32)
        .filter(|&c| in_alphabet(c))
        .map(|c| char::from_u32(c).expect("the alphabet has no surrogates"))
        .collect();
    assert_eq!(alphabet.len(), BASE as usize, "cg-pack's alphabet and BASE");

    let mut bytes = Vec::with_capacity(data.len() + 4 + BLOCK_BYTES);
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.extend_from_slice(data);
    bytes.resize(bytes.len().div_ceil(BLOCK_BYTES) * BLOCK_BYTES, 0);

    let mut packed = String::with_capacity(bytes.len() / BLOCK_BYTES * BLOCK_CHARS * 3);
    let mut digits = [0u32; BLOCK_CHARS];
    for block in bytes.chunks(BLOCK_BYTES) {
        // 1,024 bits in 32 limbs of 32 bits, most significant first; the
        // top byte stays 0.
        let mut wide = [0u8; BLOCK_BYTES + 1];
        wide[1..].copy_from_slice(block);
        let mut limbs = [0u32; 32];
        for (limb, chunk) in limbs.iter_mut().zip(wide.chunks(4)) {
            *limb = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        // The digits come out least significant first.
        for digit in digits.iter_mut().rev() {
            let mut remainder = 0u64;
            for limb in limbs.iter_mut() {
                let v = (remainder << 32) | u64::from(*limb);
                *limb = (v / u64::from(BASE)) as u32;
                remainder = v % u64::from(BASE);
            }
            *digit = remainder as u32;
        }
        debug_assert!(limbs.iter().all(|&limb| limb == 0), "BASE^64 >= 2^1016");
        packed.extend(digits.iter().map(|&digit| alphabet[digit as usize]));
    }
    packed
}

/// The compressed stream of `data` for `cg_pack::unpack_compressed`, with its
/// 7-byte header: `lag` and `shift` give each byte's context (see there),
/// and the models and the coder are those of that decoder.
///
/// # Panics
///
/// If `data` has 2^32 bytes or more.
pub fn compress(data: &[u8], lag: u16, shift: u8) -> Vec<u8> {
    let len = u32::try_from(data.len()).expect("cg-pack's format holds less than 4 GiB");
    let mut out = lag.to_le_bytes().to_vec();
    out.push(shift);
    out.extend_from_slice(&len.to_le_bytes());
    let mut probs = vec![2048u16; 1 << 16];
    // The coder of LZMA: `low` carries into the bytes already chosen but not
    // written (`cache` and the `pending` 0xFF bytes after it).
    let (mut low, mut range, mut cache, mut pending) = (0u64, u32::MAX, 0u8, 1u64);
    let mut stream = Vec::new();
    let mut shift_low = |low: &mut u64, stream: &mut Vec<u8>| {
        if (*low as u32) < 0xFF00_0000 || *low >> 32 != 0 {
            let carry = (*low >> 32) as u8;
            let mut byte = cache;
            while pending > 0 {
                stream.push(byte.wrapping_add(carry));
                byte = 0xFF;
                pending -= 1;
            }
            cache = (*low >> 24) as u8;
        }
        pending += 1;
        *low = (*low & 0x00FF_FFFF) << 8;
    };
    for (i, &byte) in data.iter().enumerate() {
        let context = i
            .checked_sub(usize::from(lag))
            .filter(|_| lag > 0)
            .map_or(0, |j| data[j] >> (shift % 8));
        let mut node = 1usize;
        for k in (0..8).rev() {
            let bit = (byte >> k) & 1;
            let p = &mut probs[usize::from(context) << 8 | node];
            let bound = (range >> 12) * u32::from(*p);
            if bit == 0 {
                range = bound;
                *p += (4096 - *p) >> 5;
            } else {
                low += u64::from(bound);
                range -= bound;
                *p -= *p >> 5;
            }
            node = node * 2 + usize::from(bit);
            while range < 1 << 24 {
                range <<= 8;
                shift_low(&mut low, &mut stream);
            }
        }
    }
    for _ in 0..5 {
        shift_low(&mut low, &mut stream);
    }
    // The first byte is the initial cache, always 0.
    out.extend_from_slice(&stream[1..]);
    out
}

/// `data` compressed by [`compress`] with the context `lag` and `shift`,
/// then packed as [`pack`] does, for `cg_pack::unpack_compressed`.
pub fn pack_compressed(data: &[u8], lag: u16, shift: u8) -> String {
    pack(&compress(data, lag, shift))
}

/// The `(lag, shift)` that give the shortest [`compress`]ed stream among
/// the lags in `lags` and all the shifts 0 to 7, and that
/// length; the least pair on a tie. A tool measures with this which context
/// suits a table of records of one size: the lag is often that size.
pub fn best_context(data: &[u8], lags: impl IntoIterator<Item = u16>) -> ((u16, u8), usize) {
    let mut best = ((0, 0), compress(data, 0, 0).len());
    for lag in lags {
        for shift in 0..8 {
            let len = compress(data, lag, shift).len();
            if len < best.1 {
                best = ((lag, shift), len);
            }
        }
    }
    best
}

/// A Rust module holding `data` packed, as the constant `name`, for a bot
/// to decode with `cg_pack::unpack`. `source` names where the data came
/// from, in the module's first comment, with its control characters (a
/// newline would end the comment) written as spaces.
///
/// Fails if `name` is not a constant's name: an uppercase ASCII letter, then
/// uppercase letters, digits and underscores.
pub fn rust_module(data: &[u8], name: &str, source: &str) -> Result<String, String> {
    module(data, pack(data), name, source, "unpack")
}

/// Like [`rust_module`], for a bot to decode with `cg_pack::unpack_compressed`:
/// the data is compressed with the context `lag` and `shift` first.
pub fn rust_module_compressed(
    data: &[u8],
    lag: u16,
    shift: u8,
    name: &str,
    source: &str,
) -> Result<String, String> {
    module(
        data,
        pack_compressed(data, lag, shift),
        name,
        source,
        "unpack_compressed",
    )
}

fn module(
    data: &[u8],
    packed: String,
    name: &str,
    source: &str,
    decoder: &str,
) -> Result<String, String> {
    let mut chars = name.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    if !valid {
        return Err(format!(
            "{name:?} is not a constant's name (A-Z, then A-Z, 0-9 or _)"
        ));
    }
    let source = source.replace(char::is_control, " ");
    Ok(format!(
        "// Written by cg-packer from {source}: {} bytes in {} characters.\n\
         // Decode it with `cg_pack::{decoder}` (docs/research/utf16-packing.md); do not edit.\n\
         pub const {name}: &str = \"{packed}\";\n",
        data.len(),
        packed.chars().count(),
    ))
}

#[cfg(test)]
mod tests;
