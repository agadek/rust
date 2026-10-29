//! Worked example 03: a zero-copy parser, the classic use of lifetimes.
//!
//! Run it:   cargo run -p step08_lifetimes --example ex03_zero_copy_parsing
//!
//! Parse an HTTP request head into a struct of `&str` slices pointing into
//! the original buffer. Nothing is copied; the parsed request just can't
//! outlive the buffer. This is how fast parsers (httparse, serde's borrowed
//! deserialization, nom) work.

#[derive(Debug)]
struct Request<'buf> {
    method: &'buf str,
    path: &'buf str,
    headers: Vec<(&'buf str, &'buf str)>,
}

#[derive(Debug)]
enum ParseError {
    Empty,
    BadRequestLine,
    BadHeader(usize),
}

fn parse(buf: &str) -> Result<Request<'_>, ParseError> {
    let mut lines = buf.lines();
    let first = lines.next().ok_or(ParseError::Empty)?;
    let mut parts = first.split_whitespace();
    let (Some(method), Some(path), Some(_version)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(ParseError::BadRequestLine);
    };
    let mut headers = Vec::new();
    for (i, line) in lines.enumerate() {
        if line.is_empty() {
            break;
        }
        let (k, v) = line.split_once(':').ok_or(ParseError::BadHeader(i + 2))?;
        headers.push((k.trim(), v.trim()));
    }
    Ok(Request { method, path, headers })
}

impl<'buf> Request<'buf> {
    // Returns a slice of the original buffer, not of `self`.
    fn header(&self, name: &str) -> Option<&'buf str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| *v)
    }
}

fn main() {
    let buffer = String::from("GET /index.html HTTP/1.1\r\nHost: example.com\r\nAccept: */*\r\n\r\nbody");
    let host;
    {
        let req = parse(&buffer).expect("valid request");
        println!("{req:#?}");
        host = req.header("host"); // lives as long as `buffer`, not `req`
    }
    println!("host = {host:?}");
    println!("{:?}", parse("GARBAGE"));
    println!("{:?}", parse("GET / HTTP/1.1\nno colon"));
    println!("{:?}", parse(""));
}
