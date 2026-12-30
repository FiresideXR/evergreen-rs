


use std::sync::{Arc, Mutex};

use iroh::Endpoint;
use tokio_util::sync::CancellationToken;

use crate::client::protocol::Evergreen;

// iroh's router wasn't good enough.

#[derive(Debug, Clone)]
struct Router {

    endpoint: Endpoint,

    internal_task: Arc<tokio_util::task::AbortOnDrop>,

    connection_tasks: Arc<Mutex<tokio::task::JoinSet<()>>>,

    evergreen: Arc<Evergreen>,

}




impl Router {
    pub fn spawn_new(endpoint: Endpoint, evergreen: Evergreen) -> Router {

        let token = CancellationToken::new();

        let internal_task = tokio::spawn(Self::core_loop()).abort_handle();

        Router{
            endpoint,
            internal_task,
            connection_tasks,
        }
    }


    async fn core_loop(tasks: Arc<Mutex<tokio::task::JoinSet<()>>>) {

        loop {




        }
    }
}