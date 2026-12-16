//! Book 3, chapter 1: the smallest pieces of HTTP, by hand, so the libraries in the rest of the book aren't magic.

// ANCHOR: request
/// The first line of an HTTP/1.1 request: `GET /products?page=2 HTTP/1.1`.
#[derive(Debug, PartialEq, Eq)]
pub struct RequestLine<'a> {
    pub method: &'a str,
    pub target: &'a str,
    pub version: &'a str,
}

/// Splits a request line into its three parts, or None if it isn't one.
pub fn parse_request_line(line: &str) -> Option<RequestLine<'_>> {
    let mut parts = line.trim_end_matches("\r\n").split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some()
        || !version.starts_with("HTTP/")
        || method.is_empty()
        || !target.starts_with('/')
    {
        return None;
    }
    Some(RequestLine {
        method,
        target,
        version,
    })
}
// ANCHOR_END: request

// ANCHOR: response
/// A whole HTTP/1.1 response as bytes: status line, headers, a blank line, then the body.
pub fn response(status: u16, reason: &str, content_type: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status} {reason}\r\n\
         content-type: {content_type}\r\n\
         content-length: {}\r\n\
         connection: close\r\n\
         \r\n\
         {body}",
        body.len() // in bytes, not characters: "₱" is three bytes
    )
    .into_bytes()
}
// ANCHOR_END: response

/// What all three servers answer at `/`: the shop's name, as JSON.
pub const HELLO_JSON: &str = r#"{"shop":"Kape't Tinapay","message":"Back office is open"}"#;

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn request_lines_are_split_or_refused() {
        assert_eq!(
            parse_request_line("GET /products?page=2 HTTP/1.1\r\n"),
            Some(RequestLine {
                method: "GET",
                target: "/products?page=2",
                version: "HTTP/1.1"
            })
        );
        assert_eq!(parse_request_line("GET /products"), None); // no version
        assert_eq!(parse_request_line("hello there friend"), None);
    }

    #[test]
    fn content_length_counts_bytes() {
        let bytes = response(200, "OK", "text/plain; charset=utf-8", "₱150");
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("content-length: 6\r\n")); // ₱ is 3 bytes in UTF-8, plus "150"
        assert!(text.ends_with("\r\n\r\n₱150"));
    }
    // ANCHOR_END: tests
}
