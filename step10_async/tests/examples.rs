use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;

use step10_async::*;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::timeout;

const EXAMPLE: &str = "\
c1 SET fuel 40
c2 INCR ore 5
c1 INCR fuel 2
c2 GET fuel
c3 GET gold
c3 INCR ore 6
c1 GET ore
c2 DEL ore
c2 GET ore
";

const LIMIT: Duration = Duration::from_secs(5);

async fn start() -> (
    SocketAddr,
    oneshot::Sender<()>,
    JoinHandle<std::io::Result<()>>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel();
    (addr, stop, tokio::spawn(serve(listener, stopped)))
}

#[test]
fn executes_commands() {
    let mut store = HashMap::new();
    for (command, reply) in [
        ("GET a", "NIL"),
        ("SET a 5", "OK"),
        ("GET a", "VALUE 5"),
        ("INCR a -7", "VALUE -2"),
        ("INCR b 3", "VALUE 3"),
        ("DEL a", "OK"),
        ("DEL a", "NIL"),
        ("SET a", "ERR"),
        ("SET a x", "ERR"),
        ("FLY a", "ERR"),
        ("", "ERR"),
    ] {
        assert_eq!(execute(command, &mut store), reply, "{command:?}");
    }
}

#[tokio::test]
async fn serves_clients_side_by_side() {
    let (addr, _stop, _server) = start().await;
    let test = async {
        let mut a = Client::connect(addr).await.unwrap();
        let mut b = Client::connect(addr).await.unwrap();
        // `a` stays connected and silent while `b` is served.
        assert_eq!(b.request("SET x 1").await.unwrap(), "OK");
        assert_eq!(a.request("GET x").await.unwrap(), "VALUE 1");
        drop(b);
        assert_eq!(a.request("INCR x 1").await.unwrap(), "VALUE 2");
    };
    timeout(LIMIT, test).await.expect("server blocks");
}

#[tokio::test]
async fn stops_on_shutdown() {
    let (addr, stop, server) = start().await;
    let mut client = Client::connect(addr).await.unwrap();
    client.request("SET x 1").await.unwrap();
    stop.send(()).unwrap();
    let result = timeout(LIMIT, server).await.expect("server keeps running");
    assert!(result.unwrap().is_ok());
    assert!(Client::connect(addr).await.is_err());
}

#[tokio::test]
async fn example_part1() {
    assert_eq!(part1(EXAMPLE).await.unwrap(), 53);
}

#[tokio::test]
async fn example_part2() {
    assert_eq!(part2(EXAMPLE).await.unwrap(), 11);
}
