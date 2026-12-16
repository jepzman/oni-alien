//! An HTTP server written by hand on a Tokio socket: read the request, write the response bytes.
// ANCHOR: by_hand
use book3_ch01::{HELLO_JSON, parse_request_line, response};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3001").await?;
    println!("listening on http://127.0.0.1:3001");
    loop {
        let (socket, _peer) = listener.accept().await?;
        tokio::spawn(async move {
            let (read, mut write) = socket.into_split();
            let mut lines = BufReader::new(read).lines();
            let first = lines.next_line().await.ok().flatten().unwrap_or_default();
            while let Ok(Some(header)) = lines.next_line().await {
                if header.is_empty() {
                    break; // the blank line ends the headers; this server ignores bodies
                }
            }
            let reply = match parse_request_line(&first) {
                Some(r) if r.method == "GET" && r.target == "/" => {
                    response(200, "OK", "application/json", HELLO_JSON)
                }
                Some(_) => response(
                    404,
                    "Not Found",
                    "text/plain; charset=utf-8",
                    "no such page\n",
                ),
                None => response(
                    400,
                    "Bad Request",
                    "text/plain; charset=utf-8",
                    "not HTTP\n",
                ),
            };
            let _ = write.write_all(&reply).await;
        });
    }
}
// ANCHOR_END: by_hand
