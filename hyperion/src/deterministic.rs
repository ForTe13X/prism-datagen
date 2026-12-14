//! Exact deterministic FIPS 180-4 SHA-256 (`_unit`) matching Python `ForTe13X/prism` bit-for-bit,
//! plus deterministic FNV-1a 64-bit state hashing for reproducibility audits.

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

/// Zero-allocation FIPS 180-4 SHA-256 returning the first 32-bit big-endian word
/// (equivalent to `int(hashlib.sha256(data).hexdigest()[:8], 16)`).
#[inline]
pub fn sha256_first_u32(data: &[u8]) -> u32 {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut offset = 0usize;

    while offset + 64 <= data.len() {
        compress_block(&mut h, &data[offset..offset + 64]);
        offset += 64;
    }

    let rem = data.len() - offset;
    let mut tail = [0u8; 128];
    tail[..rem].copy_from_slice(&data[offset..]);
    tail[rem] = 0x80;
    let total_tail = if rem < 56 { 64 } else { 128 };
    tail[total_tail - 8..total_tail].copy_from_slice(&bit_len.to_be_bytes());
    compress_block(&mut h, &tail[..64]);
    if total_tail == 128 {
        compress_block(&mut h, &tail[64..128]);
    }
    h[0]
}

/// Hardware x86-64 SHA-NI accelerated FIPS 180-4 SHA-256 block compression (`sha256rnds2`, `sha256msg1`, `sha256msg2`)
/// with automatic runtime CPUID detection and bit-exact software fallback!
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sha,sse4.1,ssse3")]
unsafe fn compress_block_shani(h: &mut [u32; 8], block: &[u8]) {
    use core::arch::x86_64::*;
    unsafe {
        let bswap = _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3);

        // Standard Intel SHA-NI state packing:
        //   h[0..4] = [A, B, C, D] -> rev(0x1B) -> abcd = [D, C, B, A] (MSB..LSB: A, B, C, D)
        //   h[4..8] = [E, F, G, H] -> rev(0x1B) -> efgh = [H, G, F, E] (MSB..LSB: E, F, G, H)
        //   state0 = unpackhi_epi64(efgh, abcd) = [F, E, B, A] (MSB..LSB: A, B, E, F)
        //   state1 = unpacklo_epi64(efgh, abcd) = [H, G, D, C] (MSB..LSB: C, D, G, H)
        let abcd = _mm_shuffle_epi32(_mm_loadu_si128(h.as_ptr() as *const __m128i), 0x1B);
        let efgh = _mm_shuffle_epi32(_mm_loadu_si128(h.as_ptr().add(4) as *const __m128i), 0x1B);
        let abef_save = _mm_unpackhi_epi64(efgh, abcd);
        let cdgh_save = _mm_unpacklo_epi64(efgh, abcd);
        let mut state0 = abef_save;
        let mut state1 = cdgh_save;

        let mut msg0 = _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr() as *const __m128i), bswap);
        let mut msg1 = _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr().add(16) as *const __m128i), bswap);
        let mut msg2 = _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr().add(32) as *const __m128i), bswap);
        let mut msg3 = _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr().add(48) as *const __m128i), bswap);

        macro_rules! rounds4 {
            ($m:expr, $k_idx:expr) => {{
                let kv = _mm_loadu_si128(K.as_ptr().add($k_idx) as *const __m128i);
                let msg = _mm_add_epi32($m, kv);
                state1 = _mm_sha256rnds2_epu32(state1, state0, msg);
                let msg = _mm_shuffle_epi32(msg, 0x0E);
                state0 = _mm_sha256rnds2_epu32(state0, state1, msg);
            }};
        }
        macro_rules! schedule_next {
            ($m0:expr, $m1:expr, $m2:expr, $m3:expr) => {{
                let mut m = _mm_sha256msg1_epu32($m0, $m1);
                let t = _mm_alignr_epi8($m3, $m2, 4);
                m = _mm_add_epi32(m, t);
                $m0 = _mm_sha256msg2_epu32(m, $m3);
            }};
        }

        rounds4!(msg0, 0);
        rounds4!(msg1, 4);
        schedule_next!(msg0, msg1, msg2, msg3);
        rounds4!(msg2, 8);
        schedule_next!(msg1, msg2, msg3, msg0);
        rounds4!(msg3, 12);
        schedule_next!(msg2, msg3, msg0, msg1);

        rounds4!(msg0, 16);
        schedule_next!(msg3, msg0, msg1, msg2);
        rounds4!(msg1, 20);
        schedule_next!(msg0, msg1, msg2, msg3);
        rounds4!(msg2, 24);
        schedule_next!(msg1, msg2, msg3, msg0);
        rounds4!(msg3, 28);
        schedule_next!(msg2, msg3, msg0, msg1);

        rounds4!(msg0, 32);
        schedule_next!(msg3, msg0, msg1, msg2);
        rounds4!(msg1, 36);
        schedule_next!(msg0, msg1, msg2, msg3);
        rounds4!(msg2, 40);
        schedule_next!(msg1, msg2, msg3, msg0);
        rounds4!(msg3, 44);
        schedule_next!(msg2, msg3, msg0, msg1);

        rounds4!(msg0, 48);
        schedule_next!(msg3, msg0, msg1, msg2);
        rounds4!(msg1, 52);
        rounds4!(msg2, 56);
        rounds4!(msg3, 60);

        state0 = _mm_add_epi32(state0, abef_save);
        state1 = _mm_add_epi32(state1, cdgh_save);

        let out_abcd = _mm_unpackhi_epi64(state1, state0);
        let out_efgh = _mm_unpacklo_epi64(state1, state0);
        _mm_storeu_si128(h.as_mut_ptr() as *mut __m128i, _mm_shuffle_epi32(out_abcd, 0x1B));
        _mm_storeu_si128(h.as_mut_ptr().add(4) as *mut __m128i, _mm_shuffle_epi32(out_efgh, 0x1B));
    }
}

