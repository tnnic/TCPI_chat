use std::{
    collections::HashMap,
    net::TcpStream,
    sync::{Arc, RwLock},
};

const MESSAGE_CHANNEL_SIZE: usize = 256;

struct Config {
    addr: std::net::SocketAddr,
}

fn main() {
    run_server(&Config {
        addr: "0.0.0.0:4242".parse().unwrap(),
    })
    .expect("Server failed");
}

fn run_server(cfg: &Config) -> std::io::Result<()> {
    let listener = std::net::TcpListener::bind(cfg.addr)?;
    let (sender, receiver) = std::sync::mpsc::sync_channel(MESSAGE_CHANNEL_SIZE);

    let clients: ClientMap = Arc::new(RwLock::new(HashMap::new()));

    {
        let clients = clients.clone();
        std::thread::spawn(move || {
            if let Err(err) = broadcast_thread_main(&receiver, &clients) {
                eprintln!("Broadcast thread failed: {err:?}");
            }
        });
    }

    loop {
        let (stream, addr) = listener.accept()?;
        eprintln!("New client connected {addr}");

        clients
            .write()
            .expect("Lock is not poisoned")
            .insert(addr, stream.try_clone()?);

        let sender = sender.clone();
        let clients = clients.clone();

        std::thread::spawn(move || {
            match reader_thread_main(stream, &sender) {
                Ok(()) => {
                    eprintln!("Reader thread finished because connection is over");
                }
                Err(err)
                    if [
                        std::io::ErrorKind::UnexpectedEof,
                        std::io::ErrorKind::ConnectionReset,
                    ]
                    .contains(&err.kind()) =>
                {
                    eprintln!("Reader thread finished because connection is over (EOF)");
                }
                Err(err) => {
                    eprintln!("Reader thread failed: {err:?}");
                }
            }
            eprintln!("Disconnect from {addr}");
            clients.write().expect("Lock is not poisoned").remove(&addr);
        });
    }
}

fn reader_thread_main(
    mut stream: TcpStream,
    sender: &std::sync::mpsc::SyncSender<chat_common::Message>,
) -> std::io::Result<()> {
    loop {
        let msg = chat_common::read_message(&mut stream)?;

        if let Ok(peer) = stream.peer_addr() {
            eprintln!(
                "Message received from {}({}): {}",
                msg.sender, peer, msg.text
            );
        } else {
            eprintln!("Message received from {}: {}", msg.sender, msg.text);
        }

        if sender.send(msg).is_err() {
            eprintln!(
                "Read thread failed to submit a message to channel, this thread will be terminated"
            );
            return Err(std::io::ErrorKind::OutOfMemory.into());
        }
    }
}

type ClientMap = Arc<RwLock<HashMap<std::net::SocketAddr, std::net::TcpStream>>>;

fn broadcast_thread_main(
    receiver: &std::sync::mpsc::Receiver<chat_common::Message>,
    clients: &ClientMap,
) -> std::io::Result<()> {
    loop {
        let msg = receiver.recv().map_err(|_| {
            eprintln!(
                "Failed to receive a message in broadcast thread, the thread will be terminated"
            );
            std::io::ErrorKind::Other
        })?;

        eprintln!("Broadcasting message {}: {}", msg.sender, msg.text);

        for (addr, mut stream) in clients.write().expect("Lock is not poisoned").iter_mut() {
            eprintln!("Sending message {}: {} to {}", msg.sender, msg.text, addr);
            chat_common::write_message(&msg.clone(), &mut stream)?;
        }
    }
}
