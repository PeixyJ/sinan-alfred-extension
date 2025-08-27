use crate::result::Bookmark;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct AlfredResultItems {
    items: Vec<AlfredResultItem>,
}

impl AlfredResultItems {
    pub fn new() -> Self {
        AlfredResultItems { items: Vec::new() }
    }
    pub fn add_item(&mut self, item: AlfredResultItem) {
        self.items.push(item);
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&self).unwrap()
    }
}
#[derive(Serialize, Deserialize)]
pub struct AlfredResultItem {
    #[serde(skip_serializing_if = "String::is_empty")]
    uid: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    subtitle: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    arg: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    autocomplete: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    quicklookurl: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mods: Option<HashMap<String, Mod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    valid: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct Mod {
    valid: Option<bool>,
    arg: Option<String>,
    subtitle: Option<String>,
}

impl Mod {
    pub fn new() -> Self {
        Mod {
            valid: None,
            arg: None,
            subtitle: None,
        }
    }
    pub fn valid(mut self, valid: bool) -> Self {
        self.valid = Some(valid);
        self
    }
    pub fn arg(mut self, arg: String) -> Self {
        self.arg = Some(arg);
        self
    }
    pub fn subtitle(mut self, subtitle: String) -> Self {
        self.subtitle = Some(subtitle);
        self
    }
    pub fn build(self) -> Result<Mod, &'static str> {
        Ok(Mod {
            valid: self.valid,
            arg: self.arg,
            subtitle: self.subtitle,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub struct Text {
    copy: Option<String>,
    largetype: Option<String>,
}

impl Text {
    pub fn new() -> Self {
        Text {
            copy: None,
            largetype: None,
        }
    }
    pub fn copy(mut self, copy: String) -> Self {
        self.copy = Some(copy);
        self
    }
    pub fn largetype(mut self, largetype: String) -> Self {
        self.largetype = Some(largetype);
        self
    }
    pub fn build(self) -> Result<Text, &'static str> {
        Ok(Text {
            copy: self.copy,
            largetype: self.largetype,
        })
    }
}

impl AlfredResultItem {
    pub fn new() -> Self {
        AlfredResultItem {
            valid: None,
            uid: String::new(),
            title: String::new(),
            subtitle: String::new(),
            arg: String::new(),
            autocomplete: String::new(),
            quicklookurl: String::new(),
            icon: String::new(),
            mods: None,
            text: None,
        }
    }
    pub fn valid(mut self, valid: bool) -> Self {
        self.valid = Some(valid);
        self
    }
    pub fn uid(mut self, uid: String) -> Self {
        self.uid = uid;
        self
    }
    pub fn title(mut self, title: String) -> Self {
        self.title = title;
        self
    }
    pub fn subtitle(mut self, subtitle: String) -> Self {
        self.subtitle = subtitle;
        self
    }
    pub fn arg(mut self, arg: String) -> Self {
        self.arg = arg;
        self
    }
    pub fn autocomplete(mut self, autocomplete: String) -> Self {
        self.autocomplete = autocomplete;
        self
    }
    pub fn quicklookurl(mut self, quicklookurl: String) -> Self {
        self.quicklookurl = quicklookurl;
        self
    }
    pub fn icon(mut self, icon: String) -> Self {
        self.icon = icon;
        self
    }
    pub fn mods(mut self, mods: HashMap<String, Mod>) -> Self {
        self.mods = Some(mods);
        self
    }
    pub fn text(mut self, text: Text) -> Self {
        self.text = Some(text);
        self
    }
    pub fn build(self) -> Result<AlfredResultItem, &'static str> {
        Ok(AlfredResultItem {
            valid: self.valid,
            uid: self.uid,
            title: self.title,
            subtitle: self.subtitle,
            arg: self.arg,
            autocomplete: self.autocomplete,
            quicklookurl: self.quicklookurl,
            icon: self.icon,
            mods: self.mods,
            text: self.text,
        })
    }
}

pub(crate) fn generate_alfred_items(p0: &Vec<Bookmark>) -> AlfredResultItems {
    let mut items = AlfredResultItems::new();
    for x in p0.iter() {
        let icon = x.icon.clone().unwrap_or(String::from("icon.png"));
        let description = x.description.clone().unwrap_or(String::from(""));
        let item = AlfredResultItem::new()
            .uid(String::from(&x.id))
            .title(String::from(&x.name))
            .arg(String::from(&x.url))
            .icon(icon)
            .valid(true)
            .subtitle(String::from(&x.url))
            .build()
            .unwrap();
        items.add_item(item);
    }
    items
}
