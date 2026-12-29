#![cfg(feature = "proxy")]

use std::env;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

// A test binary of its own, as the environment is shared by the whole process.
#[test]
fn upper_case_proxy_variables() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut buf = [0; 1024];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n");
        }
    });
    for name in [
        "http_proxy",
        "https_proxy",
        "HTTPS_PROXY",
        "all_proxy",
        "ALL_PROXY",
    ] {
        env::remove_var(name);
    }

    for name in ["HTTPS_PROXY", "ALL_PROXY", "all_proxy"] {
        env::set_var(name, &proxy);
        let result = minreq::get("https://127.0.0.1:1/").with_timeout(3).send();
        env::remove_var(name);
        assert!(
            matches!(result, Err(minreq::Error::InvalidProxyCreds)),
            "{}: {:?}",
            name,
            result
        );
    }
}
