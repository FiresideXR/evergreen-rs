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

use futures::FutureExt;
use iroh::{Endpoint, EndpointAddr};

use tokio::{sync::{broadcast, mpsc}, task::JoinHandle};
use tokio_util::sync::{CancellationToken, DropGuard};

use std::sync::Arc;

mod sync;
pub mod config;

use crate::{discovery::ServerList, network::NetworkEvent, rooms::Room};

const ALPN: &'static str =  "evergreen/0.1.0";


use config::ClientConfig;

/// 
/// 
/// 
/// 
/// 
/// 
pub struct Client {
    
    token: CancellationToken,

    task: tokio::task::JoinHandle<()>,

    //shared_state: Arc<sync::ClientSharedState>,

    send_commands: broadcast::Sender<()>,

    recv_events: mpsc::Receiver<NetworkEvent>
}


impl Client {

    /// Creates a [`Client`] from a [`ClientConfig`](config::ClientConfig) and begins running it. 
    /// 
    /// 
    pub async fn create_and_start(config: ClientConfig) -> Result<Self, iroh::endpoint::BindError> {

        let endpoint = Endpoint::builder(iroh::endpoint::presets::N0)
            .alpns(vec![ALPN.into()])
            .secret_key(config.identity.clone())
            .bind().await?;

        // Make sure we're actually online
        endpoint.online().await;

        let token = CancellationToken::new();
        let loop_token = token.clone().drop_guard();

        let (broadcast_send, task_recv) = broadcast::channel(256);
        let (task_send, handle_recv) = mpsc::channel::<NetworkEvent>(1024);

        let handle = tokio::spawn(async move  {
            client_loop(endpoint, loop_token,  config,  task_recv, task_send).await
        });
        
        Ok(
            Client{
                token,
                task: handle,
                send_commands: broadcast_send,
                recv_events: handle_recv
            }
        )
    }
    /// This functions takes ownership of a [Client] and then kills it. 
    pub async fn stop_client(self) {
        self.token.cancel();
    }  

    pub async fn stopped(&self) {
        self.token.cancelled().await;
    }

    pub async fn connect_to_room(&self, _room: &Room, _server_list: &impl ServerList) { 
        todo!();
    }

    pub async fn connect_to_peers(&self, _room: &Room, peers: &Vec<EndpointAddr>) {

        peers.iter().for_each(|endpoint| {let _ = self.send_commands.send(()); });

        todo!();
    }

    /// Like [get_next_event()](Client::get_next_event), except it runs within a blocking context.
    pub fn blocking_get_next_event(&mut self) -> Option<NetworkEvent> {
        todo!()
    }

    /// Provides the next event on the network, unless the interior client loop has failed or stopped, then provides [None]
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



async fn client_loop(endpoint: iroh::Endpoint, guarded_token: DropGuard, config: ClientConfig, _broadcast_recv: broadcast::Receiver<()>, _send_updates: mpsc::Sender<NetworkEvent>) {

    let (send_updates, _recv_updates) = tokio::sync::mpsc::channel::<()>(1024);
    
    let state: sync::SharedState = Arc::new(sync::ClientState::new(Vec::new(), Vec::new(), send_updates));

    let task_handles: Vec<JoinHandle<()>> = Vec::with_capacity(32);


    loop {
        tokio::select! {
    
            _ = guarded_token.token().cancelled() => {
                for task in task_handles {
                    task.abort();
                }
                break;
            }
    
            maybe_incoming = endpoint.accept() => {
                let incoming = match maybe_incoming {
                    None => {return},
                    Some(incoming) => incoming,
                };
    
                let _task = sync::spawn_connection_loop(incoming, state.clone());
                
            } 
        }
    }
}




async fn handle_maybe_incoming(_maybe_incoming: Option<iroh::endpoint::Incoming>, _blocklist: &tokio::sync::RwLock<Vec<iroh::EndpointId>>) -> iroh::endpoint::Incoming {
    todo!()
}