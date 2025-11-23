use crate::models::api_input::{ApiFeedItem, GraphQLResponse};
use reqwest::header::{
    HeaderMap, ACCEPT, CONTENT_TYPE,
};
use reqwest::Error;
use serde::Serialize;

const DIGITEC_URL: &str = "https://www.digitec.ch/api/graphql/get-social-shoppings";
const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36";

#[derive(Serialize, Debug, Clone)]
struct GraphQLRequest {
    #[serde(rename = "operationName")]
    operation_name: &'static str,
    variables: Variables,
    query: &'static str,
}

#[derive(Serialize, Debug, Clone)]
struct Variables {
    take: i32,
    latest: Option<String>,
}

const GRAPHQL_QUERY: &str = r#"query GET_SOCIAL_SHOPPINGS($take: Int, $latest: String) {
  socialShopping(take: $take, latest: $latest) {
    latestTransactionTimeStamp
    items {
      id
      userName
      cityName
      dateTime
      imageUrl
      brandName
      fullProductName
      displayPrice {
        amountInclusive
        amountExclusive
        currency
      }
      oAuthProviderName
      targetUserName
      quote
      voteTypeId
      productTypeName
      socialShoppingTransactionTypeId
      url
      rating
      searchString
    }
  }
}"#;

fn create_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, "*/*".parse().unwrap());
    headers.insert(CONTENT_TYPE, "application/json".parse().unwrap());
    // Apollo Server CSRF prevention allows either a non-simple content-type
    // or specific Apollo headers. We keep application/json and add the
    // operation name header to be explicit.
    headers.insert(
        "x-apollo-operation-name",
        "GET_SOCIAL_SHOPPINGS".parse().unwrap(),
    );
    headers.insert("apollo-require-preflight", "true".parse().unwrap());
    headers
}

fn create_client(headers: HeaderMap) -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .default_headers(headers)
        .use_rustls_tls()
        .timeout(std::time::Duration::from_secs(10))
        .build()
}

pub async fn fetch_feed_items() -> Result<Vec<ApiFeedItem>, Error> {
    let headers = create_headers();
    let client = create_client(headers).map_err(|e| {
        error!("Error creating HTTP client: {:?}", e);
        e
    })?;

    let request_payload = GraphQLRequest {
        operation_name: "GET_SOCIAL_SHOPPINGS",
        variables: Variables {
            take: 10,
            latest: None,
        },
        query: GRAPHQL_QUERY,
    };

    let response = client
        .post(DIGITEC_URL)
        .json(&[request_payload])
        .send()
        .await?;

    if let Err(e) = response.error_for_status_ref() {
        let status = response.status();
        let raw_body = response.text().await.unwrap_or_default();
        warn!(
            "HTTP error from Digitec GraphQL: status={} body={}",
            status, raw_body
        );
        return Err(e);
    }

    let raw_body = response.text().await?;

    trace!("Raw Response Body: {:?}", raw_body);

    let response_vec: Vec<GraphQLResponse> = match serde_json::from_str(&raw_body) {
        Ok(parsed) => parsed,
        Err(e) => {
            warn!("JSON Parsing Error: {:?}", e);
            warn!("Response Body: {:?}", raw_body);
            panic!("Failed to parse GraphQL JSON: {:?}", e);
        }
    };

    Ok(response_vec
        .into_iter()
        .next()
        .map(|resp| resp.into_items().clone())
        .unwrap_or_default())
}