/// Bit-exact verification helper: confirms hardware SHA-NI matches software FIPS 180-4 SHA-256!
pub fn verify_shani_parity() -> bool {
    for i in 0..32u32 {
        let s = format!("infra_monitoring|station|{i}|pressure|shani_verify_test_{}", i * 97);
        let mut h_hw: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
            0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
        ];
        let mut h_sw = h_hw;
        let mut blk = [0u8; 64];
        let bytes = s.as_bytes();
        let n = bytes.len().min(55);
        blk[..n].copy_from_slice(&bytes[..n]);
        blk[n] = 0x80;
        blk[56..64].copy_from_slice(&((n as u64) * 8).to_be_bytes());
        compress_block(&mut h_hw, &blk);
        compress_block_sw(&mut h_sw, &blk);
        if h_hw != h_sw {
            return false;
        }
    }
    true
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn has_shani() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static CACHED: AtomicU8 = AtomicU8::new(0);
    match CACHED.load(Ordering::Relaxed) {
        2 => true,
        1 => false,
        _ => {
            let ok = std::arch::is_x86_feature_detected!("sha")
                && std::arch::is_x86_feature_detected!("sse4.1")
                && std::arch::is_x86_feature_detected!("ssse3");
            CACHED.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
            ok
        }
    }
}

#[inline(always)]
fn compress_block(h: &mut [u32; 8], block: &[u8]) {
    #[cfg(target_arch = "x86_64")]
    {
        if has_shani() {
            unsafe { compress_block_shani(h, block) };
            return;
        }
    }
    compress_block_sw(h, block);
}

#[inline(always)]
fn compress_block_sw(h: &mut [u32; 8], block: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        let j = i * 4;
        w[i] = u32::from_be_bytes([block[j], block[j + 1], block[j + 2], block[j + 3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    h[0] = h[0].wrapping_add(a);
    h[1] = h[1].wrapping_add(b);
    h[2] = h[2].wrapping_add(c);
    h[3] = h[3].wrapping_add(d);
    h[4] = h[4].wrapping_add(e);
    h[5] = h[5].wrapping_add(f);
    h[6] = h[6].wrapping_add(g);
    h[7] = h[7].wrapping_add(hh);
}

/// Exact replica of Python `data_synth._unit(*parts)`.
#[inline]
pub fn unit_str(seed_joined: &str) -> f64 {
    (sha256_first_u32(seed_joined.as_bytes()) as f64) / (0xFFFF_FFFFu32 as f64)
}

/// Fast stack-buffered `_unit` joining `&[&str]` with `'|'` (zero heap alloc for seeds <= 192 bytes!).
#[inline]
pub fn unit_parts(parts: &[&str]) -> f64 {
    let mut stack = [0u8; 192];
    let mut len = 0usize;
    let mut overflow = false;
    for (i, p) in parts.iter().enumerate() {
        let need = p.len() + usize::from(i > 0);
        if len + need > stack.len() {
            overflow = true;
            break;
        }
        if i > 0 {
            stack[len] = b'|';
            len += 1;
        }
        stack[len..len + p.len()].copy_from_slice(p.as_bytes());
        len += p.len();
    }
    if !overflow {
        (sha256_first_u32(&stack[..len]) as f64) / (0xFFFF_FFFFu32 as f64)
    } else {
        let joined = parts.join("|");
        unit_str(&joined)
    }
}

/// Format an integer on stack without heap allocation for tight SHA-256 loops.
pub struct IntBuf {
    buf: [u8; 24],
    start: usize,
}

impl IntBuf {
    #[inline]
    pub fn new(v: i64) -> Self {
        let mut buf = [0u8; 24];
        let neg = v < 0;
        let mut n = v.unsigned_abs();
        let mut i = 24usize;
        if n == 0 {
            i -= 1;
            buf[i] = b'0';
        } else {
            while n > 0 {
                i -= 1;
                buf[i] = b'0' + (n % 10) as u8;
                n /= 10;
            }
        }
        if neg {
            i -= 1;
            buf[i] = b'-';
        }
        Self { buf, start: i }
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        // Safety: only ASCII digits and '-' were written.
        unsafe { std::str::from_utf8_unchecked(&self.buf[self.start..]) }
    }
}

/// Python-like `round(x, ndigits)` using round-half-to-even (`f64::round_ties_even`).
#[inline]
pub fn round_dec(x: f64, decimals: i32) -> f64 {
    let f = match decimals {
        2 => 100.0,
        3 => 1000.0,
        4 => 10000.0,
        5 => 100000.0,
        _ => 10.0_f64.powi(decimals),
    };
    (x * f).round_ties_even() / f
}

/// Deterministic 64-bit FNV-1a hasher for bit-exact replay/telemetry digests.
#[derive(Clone, Copy)]
pub struct Fnv64(u64);

impl Fnv64 {
    pub const fn new() -> Self {
        Self(0xcbf29ce484222325)
    }
    #[inline]
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
    #[inline]
    pub fn write_f64(&mut self, v: f64) {
        let norm = if v == 0.0 { 0.0_f64 } else { v };
        self.write_bytes(&norm.to_bits().to_le_bytes());
    }
    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }
    pub fn finish(&self) -> u64 {
        self.0
    }
}
