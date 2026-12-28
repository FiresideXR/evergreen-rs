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

use std::time::{UNIX_EPOCH, SystemTime};

use iroh::PublicKey;
use sha2::Digest;
use crate::types::{Hashable, Sha256, Identity};

pub struct Origin {
    app_id: String,
    admins: Vec<PublicKey>,
    salt: u64,
}

impl Sha256 for Origin {
    /// Hash of the core "identity" of the store.
    fn sha256_hash(&self) -> [u8; 32] {

        let mut hasher = sha2::Sha256::new();

        hasher.update(self.app_id.as_bytes());

        for admin_key in &self.admins {
            hasher.update(admin_key.as_bytes());
        }

        hasher.update(self.salt.to_be_bytes());

        hasher.finalize().into()
    }
}

pub struct Store {
    origin: Origin,

    pub base: Base,

    pub chain: Vec<Transaction>,
}

impl std::ops::Deref for Store {
    type Target = Origin;

    fn deref(&self) -> &Self::Target {
        &self.origin
    }
}


pub struct Data {
    pub field: String,
    pub value: Vec<u8>,
}

/// The initial state of the store.
/// 
/// Only admins have authority to 
pub struct Base {
    pub data: Transaction,
    pub authorized: Vec<PublicKey>,
    pub signature: [u8; 64],
}



impl crate::types::Hashable for Base {
    fn update_hasher<T>(&self, hasher: &mut T) where T: sha2::Digest {

        self.data.update_hasher(hasher);

        for authorized_key in &self.authorized {
            hasher.update(authorized_key.as_bytes());
        }
    }
}

pub struct Transaction {
    previous_transaction: [u8; 64],
    pub changes: Vec<Data>,
    author: PublicKey,
    timestamp: u64,
}



impl Hashable for Transaction {
    
    fn update_hasher<T>(&self, hasher: &mut T) where T: sha2::Digest {

        hasher.update(self.previous_transaction);

        for change in &self.changes {
            hasher.update(change.field.as_bytes());
            hasher.update(&change.value);
        }

        hasher.update(self.author.as_bytes());

        hasher.update(self.timestamp.to_be_bytes());
    }
}

impl Transaction {
    pub fn new(previous: [u8;64], changes: Vec<Data>, identity: Identity) -> Transaction {
        Self {
            previous_transaction: previous,
            changes,
            author: identity.public(),
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).expect("Someone made a mistake. It wasn't me").as_secs()
        }
    }

    pub fn author(&self) -> &PublicKey {
        &self.author
    }

    pub fn timestamp(&self) -> u64 {
        self.timestamp
    }
}

pub struct TransactionBlock {
    pub core: Transaction,

    pub signature: [u8; 64],

    pub children: Vec<Transaction>,
}

impl TransactionBlock {
    pub fn new(transaction: Transaction, identity: Identity) -> TransactionBlock {

        let signature = identity.sign(&transaction.sha256_hash());

        Self { 
            core: transaction, 
            signature: signature.to_bytes(),
            children: Vec::new(),
        }
    }
}

