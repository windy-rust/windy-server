use bytes::{BufMut, BytesMut};
use windy_protocol::codec::PacketWrite;

pub const SECTION_VOLUME: usize = 4096;
pub const BIOME_VOLUME: usize = 64;

#[derive(Debug, Clone)]
pub enum PalettedContainer {
    Single(u32),
    Indirect {
        bits_per_entry: u8,
        palette: Vec<u32>,
        data: Vec<u64>,
    },
    Direct {
        bits_per_entry: u8,
        data: Vec<u64>,
    },
}

impl PalettedContainer {
    pub fn new_single(value: u32) -> Self {
        Self::Single(value)
    }

    pub fn from_block_states(states: &[u32; SECTION_VOLUME]) -> Self {
        let first = states[0];
        if states.iter().all(|&s| s == first) {
            return Self::Single(first);
        }

        let mut palette: Vec<u32> = Vec::with_capacity(16);
        let mut indices = [0u16; SECTION_VOLUME];

        for (i, &state) in states.iter().enumerate() {
            let idx = match palette.iter().position(|&p| p == state) {
                Some(pos) => pos,
                None => {
                    let pos = palette.len();
                    palette.push(state);
                    pos
                }
            };
            indices[i] = idx as u16;
        }

        if palette.len() <= 256 {
            let raw_bits = (usize::BITS - (palette.len().saturating_sub(1)).leading_zeros()) as u8;
            let bits_per_entry = raw_bits.max(4);
            let data = pack_indices(&indices, bits_per_entry);
            Self::Indirect {
                bits_per_entry,
                palette,
                data,
            }
        } else {
            let bits_per_entry = 15;
            let mut raw_u16 = [0u16; SECTION_VOLUME];
            for (i, &state) in states.iter().enumerate() {
                raw_u16[i] = state as u16;
            }
            let data = pack_indices(&raw_u16, bits_per_entry);
            Self::Direct {
                bits_per_entry,
                data,
            }
        }
    }

    pub fn write_to(&self, buf: &mut BytesMut) {
        match self {
            Self::Single(val) => {
                buf.write_u8_val(0);
                buf.write_varint(*val as i32);
                buf.write_varint(0);
            }
            Self::Indirect {
                bits_per_entry,
                palette,
                data,
            } => {
                buf.write_u8_val(*bits_per_entry);
                buf.write_varint(palette.len() as i32);
                for &entry in palette {
                    buf.write_varint(entry as i32);
                }
                buf.write_varint(data.len() as i32);
                for &word in data {
                    buf.put_u64(word);
                }
            }
            Self::Direct {
                bits_per_entry,
                data,
            } => {
                buf.write_u8_val(*bits_per_entry);
                buf.write_varint(data.len() as i32);
                for &word in data {
                    buf.put_u64(word);
                }
            }
        }
    }
}

pub fn pack_indices(indices: &[u16], bits_per_entry: u8) -> Vec<u64> {
    let entries_per_long = 64 / (bits_per_entry as usize);
    let long_count = indices.len().div_ceil(entries_per_long);
    let mask = (1u64 << bits_per_entry) - 1;
    let mut longs = vec![0u64; long_count];

    for (i, &val) in indices.iter().enumerate() {
        let long_idx = i / entries_per_long;
        let bit_offset = (i % entries_per_long) * (bits_per_entry as usize);
        longs[long_idx] |= ((val as u64) & mask) << bit_offset;
    }

    longs
}
