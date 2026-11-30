use crate::error::{Result, WinedroidError};

pub(crate) const R_X86_64_GLOB_DAT: u32 = 6;
pub(crate) const R_X86_64_JUMP_SLOT: u32 = 7;
pub(crate) const R_X86_64_RELATIVE: u32 = 8;

pub(crate) const RELOCATION_GROUPED_BY_INFO_FLAG: u64 = 1;
pub(crate) const RELOCATION_GROUPED_BY_OFFSET_DELTA_FLAG: u64 = 2;
pub(crate) const RELOCATION_GROUPED_BY_ADDEND_FLAG: u64 = 4;
pub(crate) const RELOCATION_GROUP_HAS_ADDEND_FLAG: u64 = 8;

pub(crate) const ANDROID_RELOCATION_MAGIC: &[u8; 4] = b"APS2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Relocation {
    pub(crate) offset: u64,
    pub(crate) kind: u32,
    pub(crate) symbol: u32,
    pub(crate) addend: i64,
}

struct SleDecoder<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> SleDecoder<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }

    fn pop(&mut self) -> Result<i64> {
        let mut result: i64 = 0;
        let mut shift: u32 = 0;
        loop {
            let Some(&byte) = self.bytes.get(self.cursor) else {
                return Err(WinedroidError::new(
                    "android packed relocation stream ended mid-variable",
                ));
            };
            self.cursor += 1;
            if shift >= 64 {
                return Err(WinedroidError::new(
                    "android packed relocation variable overflows 64 bits",
                ));
            }
            result |= i64::from(byte & 0x7f) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                if byte & 0x40 != 0 && shift < 64 {
                    result |= -1_i64 << shift;
                }
                return Ok(result);
            }
        }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.cursor
    }
}

