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

use crate::client::ClientConfig;

use tokio::task::JoinSet;

#[derive(Debug)]
pub struct ClientTask {
    pub endpoint: iroh::Endpoint,

    pub guarded_token: DropGuard,

    pub config: ClientConfig,

    pub send_to_connections: broadcast::Sender<()>,
    pub send_to_client_struct: mpsc::Sender<NetworkEvent>,

    pub shared_state: SharedState,

    pub tasks: JoinSet<()>,
}


impl ClientTask {

    pub fn run(mut self) -> JoinHandle<Result<(), ()>> {
        tokio::spawn(self.client_loop())
    }


    #[tracing::instrument]
    async fn client_loop(mut self) -> Result<(), ()> {
        loop {
            tokio::select! {
                _ = self.guarded_token.token().cancelled() => {
                    return Ok(());
                }
        
                maybe_incoming = self.endpoint.accept() => {
                    self.handle_maybe_incoming(maybe_incoming).await?;
                } 
            }
        }
    }

    async fn handle_maybe_incoming(&mut self, maybe_incoming: Option<Incoming>) -> Result<(), ()> {

        let Some(incoming) = maybe_incoming else {return Err(())};

        self.tasks.spawn(connection_loop(incoming));

        return Ok(())
    }
}




async fn connection_loop(incoming: Incoming) {
    todo!()
}

































use std::sync::Arc;
use futures::future::Join;
use iroh::endpoint::Incoming;
use tokio::{sync::{RwLock, broadcast, mpsc, watch}, task::JoinHandle};
use tokio_util::sync::DropGuard;

use std::collections::HashMap;

use crate::network::NetworkEvent;


#[derive(Debug, Clone, Copy)]
pub struct RoomID {
    id: [u8; 32],
}

impl From<u8> for RoomID {
    // Just a handy constructor for debugging
    fn from(value: u8) -> Self {
        Self {
            id: [value; 32]
        }
    }
}

// This could eventually be a Weak instead of Arc. Would require some unsafe code + more checks. 
// Perf gain would also probably be negligible. This Arc isn't being cloned and dropped *that* often.
pub type SharedState = Arc<ClientState>;

pub enum InternalEvents {
    GatherPeers(RoomID, mpsc::Sender<String>),
}


/// State shared by every connection task
#[derive(Debug)]
pub struct ClientState {
    // separate RwLocks to prevent potential slowdowns where writing to one field prevents accessing another 
    // 
    // makes the code more annoying to read and write but *should* prevent potential slowdowns

    
    /// Identities held by the client. Shared with other endpoints upon connection
    pub passports: RwLock<Vec<crate::types::Passport>>,
    
    /// People we hate (connections from this endpoint will be refused)
    pub blocklist: RwLock<Vec<iroh::EndpointId>>,

    /// Packets to be broadcast across the network
    pub recv_packets: broadcast::Sender<Vec<u8>>,

    /// Rooms this peer is _active_ in.
    /// 
    /// Active means that this client is ready to send and receive data within that room.
    /// If this peer and a remote peer share rooms, they will exchange data.
    /// 
    /// Peers will clean up connections that don't share active rooms.
    pub rooms: watch::Sender<Vec<RoomID>>,


    /// 
    pub peers: RwLock<HashMap<RoomID, Vec<String>>>,

    

}

impl ClientState {
    pub fn new(passports: Vec<crate::types::Passport>, blocklist: Vec<iroh::EndpointId>) -> ClientState {
        Self {
            passports: RwLock::new(passports),
            blocklist: RwLock::new(blocklist),
            recv_packets: broadcast::Sender::new(1024),
            rooms: watch::Sender::new(Vec::with_capacity(8)),
            peers: RwLock::new(HashMap::with_capacity(8)),
        }
    }

    pub fn new_shared(passports: Vec<crate::types::Passport>, blocklist: Vec<iroh::EndpointId>) -> SharedState {
        Arc::new(Self::new(passports, blocklist))
    }

}