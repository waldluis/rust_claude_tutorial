#![allow(unused)] // remove once you start

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufStream};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

type Store = HashMap<String, i64>;
type Db = Arc<Mutex<Store>>;

pub fn execute(command: &str, store: &mut Store) -> String {
    todo!()
}

async fn handle(stream: TcpStream, db: Db) -> io::Result<()> {
    todo!()
}

pub async fn serve(listener: TcpListener, shutdown: oneshot::Receiver<()>) -> io::Result<()> {
    todo!()
}

pub struct Client {
    stream: BufStream<TcpStream>,
}

impl Client {
    pub async fn connect(addr: SocketAddr) -> io::Result<Self> {
        todo!()
    }

    pub async fn request(&mut self, command: &str) -> io::Result<String> {
        todo!()
    }
}

pub async fn part1(input: &str) -> io::Result<i64> {
    todo!()
}

pub async fn part2(input: &str) -> io::Result<i64> {
    todo!()
}
