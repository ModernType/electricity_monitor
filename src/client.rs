use std::{collections::BTreeMap, net::SocketAddrV4, time::Duration};

use iced::widget::pane_grid::Pane;
use iced_runtime::futures::MaybeSend;

use crate::data::Measurement;


#[derive(Debug, Default, Clone)]
pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> Self {
        Self {
            client: reqwest::ClientBuilder::new()
            .timeout(Duration::from_secs(59))
            .build()
            .unwrap()
        }
    }

    pub fn get_info(&self, ips: Vec<(Pane, SocketAddrV4)>) -> impl Future<Output = BTreeMap<Pane, Option<Measurement>>> + MaybeSend + 'static {
        let client = self.client.clone();
        async move {
            let mut map = BTreeMap::new();
            futures::future::join_all(
                futures::future::join_all(
                    ips.iter().cloned().map(|(p, ip)| {
                        let request = reqwest::Request::new(reqwest::Method::GET, reqwest::Url::parse(&format!("http://{}/data", &ip)).unwrap());
                        futures::future::join(futures::future::ready(p), client.clone().execute(request))
                    })
                ).await
                .into_iter()
                .filter_map(
                    |(p, response)|
                        response.inspect_err(|e| println!("Error getting response: {e}")).ok().map(|response| futures::future::join(futures::future::ready(p), response.text())))
            ).await
            .into_iter()
            .for_each(|(p, body)| {
                match body {
                    Ok(body) => {
                        map.insert(p, crate::data::read_response(&body));
                    },
                    Err(e) => {
                        println!("Error getting body: {e}");
                    }
                }
            });

            map
        }
    }
}
