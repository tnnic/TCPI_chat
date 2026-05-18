use std::io::Write;

fn main() {
    let (username, addr) = parse_cli_args();
    let mut stream = std::net::TcpStream::connect(addr).expect("Failed to connect to server");

    {
        let stream = stream.try_clone().expect("Stream is cloned");
        std::thread::spawn(move || reader_thread_main(stream));
    }

    let input = std::io::stdin();
    loop {
        let mut buf = String::new();
        input.read_line(&mut buf).expect("Read line from stdin");
        buf = buf.trim_end().to_string();

        chat_common::write_message(
            &chat_common::Message {
                sender: username.clone(),
                text: buf,
            },
            &mut stream,
        )
        .expect("Message is send");
    }
}

fn parse_cli_args() -> (String, std::net::SocketAddr) {
    let mut args = std::env::args();
    args.next().unwrap();

    let server_addr = args
        .next()
        .expect("server address must be provided as the first CLI argument")
        .parse::<std::net::SocketAddr>()
        .expect("server addr must be a correct IP:port address");

    let username = args
        .next()
        .expect("username must be provided as the second CLI argument");

    (username, server_addr)
}

fn reader_thread_main(mut stream: std::net::TcpStream) {
    loop {
        const BELL: char = '\x07';
        const ERASE_IN_LINE: &str = "\x1b[0K";

        let chat_common::Message { sender, text } =
            chat_common::read_message(&mut stream).expect("Failed to read message");

        print!("\r{BELL}< {sender}: {text}{ERASE_IN_LINE}\n> ");
        std::io::stdout().flush().expect("Flush stdout");
    }
}