pub(crate) fn decode_packed_relocations(data: &[u8]) -> Result<Vec<Relocation>> {
    if data.len() < ANDROID_RELOCATION_MAGIC.len() {
        return Err(WinedroidError::new(
            "android packed relocation section is shorter than its magic",
        ));
    }
    if &data[..ANDROID_RELOCATION_MAGIC.len()] != ANDROID_RELOCATION_MAGIC {
        return Err(WinedroidError::new(
            "android packed relocation section does not start with APS2",
        ));
    }

    let mut decoder = SleDecoder::new(&data[ANDROID_RELOCATION_MAGIC.len()..]);
    let total = usize::try_from(decoder.pop()?)
        .map_err(|_| WinedroidError::new("android packed relocation count is negative"))?;
    let mut offset = decoder.pop()? as u64;

    let mut relocations = Vec::with_capacity(total);
    let mut emitted = 0usize;
    let mut info: u64 = 0;
    let mut addend: i64 = 0;

    while emitted < total {
        let group_size = usize::try_from(decoder.pop()?)
            .map_err(|_| WinedroidError::new("android packed relocation group is negative"))?;
        let flags = u64::try_from(decoder.pop()?)
            .map_err(|_| WinedroidError::new("android packed relocation flags are negative"))?;
        if group_size == 0 || emitted + group_size > total {
            return Err(WinedroidError::new(
                "android packed relocation group exceeds the declared total",
            ));
        }

        let grouped_offset_delta = if flags & RELOCATION_GROUPED_BY_OFFSET_DELTA_FLAG != 0 {
            decoder.pop()? as u64
        } else {
            0
        };
        if flags & RELOCATION_GROUPED_BY_INFO_FLAG != 0 {
            info = u64::try_from(decoder.pop()?)
                .map_err(|_| WinedroidError::new("android packed relocation info is negative"))?;
        }

        let addend_flags =
            flags & (RELOCATION_GROUP_HAS_ADDEND_FLAG | RELOCATION_GROUPED_BY_ADDEND_FLAG);
        if addend_flags == RELOCATION_GROUP_HAS_ADDEND_FLAG | RELOCATION_GROUPED_BY_ADDEND_FLAG {
            addend = addend.wrapping_add(decoder.pop()?);
        } else if addend_flags != RELOCATION_GROUP_HAS_ADDEND_FLAG {
            addend = 0;
        }

        for _ in 0..group_size {
            if flags & RELOCATION_GROUPED_BY_OFFSET_DELTA_FLAG != 0 {
                offset = offset.wrapping_add(grouped_offset_delta);
            } else {
                offset = offset.wrapping_add(decoder.pop()? as u64);
            }
            if flags & RELOCATION_GROUPED_BY_INFO_FLAG == 0 {
                info = u64::try_from(decoder.pop()?).map_err(|_| {
                    WinedroidError::new("android packed relocation info is negative")
                })?;
            }
            if addend_flags == RELOCATION_GROUP_HAS_ADDEND_FLAG {
                addend = addend.wrapping_add(decoder.pop()?);
            }
            relocations.push(Relocation {
                offset,
                kind: (info & 0xffff_ffff) as u32,
                symbol: (info >> 32) as u32,
                addend,
            });
            emitted += 1;
        }
    }

    if decoder.remaining() != 0 {
        return Err(WinedroidError::new(format!(
            "android packed relocation stream has {} trailing bytes",
            decoder.remaining()
        )));
    }
    Ok(relocations)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sleb(value: i64) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut value = value;
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            let done = (value == 0 && byte & 0x40 == 0) || (value == -1 && byte & 0x40 != 0);
            if !done {
                byte |= 0x80;
            }
            bytes.push(byte);
            if done {
                return bytes;
            }
        }
    }

    #[test]
    fn decodes_grouped_offset_info_and_addends() {
        let mut stream = ANDROID_RELOCATION_MAGIC.to_vec();
        stream.extend(sleb(2));
        stream.extend(sleb(0x10));
        stream.extend(sleb(2));
        stream.extend(sleb(1 | 2 | 8));
        stream.extend(sleb(8));
        stream.extend(sleb((5 << 32) | i64::from(R_X86_64_RELATIVE)));
        stream.extend(sleb(4));
        stream.extend(sleb(-4));

        assert_eq!(
            decode_packed_relocations(&stream).expect("decode"),
            vec![
                Relocation {
                    offset: 0x18,
                    kind: R_X86_64_RELATIVE,
                    symbol: 5,
                    addend: 4,
                },
                Relocation {
                    offset: 0x20,
                    kind: R_X86_64_RELATIVE,
                    symbol: 5,
                    addend: 0,
                },
            ]
        );
    }

    #[test]
    fn decodes_per_relocation_offsets_and_grouped_addend() {
        let mut stream = ANDROID_RELOCATION_MAGIC.to_vec();
        stream.extend(sleb(2));
        stream.extend(sleb(0x100));
        stream.extend(sleb(2));
        stream.extend(sleb(4 | 8));
        stream.extend(sleb(3));
        for offset_delta in [0x8_i64, 0x200] {
            stream.extend(sleb(offset_delta));
            stream.extend(sleb(i64::from(R_X86_64_GLOB_DAT)));
        }

        assert_eq!(
            decode_packed_relocations(&stream).expect("decode"),
            vec![
                Relocation {
                    offset: 0x108,
                    kind: R_X86_64_GLOB_DAT,
                    symbol: 0,
                    addend: 3,
                },
                Relocation {
                    offset: 0x308,
                    kind: R_X86_64_GLOB_DAT,
                    symbol: 0,
                    addend: 3,
                },
            ]
        );
    }

    #[test]
    fn wraps_negative_offset_deltas_like_size_t_addition() {
        let mut stream = ANDROID_RELOCATION_MAGIC.to_vec();
        stream.extend(sleb(1));
        stream.extend(sleb(0x100));
        stream.extend(sleb(1));
        stream.extend(sleb(8));
        stream.extend(sleb(-0x10));
        stream.extend(sleb(i64::from(R_X86_64_RELATIVE)));
        stream.extend(sleb(0));

        assert_eq!(
            decode_packed_relocations(&stream).expect("decode"),
            vec![Relocation {
                offset: 0xf0,
                kind: R_X86_64_RELATIVE,
                symbol: 0,
                addend: 0,
            }]
        );
    }

    #[test]
    fn rejects_sections_without_the_android_magic() {
        assert!(decode_packed_relocations(b"APS1\x00").is_err());
    }
}
