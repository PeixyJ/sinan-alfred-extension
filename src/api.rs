use reqwest::Client;
//获取Sinan书签
use crate::result::SinanResp;
pub async fn get_sinan_bookmarks(
    api_key: &str,
    api_server: &str,
    search: &str,
) -> Option<SinanResp> {
    let client = Client::new();
    let url = format!("{}/api/api/bookmarks", api_server);
    // 1. 发送请求并处理网络错误（转换为 Option<Response>）
    let response = client
        .get(url)
        .query(&[("api_key", api_key), ("search", search)])
        .header("X-Access-Key", api_key)
        .send()
        .await;
    let response = match response {
        Ok(resp) => resp, // 成功 → 继续处理响应
        Err(message) => {
            println!("{}", message);
            return None;
        }
    };
    let response = response.text().await;
    let response = match response {
        Ok(text) => {
            text
        } // 成功 → 继续处理响应文本
        Err(message) => {
            println!("{}", message);
            return None; // 失败 → 返回 None
        }
    };

    let response = serde_json::from_str::<SinanResp>(&response);
    match response {
        Ok(json) => Some(json), // 成功 → 返回解析后的 JSON
        Err(message) => {
            println!("{}", message);
            None // 失败 → 返回 None
        }
    }
}
