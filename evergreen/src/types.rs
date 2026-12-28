// Copyright (c) 2026 Anders Olsen
//
// Permission is hereby granted, free of charge, to any person obtaining 
// a copy of this software and associated documentation files (the "Software"), 
// to deal in the Software without restriction, including without limitation the 
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is 
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in 
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, 
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, 
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS 
// OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN 
// AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH 
// THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.


use iroh::EndpointId;
pub use iroh::SecretKey as Identity;
use sha2::Digest;

#[derive(Clone, Debug)]
pub struct Passport;

impl Passport {
    pub fn to_string(&self) -> String {
        todo!()
    }
}


pub struct PeerInfo {
    pub passports: Vec<Passport>,
    pub room_id: Option<u64>,
}

impl PeerInfo {
    pub fn new() {

    }
}

/// Representation of a peer sharing the room with us
#[derive(Debug)]
pub struct Peer {
    pub identity: EndpointId,
    pub name: String,
    pub passports: Vec<Passport>,
    pub dialing_info: Option<String>,
}

pub trait Hashable {
    fn update_hasher<T>(&self, hasher: &mut T) where T: sha2::Digest;
}

pub trait Sha256 {
    fn sha256_hash(&self) -> [u8; 32];
}

impl <T> Sha256 for T where T: Hashable {
    fn sha256_hash(&self) -> [u8; 32] {
        let mut hasher = sha2::Sha256::new();

        self.update_hasher(&mut hasher);

        hasher.finalize().into()
    }
}