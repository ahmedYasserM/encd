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
