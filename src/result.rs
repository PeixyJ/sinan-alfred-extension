// YApi QuickType插件生成，具体参考文档:https://plugins.jetbrains.com/plugin/18847-yapi-quicktype/documentation

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct SinanResp {
    #[serde(rename = "date")]
    date: i64,

    #[serde(rename = "code")]
    code: i64,

    #[serde(rename = "flag")]
    flag: bool,

    #[serde(rename = "data")]
    pub data: Vec<Bookmark>,

    #[serde(rename = "description")]
    description: String,

    #[serde(rename = "message")]
    message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Bookmark {
    #[serde(rename = "star")]
    pub star: bool,

    #[serde(rename = "namespaceId")]
    pub namespace_id: Option<String>,

    #[serde(rename = "num")]
    pub num: i64,

    #[serde(rename = "name")]
    pub(crate) name: String,

    #[serde(rename = "icon")]
    pub icon: Option<String>,

    #[serde(rename = "description")]
    pub description: Option<String>,

    #[serde(rename = "id")]
    pub(crate) id: String,

    #[serde(rename = "url")]
    pub url: String,

    #[serde(rename = "tags")]
    pub tags: Option<Vec<Tag>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Tag {
    #[serde(rename = "color")]
    color: String,

    #[serde(rename = "createTime")]
    create_time: String,

    #[serde(rename = "name")]
    name: String,

    #[serde(rename = "description")]
    description: String,

    #[serde(rename = "updateTime")]
    update_time: String,

    #[serde(rename = "id")]
    id: String,

    #[serde(rename = "sort")]
    sort: i64,
}
