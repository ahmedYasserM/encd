use std::env;

struct Base64 {
    charset: [u8; 65],
}

impl Base64 {
    fn new() -> Self {
        Self {
            charset: *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=",
        }
    }

    pub fn encode(&self, seq: &[u8]) -> Vec<u8> {
        let (chunks, rem_chunk) = seq.as_chunks::<3>();
        let mut res: Vec<u8> = Vec::with_capacity(seq.len());

        for bytes in chunks {
            // Get Byte Groups
            let mut bgroups = [0, 0, 0, 0];
            bgroups[0] = (bytes[0] & 0b1111_1100) >> 2;
            bgroups[1] = (bytes[0] & 0b0000_0011) << 4 | (bytes[1] & 0b1111_0000) >> 4;
            bgroups[2] = (bytes[1] & 0b0000_1111) << 2 | (bytes[2] & 0b1100_0000) >> 6;
            bgroups[3] = bytes[2] & 0b0011_1111;

            // Map each byte group to a character
            for group in bgroups {
                res.push(self.charset[group as usize]);
            }
        }

        if !rem_chunk.is_empty() {
            let bgroups = [
                (rem_chunk[0] & 0b1111_1100) >> 2,
                (rem_chunk[0] & 0b0000_0011) << 4
                    | if rem_chunk.len() == 2 {
                        (rem_chunk[1] & 0b1111_0000) >> 4
                    } else {
                        0b0000_0000
                    },
                if rem_chunk.len() == 2 {
                    (rem_chunk[1] & 0b0000_1111) << 2
                } else {
                    0b0100_0000
                },
                0b0100_0000,
            ];

            for group in bgroups {
                res.push(self.charset[group as usize]);
            }
        }

        res
    }

    pub fn _decode(&self, _seq: &[u8]) {}
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} decode <text>", args[0]);
        std::process::exit(1);
    }

    let base64 = Base64::new();

    if args[1] == "decode" {
        let text = args.get(2).expect("Invalid Index");
        let res = base64.encode(text.as_bytes());
        println!(
            "============================= Encoded Result =============================\n{}",
            std::str::from_utf8(res.as_slice()).expect("Invalid UTF-8")
        );
    }
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn test_encode_empty() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b""), b"");
    }

    #[test]
    fn test_encode_m() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"M"), b"TQ==");
    }

    #[test]
    fn test_encode_man() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"Man"), b"TWFu");
    }

    #[test]
    fn test_encode_foobar() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"foobar"), b"Zm9vYmFy");
    }

    #[test]
    fn test_encode_hello_world() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"Hello, World!"), b"SGVsbG8sIFdvcmxkIQ==");
    }

    #[test]
    fn test_encode_special_chars() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"a+b/c?d=e&f=g"), b"YStiL2M/ZD1lJmY9Zw==");
    }

    #[test]
    fn test_encode_numbers() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"1234567890"), b"MTIzNDU2Nzg5MA==");
    }

    #[test]
    fn test_encode_null_bytes() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"\x00\x01\x02"), b"AAEC");
    }

    #[test]
    fn test_encode_non_ascii() {
        let base64 = Base64::new();
        assert_eq!(base64.encode("مرحبا".as_bytes()), b"2YXYsdit2KjYpw==");
    }

    #[test]
    fn test_encode_long_sentence() {
        let base64 = Base64::new();
        assert_eq!(
            base64.encode(b"The quick brown fox jumps over the lazy dog"),
            b"VGhlIHF1aWNrIGJyb3duIGZveCBqdW1wcyBvdmVyIHRoZSBsYXp5IGRvZw=="
        );
    }

    #[test]
    fn test_encode_edge_cases() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"\xff"), b"/w==");
        assert_eq!(base64.encode(b"\xff\xff"), b"//8=");
    }

    #[test]
    fn test_encode_unicode_emoji() {
        let base64 = Base64::new();
        assert_eq!(
            base64.encode("😀🥶🌸📚".as_bytes()),
            b"8J+YgPCfpbbwn4y48J+Tmg=="
        );
    }

    #[test]
    fn test_encode_charset() {
        let base64 = Base64::new();
        assert_eq!(
            base64.encode(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/="),
            b"QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVphYmNkZWZnaGlqa2xtbm9wcXJzdHV2d3h5ejAxMjM0NTY3ODkrLz0="
        );
    }

    #[test]
    fn test_encode_padding_cases() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"foob"), b"Zm9vYg==");
        assert_eq!(base64.encode(b"fooba"), b"Zm9vYmE=");
    }

    #[test]
    fn test_encode_various_lengths() {
        let base64 = Base64::new();
        assert_eq!(base64.encode(b"f"), b"Zg==");
        assert_eq!(base64.encode(b"fo"), b"Zm8=");
    }

    #[test] // it fails
    fn test_encode_large_input() {
        let base64 = Base64::new();
        let input = vec![0u8; 1000];
        let mut expected = vec![b'A'; 1334];
        expected.extend_from_slice(b"==");
        assert_eq!(base64.encode(&input), expected);
    }
}
