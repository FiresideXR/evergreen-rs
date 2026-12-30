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

use std::collections::HashMap;
use iroh::{Endpoint, endpoint::Connection};
use tokio::sync::{mpsc, oneshot, broadcast, watch, RwLock};
use crate::client::ClientConfig;
use crate::types::{Peer, WeakConnectionWrapper};
use crate::network::NetworkEvent;
use crate::wire;

#[derive(Debug)]
pub struct Evergreen {
    endpoint: Endpoint,

    event_sender: mpsc::Sender<NetworkEvent>,

    /// Identities held by the client. Shared with other endpoints upon connection
    passports: RwLock<Vec<crate::types::Passport>>,

    rooms: watch::Sender<Vec<u128>>,

    connections: RwLock<HashMap<WeakConnectionWrapper, Vec<u128>>>,
}



impl iroh::protocol::ProtocolHandler for Evergreen {
    async fn accept(&self, connection: Connection) -> Result<(), iroh::protocol::AcceptError> {
        self.connections.write().await.insert(WeakConnectionWrapper::from(&connection), Vec::new());


        let res = self.connection_loop(&connection).await;

        self.connections.write().await.remove(&WeakConnectionWrapper::from(&connection));

        Ok(())
    }
}



impl Evergreen {

    pub fn new(endpoint: Endpoint, config: ClientConfig) -> Self {
        todo!()
    }

    async fn send_init_payload(&self, connection: &Connection) -> Result<(), ConnectionFailure> {
        let mut send_init = connection.open_uni().await?;

        let init = wire::InitialPayload{
            passports: self.passports.read().await.clone(),
            other_peers: Vec::new(),
            room_id: self.rooms.borrow().first().copied(),
            data: None,
        };
        
        send_init.write_all(&init.to_bytes()).await?;

        let _ = send_init.finish();

        Ok(())
    }

    async fn get_init_payload(connection: &Connection) -> Result<wire::InitialPayload, ConnectionFailure>  {
        let mut recv_init = connection.accept_uni().await?;

        let init_bytes = recv_init.read_to_end(1024).await?;

        let peer_init_payload = wire::InitialPayload::from_bytes(&init_bytes)?;

        Ok(peer_init_payload)
    }

    pub async fn send_event(&self, event: NetworkEvent) -> Result<(), mpsc::error::SendError<NetworkEvent>> {
        self.event_sender.send(event).await
    }

    pub async fn connection_loop(&self, connection: &Connection) -> Result<(), ConnectionFailure> {
        
        self.send_event(NetworkEvent::ConnectionOpened(connection.remote_id())).await?;

        // if self.blacklist.read().await.contains(&connection.remote_id()) {
        //     return Err(ConnectionFailure::Blacklisted)
        // }

        // send and recv initial payloads
        self.send_init_payload(&connection).await?;

        let peer_init_payload = Evergreen::get_init_payload(&connection).await?;


        let passports_match_identity = peer_init_payload.passports.iter().all(|p| {p.identity().as_bytes() == connection.remote_id().as_bytes()});
        if !passports_match_identity {
            connection.close((0 as u32).into(), "Provided passports do not match remote identity".as_bytes());
            return Ok(())
        }

        let peer = Peer{
            identity: connection.remote_id(),
            name: "DefaultName".into(),
            passports: peer_init_payload.passports,
            dialing_info: None,
        };

        let (request_event, join_approved) = NetworkEvent::join_request(peer.clone()).await;
        self.send_event(request_event).await?;
        if !join_approved.await? {
            connection.close((0 as u32).into(), "Join not approved by external".as_bytes());
            return Ok(())
        }

        self.send_event(NetworkEvent::PeerJoined(peer.clone())).await?;

        loop {

            tokio::select! {

                error = connection.closed() => {
                    return Ok(())
                }

                stream = connection.accept_uni() => {
                    let mut stream = stream?;

                    let bytes = stream.read_to_end(1024).await?;

                    let Ok(packet) = wire::Packet::deserialize(&bytes) else {continue};

                    match packet.inner {
                        wire::PacketType::Update => todo!(),
                        wire::PacketType::Data{bytes} => {
                            self.send_event(NetworkEvent::Packet(peer.clone(), bytes)).await?;
                        },
                    }
                }


            }



            
        }
    }

}



#[derive(Debug, thiserror::Error)] 
pub enum ConnectionFailure {

    // iroh is so convenient because it has three endpoint error types that look almost identical.
    // what's the difference? who cares. 
    #[error(transparent)]
    ConnectingError(#[from] iroh::endpoint::ConnectingError),
    #[error(transparent)]
    ConnectionError(#[from] iroh::endpoint::ConnectionError),
    #[error(transparent)]
    ConnectError(#[from] iroh::endpoint::ConnectError),

    #[error(transparent)]
    WriteError(#[from] iroh::endpoint::WriteError),

    #[error(transparent)]
    ReadToEndError(#[from] iroh::endpoint::ReadToEndError),

    #[error("User is in list of blocked users")]
    Blacklisted,

    #[error(transparent)]
    ParseError(#[from] wire::ParseError),

    #[error("A function failed without further information")]
    Anonymous,

    #[error(transparent)]
    SendError(#[from] mpsc::error::SendError<NetworkEvent>),

    #[error(transparent)]
    RecvError(#[from] oneshot::error::RecvError),
}