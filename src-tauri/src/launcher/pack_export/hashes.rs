use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use sha1::{Digest, Sha1};
use sha2::Sha512;

use crate::launcher::content;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHashes {
    pub sha1: String,
    pub sha512: String,
}

impl FileHashes {
    pub fn of_file(path: &Path) -> std::io::Result<Self> {
        let mut reader = BufReader::new(File::open(path)?);
        let mut s1 = Sha1::new();
        let mut s512 = Sha512::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            s1.update(&buf[..n]);
            s512.update(&buf[..n]);
        }
        Ok(Self { sha1: content::hex(&s1.finalize()), sha512: content::hex(&s512.finalize()) })
    }
}
