/// Shakes hands with a browser that wants to speak with us and not only fetch something.
///
/// It sends a word, and we have to give it back worked through in one certain way (RFC 6455). This
/// is no lock and keeps no secret; it only shows that we have understood what is wanted. For it
/// SHA-1 is needed, and Base64.
pub struct AyazHandshake;

impl AyazHandshake {
    /// It stands in the RFC and is always the same.
    const OWN: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
    /// The letters of Base64.
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    /// With what SHA-1 begins.
    const BEGIN: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];

    /// What the browser wants to hear.
    pub fn answer(key: &str) -> String {
        Self::base64(&Self::sha1(format!("{key}{}", Self::OWN).as_bytes()))
    }

    /// Makes twenty bytes out of any number of them.
    fn sha1(bytes: &[u8]) -> Vec<u8> {
        let mut all = bytes.to_vec();
        // Behind it stand a one, as many zeros as are missing, and how long it was.
        all.push(0x80);
        all.resize((all.len() + 8).next_multiple_of(64) - 8, 0);
        all.extend((bytes.len() as u64 * 8).to_be_bytes());
        let mut state = Self::BEGIN;
        for block in all.chunks(64) {
            Self::stir(&mut state, block);
        }
        state.iter().flat_map(|word| word.to_be_bytes()).collect()
    }

    /// Stirs 64 bytes in.
    fn stir(state: &mut [u32; 5], block: &[u8]) {
        let word = |four: &[u8]| four.iter().fold(0_u32, |word, own| word << 8 | u32::from(*own));
        // Each new word hangs on four that came before it, so the last sixteen are kept.
        let mut last: std::collections::VecDeque<u32> = block.chunks(4).map(word).collect();
        let [mut a, mut b, mut c, mut d, mut e] = *state;
        for round in 0..80 {
            let (mixed, more) = match round {
                0..20 => (b & c | !b & d, 0x5A82_7999),
                20..40 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..60 => (b & c | b & d | c & d, 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6_u32),
            };
            let four = [0, 2, 8, 13].iter().filter_map(|at| last.get(*at));
            last.push_back(four.fold(0, |own, word| own ^ word).rotate_left(1));
            let word = last.pop_front().unwrap_or_default();
            let next = a.rotate_left(5).wrapping_add(mixed).wrapping_add(e);
            let next = next.wrapping_add(more).wrapping_add(word);
            (a, b, c, d, e) = (next, a, b.rotate_left(30), c, d);
        }
        for (own, new) in state.iter_mut().zip([a, b, c, d, e]) {
            *own = own.wrapping_add(new);
        }
    }

    /// Writes bytes with letters: always three of them with four.
    fn base64(bytes: &[u8]) -> String {
        let mut text = String::new();
        for three in bytes.chunks(3) {
            let own = |at: usize| u32::from(three.get(at).copied().unwrap_or_default());
            let bits = own(0) << 16 | own(1) << 8 | own(2);
            for at in 0..4 {
                let letter = Self::LETTERS.get((bits >> (18 - 6 * at) & 63) as usize);
                let is_there = at <= three.len();
                text.push(letter.filter(|_| is_there).map_or('=', |own| char::from(*own)));
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::AyazHandshake;

    /// These answers stand in the papers that describe the three.
    #[test]
    fn it_shakes_hands_as_it_is_written() {
        let hex = |text: &str| -> String {
            let bytes = AyazHandshake::sha1(text.as_bytes());
            bytes.iter().map(|byte| format!("{byte:02x}")).collect()
        };
        assert_eq!(hex("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(hex(""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        let long = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(hex(long), "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
        assert_eq!(hex(&"a".repeat(1_000_000)), "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
        for (text, answer) in [("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("", "")] {
            assert_eq!(AyazHandshake::base64(text.as_bytes()), answer);
        }
        let answer = AyazHandshake::answer("dGhlIHNhbXBsZSBub25jZQ==");
        assert_eq!(answer, "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }
}
