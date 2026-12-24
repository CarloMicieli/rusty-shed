use super::response::CatalogueResponse;
use crate::catalog::domain::catalogue::{CatalogueLookupError, CatalogueModel, CatalogueSource};
use crate::catalog::domain::railway_model::ProductCode;
use reqwest::{Client, StatusCode};
use std::time::Duration;
use url::Url;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Largest response accepted; the models of the official catalogue take a few KiB.
const MAX_RESPONSE_BYTES: usize = 1024 * 1024;

/// Catalogue made of static JSON files, one for each model.
pub struct HttpCatalogueSource {
    client: Client,
    base_url: Url,
}

impl HttpCatalogueSource {
    pub fn new(base_url: &str) -> Result<Self, CatalogueLookupError> {
        let base_url = Url::parse(base_url)
            .map_err(|e| CatalogueLookupError::unreachable(format!("{base_url}: {e}")))?;
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|e| CatalogueLookupError::internal(e.to_string()))?;

        Ok(Self { client, base_url })
    }

    /// Returns `{base}/{manufacturer}/{product code}.json`, with both encoded.
    fn model_url(
        &self,
        manufacturer_slug: &str,
        product_code: &ProductCode,
    ) -> Result<Url, CatalogueLookupError> {
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .map_err(|()| {
                CatalogueLookupError::unreachable(format!("{} is not a web address", self.base_url))
            })?
            .pop_if_empty()
            .push(manufacturer_slug)
            .push(&format!("{product_code}.json"));
        Ok(url)
    }
}

#[async_trait::async_trait]
impl CatalogueSource for HttpCatalogueSource {
    async fn fetch(
        &self,
        manufacturer_slug: &str,
        product_code: &ProductCode,
    ) -> Result<CatalogueModel, CatalogueLookupError> {
        let url = self.model_url(manufacturer_slug, product_code)?;
        let mut response = self.client.get(url).send().await.map_err(unreachable)?;

        match response.status() {
            StatusCode::NOT_FOUND => return Err(CatalogueLookupError::NotFound),
            status if !status.is_success() => {
                return Err(CatalogueLookupError::unreachable(format!(
                    "the server answered {status}"
                )));
            }
            _ => {}
        }

        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(CatalogueLookupError::invalid_response("too large"));
            }
            body.extend_from_slice(&chunk);
        }

        serde_json::from_slice::<CatalogueResponse>(&body)
            .map_err(|e| CatalogueLookupError::invalid_response(e.to_string()))?
            .try_into()
    }
}

fn unreachable(error: reqwest::Error) -> CatalogueLookupError {
    CatalogueLookupError::unreachable(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    const MODEL: &str = r#"{
        "manufacturer": { "id": "trn:manufacturer:acme", "name": "ACME" },
        "railwayCompanies": [],
        "railwayModel": {
            "manufacturerId": "trn:manufacturer:acme",
            "productCode": "0470 (1)",
            "description": { "en": "Coach" },
            "scale": "H0",
            "epoch": "IV",
            "category": "PASSENGER_CARS",
            "powerMethod": "DC"
        }
    }"#;

    /// Answers a single request, returning its first line.
    fn serve(status: &str, body: String) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let status = status.to_string();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut request = String::new();
            reader.read_line(&mut request).expect("request line");
            let mut header = String::new();
            while reader.read_line(&mut header).expect("header") > 2 {
                header.clear();
            }
            // The client may hang up early on a response that is too large
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            request
        });
        (format!("http://{address}/models"), handle)
    }

    async fn fetch(base_url: &str) -> Result<CatalogueModel, CatalogueLookupError> {
        let product_code = ProductCode::try_from("0470 (1)").expect("product code");
        HttpCatalogueSource::new(base_url)?
            .fetch("acme", &product_code)
            .await
    }

    #[test]
    fn it_should_append_encoded_segments_to_the_model_url() {
        let product_code = ProductCode::try_from("a/b?c#d %").expect("product code");
        for base in ["https://example.com/models", "https://example.com/models/"] {
            let url = HttpCatalogueSource::new(base)
                .and_then(|source| source.model_url("acme", &product_code))
                .expect("url");

            assert_eq!(
                url.as_str(),
                "https://example.com/models/acme/a%2Fb%3Fc%23d%20%25.json"
            );
        }
    }

    #[tokio::test]
    async fn it_should_fetch_a_model() {
        let (base_url, server) = serve("200 OK", MODEL.to_string());

        let model = fetch(&base_url).await.expect("model should be found");

        assert_eq!(model.product_code.to_string(), "0470 (1)");
        let request = server.join().expect("server");
        assert!(
            request.starts_with("GET /models/acme/0470%20(1).json "),
            "{request}"
        );
    }

    #[tokio::test]
    async fn it_should_report_a_missing_model_as_not_found() {
        let (base_url, _server) = serve("404 Not Found", "<html></html>".to_string());

        assert_eq!(fetch(&base_url).await, Err(CatalogueLookupError::NotFound));
    }

    #[tokio::test]
    async fn it_should_report_a_server_failure_as_unreachable() {
        let (base_url, _server) = serve("500 Internal Server Error", String::new());

        assert!(matches!(
            fetch(&base_url).await,
            Err(CatalogueLookupError::Unreachable { .. })
        ));
    }

    #[tokio::test]
    async fn it_should_report_a_refused_connection_as_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let base_url = format!("http://{}", listener.local_addr().expect("address"));
        drop(listener);

        assert!(matches!(
            fetch(&base_url).await,
            Err(CatalogueLookupError::Unreachable { .. })
        ));
    }

    #[tokio::test]
    async fn it_should_report_malformed_and_oversized_responses_as_invalid() {
        for body in ["{ nope".to_string(), " ".repeat(MAX_RESPONSE_BYTES + 1)] {
            let (base_url, _server) = serve("200 OK", body);

            assert!(matches!(
                fetch(&base_url).await,
                Err(CatalogueLookupError::InvalidResponse { .. })
            ));
        }
    }
}
