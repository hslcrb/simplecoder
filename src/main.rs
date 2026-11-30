//! simplecoder - a very simple password-based file encryptor.
//!
//! Cipher : AES-256-GCM, chunked with the STREAM construction (1 MiB chunks)
//! KDF    : Argon2id (64 MiB, 3 passes, 1 lane)
//! Format : "SCD1" | salt(16) | nonce prefix(7) | chunk_0 | chunk_1 | ...
//!          Every chunk authenticates the header, its position and whether
//!          it is the last one, so truncation and reordering are detected.

use aes_gcm::{
    aead::{
        generic_array::GenericArray,
        stream::{DecryptorBE32, EncryptorBE32},
        KeyInit, Payload,
    },
    Aes256Gcm,
};
use argon2::{Algorithm, Argon2, Params, Version};
use rand_core::{OsRng, RngCore};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::exit,
};
use zeroize::Zeroizing;

const MAGIC: &[u8; 4] = b"SCD1";
const EXT: &str = "scd";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 7; // 12-byte GCM nonce minus 5 bytes used by STREAM
const HEADER_LEN: usize = 4 + SALT_LEN + NONCE_LEN;
const CHUNK: usize = 1 << 20;
const TAG: usize = 16;

type Res<T> = Result<T, String>;

fn derive_key(password: &[u8], salt: &[u8]) -> Res<Zeroizing<[u8; 32]>> {
    let params = Params::new(64 * 1024, 3, 1, Some(32)).map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(password, salt, key.as_mut())
        .map_err(|e| e.to_string())?;
    Ok(key)
}

/// Read up to `buf.len()` bytes, stopping only at EOF.
fn fill<R: Read>(r: &mut R, buf: &mut [u8]) -> Res<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(format!("read error: {e}")),
        }
    }
    Ok(n)
}

fn at_eof<R: BufRead>(r: &mut R) -> Res<bool> {
    r.fill_buf().map(|b| b.is_empty()).map_err(|e| format!("read error: {e}"))
}

fn encrypt(input: &Path, output: &Path, password: &[u8]) -> Res<()> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);

    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new(GenericArray::from_slice(key.as_ref()));
    let mut enc = EncryptorBE32::from_aead(cipher, GenericArray::from_slice(&nonce));

    let mut r = BufReader::new(File::open(input).map_err(|e| format!("cannot open input: {e}"))?);
    let mut w = BufWriter::new(File::create(output).map_err(|e| format!("cannot create output: {e}"))?);
    w.write_all(&header).map_err(|e| e.to_string())?;

    let mut buf = Zeroizing::new(vec![0u8; CHUNK]);
    loop {
        let n = fill(&mut r, &mut buf)?;
        let last = at_eof(&mut r)?;
        let payload = Payload { msg: &buf[..n], aad: &header };
        if last {
            let ct = enc.encrypt_last(payload).map_err(|_| "encryption failed")?;
            w.write_all(&ct).map_err(|e| e.to_string())?;
            break;
        }
        let ct = enc.encrypt_next(payload).map_err(|_| "encryption failed")?;
        w.write_all(&ct).map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())
}

fn decrypt(input: &Path, output: &Path, password: &[u8]) -> Res<()> {
    let mut r = BufReader::new(File::open(input).map_err(|e| format!("cannot open input: {e}"))?);
    let mut header = [0u8; HEADER_LEN];
    if fill(&mut r, &mut header)? != HEADER_LEN || &header[..4] != MAGIC {
        return Err("not a simplecoder file".into());
    }
    let salt = &header[4..4 + SALT_LEN];
    let nonce = &header[4 + SALT_LEN..];

    let key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new(GenericArray::from_slice(key.as_ref()));
    let mut dec = DecryptorBE32::from_aead(cipher, GenericArray::from_slice(nonce));

    let mut w = BufWriter::new(File::create(output).map_err(|e| format!("cannot create output: {e}"))?);
    const FAIL: &str = "wrong password, or the file is corrupted";

    let mut buf = vec![0u8; CHUNK + TAG];
    loop {
        let n = fill(&mut r, &mut buf)?;
        let last = at_eof(&mut r)?;
        let payload = Payload { msg: &buf[..n], aad: &header };
        if last {
            let pt = dec.decrypt_last(payload).map_err(|_| FAIL)?;
            w.write_all(&pt).map_err(|e| e.to_string())?;
            break;
        }
        let pt = dec.decrypt_next(payload).map_err(|_| FAIL)?;
        w.write_all(&pt).map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())
}

fn prompt(label: &str) -> Res<Zeroizing<String>> {
    rpassword::prompt_password(label)
        .map(Zeroizing::new)
        .map_err(|e| format!("cannot read password: {e}"))
}

fn run() -> Res<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 || !matches!(args[0].as_str(), "enc" | "dec") {
        println!("simplecoder {}\n", env!("CARGO_PKG_VERSION"));
        println!("USAGE:\n  simplecoder enc <file>    encrypt  -> <file>.{EXT}");
        println!("  simplecoder dec <file>    decrypt  <file>.{EXT} -> <file>");
        return Ok(());
    }
    let input = PathBuf::from(&args[1]);
    let encrypting = args[0] == "enc";

    let output = if encrypting {
        let mut s = input.clone().into_os_string();
        s.push(format!(".{EXT}"));
        PathBuf::from(s)
    } else if input.extension().is_some_and(|e| e == EXT) {
        input.with_extension("")
    } else {
        return Err(format!("expected a .{EXT} file"));
    };
    if output.exists() {
        return Err(format!("{} already exists; move it first", output.display()));
    }

    let pw = prompt("Password: ")?;
    if pw.is_empty() {
        return Err("password must not be empty".into());
    }
    if encrypting && *prompt("Confirm : ")? != *pw {
        return Err("passwords do not match".into());
    }

    let res = if encrypting {
        encrypt(&input, &output, pw.as_bytes())
    } else {
        decrypt(&input, &output, pw.as_bytes())
    };
    match res {
        Ok(()) => {
            println!("done: {}", output.display());
            Ok(())
        }
        Err(e) => {
            let _ = fs::remove_file(&output); // never leave partial output
            Err(e)
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        exit(1);
    }
}
