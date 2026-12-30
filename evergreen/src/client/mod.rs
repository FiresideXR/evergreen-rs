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

use iroh::protocol::Router;
use iroh::{Endpoint, EndpointAddr};

use tokio::sync::{broadcast, mpsc};
use tokio_util::sync::CancellationToken;

pub mod protocol;
use protocol::{ClientTask, ClientState, SharedState};

mod config;
pub use config::ClientConfig;
pub use config::RoomTransition;

use crate::{discovery::ServerList, network::NetworkEvent, rooms::Room};

const ALPN: &'static str =  "evergreen/0.1.0";

/// 
/// 
/// 
/// 
/// 
/// 
pub struct Client {
    
    token: CancellationToken,

    _task: tokio::task::JoinHandle<Result<(), ()>>,

    shared_state: SharedState,

    send_commands: broadcast::Sender<()>,

    send_new_connection: mpsc::Sender<EndpointAddr>,

    recv_events: mpsc::Receiver<NetworkEvent>
}


impl Client {

    /// Creates a [`Client`] from a [`ClientConfig`](config::ClientConfig) and begins running it. 
    /// 
    /// 
    pub async fn create_and_start(config: ClientConfig) -> Result<Self, iroh::endpoint::BindError> {

        Router

        let endpoint = Endpoint::builder(iroh::endpoint::presets::N0)
            .alpns(vec![ALPN.into()])
            .secret_key(config.identity.clone())
            .bind().await?;

        // Make sure we're actually online
        endpoint.online().await;

        let token = CancellationToken::new();
        // in the case of the loop ending, this token will be dropped and trigger a cancellation
        let loop_token = token.clone().drop_guard(); 

        
        let send_to_connections = broadcast::Sender::new(256);
        let (send_to_client_struct, client_struct_recv) = mpsc::channel::<NetworkEvent>(1024);
        let (send_to_internal, internal_recv) = mpsc::channel::<EndpointAddr>(128);

        let shared_state = ClientState::new_shared(endpoint.clone(), send_to_internal.clone(), send_to_client_struct.clone());

        let client_task = ClientTask {
            endpoint,
            guarded_token: loop_token,
            config,
            new_endpoint_addr: internal_recv,
            send_to_connections: send_to_connections.clone(),
            send_to_client_struct,
            shared_state: shared_state.clone(),
            tasks: tokio::task::JoinSet::new(),
        };

        let handle = client_task.run();

        Ok(
            Client{
                token,
                _task: handle,
                shared_state,
                send_commands: send_to_connections,
                send_new_connection: send_to_internal,
                recv_events: client_struct_recv
            }
        )
    }

    /// This functions takes ownership of a [Client] and then kills it. 
    pub async fn stop_client(self) {
        self.token.cancel();
    }
    
    // TODO: Should this function exist? Should it take ownership?

    /// Waits for the inner client task to be stopped
    pub async fn stopped(&self) {
        // because we added a drop guard to our loop token, 
        // we don't need ownership to know when the task has stopped running 
        self.token.cancelled().await;
    }

    pub async fn connect_to_room(&self, _room: &Room, _server_list: &impl ServerList) { 
        todo!();
    }

    pub async fn connect_to_peers(&self, _room: &Room, peers: &Vec<EndpointAddr>) {

        peers.iter().for_each( |_endpoint| {
            let _ = self.send_commands.send(()); 
        });

        todo!();
    }

    /// Like [get_next_event()](Client::get_next_event), except it runs within a blocking context.
    pub fn blocking_get_next_event(&mut self) -> Option<NetworkEvent> {
        todo!()
    }

    /// Provides the next event on the network, 
    /// unless the interior client loop has failed or stopped, then provides [None]
    pub async fn get_next_event(&mut self) -> Option<NetworkEvent> {
        tokio::select! {
            _ = self.token.cancelled() => {
                None
            },
            maybe_network_event = self.recv_events.recv() => {
                maybe_network_event
            }
        }

    }
}