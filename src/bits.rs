pub fn bit_unpack(buf: &[u8], start: u32, numbits: u32) -> u32 {
    let mut value: u64 = 0;
    for i in 0..numbits {
        let bit = start + i;
        let byte = buf.get((bit >> 3) as usize).copied().unwrap_or(0);
        let b = (byte >> (7 - (bit & 7))) & 1;
        value = (value << 1) | b as u64;
    }
    value as u32
}

pub fn signed_bit_unpack(buf: &[u8], start: u32, numbits: u32) -> i32 {
    let value = bit_unpack(buf, start, numbits) as i32;
    if numbits == 0 || numbits >= 32 {
        return value;
    }
    if value & (1 << (numbits - 1)) != 0 {
        value | (!0i32 << numbits)
    } else {
        value
    }
}

pub fn bits2bytes(nbits: u32) -> u32 {
    nbits.div_ceil(8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpack_across_bytes() {
        let buf = [0b1010_1100, 0b0101_0011];
        assert_eq!(bit_unpack(&buf, 0, 4), 0b1010);
        assert_eq!(bit_unpack(&buf, 4, 8), 0b1100_0101);
        assert_eq!(bit_unpack(&buf, 0, 16), 0b1010_1100_0101_0011);
    }

    #[test]
    fn signed_values() {
        let buf = [0b1111_0000];
        assert_eq!(signed_bit_unpack(&buf, 0, 4), -1);
        assert_eq!(signed_bit_unpack(&buf, 1, 4), -2);
        assert_eq!(signed_bit_unpack(&buf, 4, 4), 0);
    }

    #[test]
    fn bytes_for_bits() {
        assert_eq!(bits2bytes(0), 0);
        assert_eq!(bits2bytes(8), 1);
        assert_eq!(bits2bytes(9), 2);
    }
}
