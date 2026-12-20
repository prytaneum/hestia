const M: u32 = 0x5bd1_e995;
const SEED: u32 = 1;

pub(crate) struct Fingerprint {
    hash: u32,
    block: [u8; 4],
    filled: usize,
}

impl Fingerprint {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "murmur2 mixes the length modulo 2^32"
    )]
    pub(crate) fn new(length: u64) -> Self {
        Self {
            hash: SEED ^ length as u32,
            block: [0; 4],
            filled: 0,
        }
    }

    pub(crate) fn counted(bytes: &[u8]) -> u64 {
        bytes.iter().filter(|byte| !ignored(**byte)).count() as u64
    }

    pub(crate) fn update(&mut self, bytes: &[u8]) {
        for byte in bytes.iter().copied().filter(|byte| !ignored(*byte)) {
            self.block[self.filled] = byte;
            self.filled += 1;
            if self.filled == self.block.len() {
                let mut k = u32::from_le_bytes(self.block);
                k = k.wrapping_mul(M);
                k ^= k >> 24;
                k = k.wrapping_mul(M);
                self.hash = self.hash.wrapping_mul(M) ^ k;
                self.filled = 0;
            }
        }
    }

    pub(crate) fn finish(self) -> u32 {
        let rest = &self.block[..self.filled];
        let mut hash = self.hash;
        if rest.len() >= 3 {
            hash ^= u32::from(rest[2]) << 16;
        }
        if rest.len() >= 2 {
            hash ^= u32::from(rest[1]) << 8;
        }
        if let Some(first) = rest.first() {
            hash ^= u32::from(*first);
            hash = hash.wrapping_mul(M);
        }
        hash ^= hash >> 13;
        hash = hash.wrapping_mul(M);
        hash ^ (hash >> 15)
    }
}

fn ignored(byte: u8) -> bool {
    matches!(byte, 9 | 10 | 13 | 32)
}
