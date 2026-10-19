use super::support::Result;
use std::{fmt::Write, net::SocketAddr, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tokio_tungstenite::tungstenite::http::Request;

pub async fn upgrade(address: SocketAddr, request: Request<()>) -> Result<(u16, TcpStream)> {
    let mut stream = TcpStream::connect(address).await?;
    let mut text = format!(
        "GET {} HTTP/1.1\r\n",
        request.uri().path_and_query().ok_or("path")?
    );
    for (name, value) in request.headers() {
        write!(text, "{name}: {}\r\n", value.to_str()?)?;
    }
    text.push_str("\r\n");
    stream.write_all(text.as_bytes()).await?;
    let mut response = Vec::new();
    while !response.ends_with(b"\r\n\r\n") {
        if response.len() >= 8192 {
            return Err("upgrade response too large".into());
        }
        response.push(tokio::time::timeout(Duration::from_secs(5), stream.read_u8()).await??);
    }
    let status = std::str::from_utf8(&response)?
        .split_whitespace()
        .nth(1)
        .ok_or("HTTP status")?
        .parse()?;
    Ok((status, stream))
}
