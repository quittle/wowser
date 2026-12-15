pub mod async_net;
mod dns;
mod http;
mod network_resource_manager;
mod stream;
mod url;

pub const NETWORK_BUFFER_SIZE: usize = 512;

pub use async_net::*;
pub use dns::{build_resolve_bytes, resolve_domain_name_to_ip};
pub use http::{
    HttpHeader, HttpHeaderMap, HttpRequest, HttpRequestError, HttpResponse, HttpResult, HttpStatus,
    Result,
};
pub use network_resource_manager::*;
pub use stream::AsyncTcpStream;
pub use url::{Url, UrlHost, UrlProtocol};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(miri, ignore)]
    pub fn head_example_com() {
        let request = HttpRequest::new(Url::new(
            UrlProtocol::Http,
            UrlHost::DomainName("example.com".to_string()),
            80,
            "",
            "",
            "",
        ));
        let response = futures::executor::block_on(request.head()).expect("request failed");
        assert_example_com_prelude(&response);
        assert_eq!(response.headers.get("transfer-encoding"), None);
        assert_eq!(Vec::new() as Vec<u8>, response.body);
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    pub fn get_example_com() {
        let request = HttpRequest::new(Url::new(
            UrlProtocol::Http,
            UrlHost::DomainName("example.com".to_string()),
            80,
            "",
            "",
            "",
        ));
        let response = futures::executor::block_on(request.get()).expect("request failed");

        assert_eq!(
            response.headers.get("transfer-encoding"),
            Some("chunked".into())
        );

        assert_example_com_prelude(&response);
        assert_eq!(577, response.body.len());
        let body = std::str::from_utf8(&response.body).expect("Invalid reponse body");
        assert!(body.contains("<title>Example Domain</title>"));
        assert_eq!(include_str!("test_data/example_com.html"), body);
    }

    fn assert_example_com_prelude(response: &HttpResponse) {
        assert_eq!(
            response.status,
            HttpStatus {
                http_version: "HTTP/1.1".to_string(),
                status_code: 200,
                reason_phrase: "OK".to_string(),
            }
        );

        assert_eq!(
            response.headers.get("content-type"),
            Some("text/html; charset=utf-8".into())
        );
        assert_eq!(response.headers.get("server"), Some("cloudflare".into()));
        assert_eq!(response.headers.get("allow"), Some("GET, HEAD".into()));
        assert_eq!(response.headers.get("accept-ranges"), Some("bytes".into()));
        assert_eq!(
            response.headers.get("alt-svc"),
            Some("h3=\":443\"; ma=86400".into())
        );

        assert!(response.headers.get("date").is_some());
        assert!(response.headers.get("last-modified").is_some());
        assert!(response.headers.get("age").is_some());
        assert!(response.headers.get("cf-ray").is_some());
        assert!(response.headers.get("cf-cache-status").is_some());

        assert_eq!(response.headers.get("content-length"), None);
        assert_eq!(response.headers.get("expires"), None);
        assert_eq!(response.headers.get("etag"), None);
        assert_eq!(response.headers.get("cache-control"), None);
        assert_eq!(response.headers.get("vary"), None);
    }
}
