//! The small file a photo's latest picture is on disk ([`crate::PreviewCache::put_latest_with`]): it names the key the
//! picture itself is cached under, so the picture is on disk once.
//!
//! **Format** ([`LEN`] bytes, in the place of a thumbnail, `<32 hex>.lcthumb`): [`SIGNATURE`], [`VERSION`], the key
//! (16 bytes, big-endian: the hex digits of the file it names) and a check of the bytes before it (the first 8 bytes of
//! their [`hash_bytes`], big-endian). A JPEG begins with `FF D8`, so neither is ever read as the other: a build from
//! before these files drops one as an unreadable thumbnail, a miss that is rendered again. A pointer names a picture,
//! never another pointer.

use crate::{Hash128, hash_bytes};

/// What a pointer begins with (no JPEG does).
const SIGNATURE: [u8; 6] = *b"LCREF\0";
const VERSION: u8 = 1;
/// The signature, the version and the key: what the check is of.
const BODY: usize = SIGNATURE.len() + 1 + 16;
const CHECK: usize = 8;
/// A pointer's size on disk, always. No JPEG is this short, so a file of any other size is not read to tell.
pub const LEN: usize = BODY + CHECK;

fn check(body: &[u8]) -> [u8; CHECK] {
    let mut out = [0; CHECK];
    for (o, b) in out.iter_mut().zip(hash_bytes(body).0.to_be_bytes()) {
        *o = b;
    }
    out
}

/// The file that points at the picture under `real`.
pub fn pointer_to(real: Hash128) -> Vec<u8> {
    let mut out = Vec::with_capacity(LEN);
    out.extend_from_slice(&SIGNATURE);
    out.push(VERSION);
    out.extend_from_slice(&real.0.to_be_bytes());
    out.extend_from_slice(&check(&out));
    out
}

/// Whether a file with these first bytes is a pointer, whole or not.
pub fn is_pointer(bytes: &[u8]) -> bool {
    bytes.starts_with(&SIGNATURE)
}

/// The key a pointer names (`None`: not a pointer, one cut short or damaged, or of a version this build doesn't know).
pub fn target_of(bytes: &[u8]) -> Option<Hash128> {
    let (body, sum) = bytes.split_at_checked(BODY)?;
    let (version, key) = body.strip_prefix(&SIGNATURE)?.split_first()?;
    if *version != VERSION || sum != check(body) {
        return None;
    }
    Some(Hash128(u128::from_be_bytes(key.try_into().ok()?)))
}
