use crate::core::domain::Currency;
use crate::core::domain::domain_error::{DomainError, ExchangeRateFailure};
use crate::purchases::domain::{ExchangeRate, ExchangeRateProvider};
use chrono::{Days, NaiveDate};
use reqwest::{Client, StatusCode};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use serde::Deserialize;
use std::time::Duration;

const PROVIDER: &str = "FRANKFURTER";
const BASE_URL: &str = "https://api.frankfurter.dev";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Largest response accepted; a rate takes less than 100 bytes.
const MAX_RESPONSE_BYTES: usize = 16 * 1024;

/// How far back the last published rate can be: enough for any weekend and holidays.
const MAX_AGE: Days = Days::new(10);

/// Exchange rates of the European Central Bank and other institutions, from <https://frankfurter.dev>.
///
/// Only the two currencies and the day are sent.
pub struct FrankfurterRates {
    client: Client,
    base_url: String,
}

#[derive(Debug, Deserialize)]
struct RateResponse {
    date: NaiveDate,
    base: String,
    quote: String,
    rate: f64,
}

impl FrankfurterRates {
    pub fn new() -> Result<Self, DomainError> {
        // Lets the end-to-end tests run without the network
        #[cfg(debug_assertions)]
        if let Ok(base_url) = std::env::var("RUSTY_SHED_EXCHANGE_RATE_URL") {
            return Self::with_base_url(&base_url);
        }
        Self::with_base_url(BASE_URL)
    }

    fn with_base_url(base_url: &str) -> Result<Self, DomainError> {
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|error| DomainError::infrastructure(error.to_string()))?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }
}

#[async_trait::async_trait]
impl ExchangeRateProvider for FrankfurterRates {
    async fn rate(
        &self,
        base: Currency,
        quote: Currency,
        date: NaiveDate,
    ) -> Result<ExchangeRate, DomainError> {
        let url = format!(
            "{}/v2/rate/{}/{}?date={date}",
            self.base_url,
            base.to_code(),
            quote.to_code()
        );
        let mut response = self.client.get(url).send().await.map_err(unreachable)?;
        match response.status() {
            StatusCode::NOT_FOUND => {
                return Err(DomainError::exchange_rate(
                    ExchangeRateFailure::NoRate,
                    format!("{} to {} on {date}", base.to_code(), quote.to_code()),
                ));
            }
            status if !status.is_success() => {
                return Err(DomainError::exchange_rate(
                    ExchangeRateFailure::Unreachable,
                    format!("the server answered {status}"),
                ));
            }
            _ => {}
        }

        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
            if body.len() + chunk.len() > MAX_RESPONSE_BYTES {
                return Err(invalid("too large"));
            }
            body.extend_from_slice(&chunk);
        }
        let answer: RateResponse =
            serde_json::from_slice(&body).map_err(|error| invalid(error.to_string()))?;
        check(answer, base, quote, date)
    }
}

/// Accepts only the rate that was asked for: a wrong one would be kept forever.
fn check(
    answer: RateResponse,
    base: Currency,
    quote: Currency,
    date: NaiveDate,
) -> Result<ExchangeRate, DomainError> {
    if answer.base != base.to_code() || answer.quote != quote.to_code() {
        return Err(invalid("other currencies"));
    }
    let rate = Decimal::from_f64(answer.rate)
        .filter(|rate| *rate > Decimal::ZERO)
        .ok_or_else(|| invalid("not a rate"))?;
    if answer.date > date {
        return Err(invalid("a later day"));
    }
    if answer
        .date
        .checked_add_days(MAX_AGE)
        .is_none_or(|limit| limit < date)
    {
        return Err(DomainError::exchange_rate(
            ExchangeRateFailure::NoRate,
            format!("the last rate before {date} is of {}", answer.date),
        ));
    }
    Ok(ExchangeRate {
        base,
        quote,
        rate,
        date: answer.date,
        provider: PROVIDER.to_string(),
    })
}

fn unreachable(error: reqwest::Error) -> DomainError {
    DomainError::exchange_rate(ExchangeRateFailure::Unreachable, error.to_string())
}

fn invalid(message: impl Into<String>) -> DomainError {
    DomainError::exchange_rate(ExchangeRateFailure::InvalidResponse, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use rust_decimal_macros::dec;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    /// Answers a single request, returning its first line.
    fn serve(status: &'static str, body: &'static str) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut request = String::new();
            reader.read_line(&mut request).expect("request line");
            let mut header = String::new();
            while reader.read_line(&mut header).expect("header") > 2 {
                header.clear();
            }
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .expect("answer");
            request
        });
        (format!("http://{address}/"), handle)
    }

    async fn ask(base_url: &str) -> Result<ExchangeRate, DomainError> {
        FrankfurterRates::with_base_url(base_url)?
            .rate(
                Currency::USD,
                Currency::EUR,
                "2026-01-18".parse().expect("valid date"),
            )
            .await
    }

    #[tokio::test]
    async fn it_should_read_the_last_rate_before_a_weekend() {
        let (url, request) = serve(
            "200 OK",
            r#"{"date":"2026-01-16","base":"USD","quote":"EUR","rate":0.0054407}"#,
        );

        let rate = ask(&url).await.expect("a rate");

        assert_eq!(rate.rate, dec!(0.0054407));
        assert_eq!(rate.date.to_string(), "2026-01-16");
        assert_eq!(rate.provider, "FRANKFURTER");
        assert_eq!(
            request.join().expect("request").trim(),
            "GET /v2/rate/USD/EUR?date=2026-01-18 HTTP/1.1"
        );
    }

    #[rstest]
    #[case("404 Not Found", "{}", ExchangeRateFailure::NoRate)]
    #[case("500 Internal Server Error", "", ExchangeRateFailure::Unreachable)]
    #[case("200 OK", "<html>", ExchangeRateFailure::InvalidResponse)]
    #[case(
        "200 OK",
        r#"{"date":"2026-01-16","base":"GBP","quote":"EUR","rate":0.8}"#,
        ExchangeRateFailure::InvalidResponse
    )]
    #[case(
        "200 OK",
        r#"{"date":"2026-01-16","base":"USD","quote":"EUR","rate":0}"#,
        ExchangeRateFailure::InvalidResponse
    )]
    #[case(
        "200 OK",
        r#"{"date":"2026-01-19","base":"USD","quote":"EUR","rate":0.8}"#,
        ExchangeRateFailure::InvalidResponse
    )]
    #[case(
        "200 OK",
        r#"{"date":"2025-12-01","base":"USD","quote":"EUR","rate":0.8}"#,
        ExchangeRateFailure::NoRate
    )]
    #[tokio::test]
    async fn it_should_refuse_other_answers(
        #[case] status: &'static str,
        #[case] body: &'static str,
        #[case] expected: ExchangeRateFailure,
    ) {
        let (url, _request) = serve(status, body);
        let Err(DomainError::ExchangeRateUnavailable { reason, .. }) = ask(&url).await else {
            panic!("the answer should be refused");
        };
        assert_eq!(reason, expected);
    }

    #[tokio::test]
    async fn it_should_report_a_missing_connection() {
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .expect("address")
            .port();
        let result = ask(&format!("http://127.0.0.1:{port}")).await;
        assert!(matches!(
            result,
            Err(DomainError::ExchangeRateUnavailable {
                reason: ExchangeRateFailure::Unreachable,
                ..
            })
        ));
    }
}
