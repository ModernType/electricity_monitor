use std::{collections::BTreeMap, net::SocketAddrV4};

use iced::widget::pane_grid::Pane;
use iced_runtime::futures::MaybeSend;

use crate::data::Measurement;


#[derive(Debug, Default, Clone)]
pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_info(&self, ips: Vec<(Pane, SocketAddrV4)>) -> impl Future<Output = BTreeMap<Pane, Vec<Measurement>>> + MaybeSend + 'static {
        let client = self.client.clone();
        async move {
            let mut map = BTreeMap::new();
            futures::future::join_all(
                futures::future::join_all(
                    ips.iter().cloned().map(|(p, ip)| {
                        let request = reqwest::Request::new(reqwest::Method::GET, reqwest::Url::parse(&format!("http://{}", &ip)).unwrap());
                        futures::future::join(futures::future::ready(p), client.clone().execute(request))
                    })
                ).await
                .into_iter()
                .filter_map(
                    |(p, response)|
                        response.ok().map(|response| futures::future::join(futures::future::ready(p), response.text())))
            ).await
            .into_iter()
            .for_each(|(p, body)| {
                if let Ok(body) = body {
                    map.insert(p, crate::data::read_from_csv(&body).unwrap());
                }
            });

            map
        }
    }
}
