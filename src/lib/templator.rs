use crate::config::Config;
use serde_derive::Serialize;
use tera::{Context, Kwargs, State, Tera, TeraResult, Value};

fn date(value: &Value, kwargs: Kwargs, state: &State) -> TeraResult<String> {
    // Older STOG posts used unpadded dates, which Tera 2 rejects.
    if let Some(text) = value.as_str() {
        let mut parts = text.split('-');
        if let (Some(year), Some(month), Some(day), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        {
            if month.len() == 1 || day.len() == 1 {
                let padded = Value::from(format!("{year}-{month:0>2}-{day:0>2}"));
                return tera_contrib::dates::date(&padded, kwargs, state);
            }
        }
    }
    tera_contrib::dates::date(value, kwargs, state)
}

fn template_one(text: &str, context: &Context, auto_escape: bool) -> TeraResult<String> {
    let mut tera = Tera::default();
    tera.register_function("now", tera_contrib::dates::now);
    tera.register_filter("date", date);
    tera.render_str(text, context, auto_escape)
}

#[derive(Serialize, Debug, Clone)]
pub struct Post {
    config: Config,
    body: String,
    header: serde_yaml::Value,
    file_name: String,
}

#[derive(Serialize, Debug)]
pub struct Index<'a> {
    config: &'a Config,
    posts: &'a [Post],
}

#[derive(Serialize, Debug)]
pub struct Feed<'a> {
    config: &'a Config,
    posts: &'a [Post],
}

impl Post {
    pub fn new(config: Config, body: String, header: serde_yaml::Value, file_name: String) -> Post {
        Post {
            config,
            body,
            header,
            file_name,
        }
    }

    pub fn template_text(&self, file_content: &str) -> TeraResult<String> {
        let mut context = Context::new();

        context.insert("config", &self.config);
        context.insert("post", &(&self.body, &self.header));

        template_one(file_content, &context, false)
    }
}

impl Index<'_> {
    pub fn new<'a>(config: &'a Config, posts: &'a [Post]) -> Index<'a> {
        Index { config, posts }
    }

    pub fn template_text(&self, file_content: &str) -> TeraResult<String> {
        let mut context = Context::new();

        context.insert("config", &self.config);
        context.insert("posts", &self.posts);

        template_one(file_content, &context, false)
    }
}

impl Feed<'_> {
    pub fn new<'a>(config: &'a Config, posts: &'a [Post]) -> Feed<'a> {
        Feed { config, posts }
    }

    pub fn template_text(&self, file_content: &str) -> TeraResult<String> {
        let mut context = Context::new();

        context.insert("config", &self.config);
        context.insert("posts", &self.posts);

        template_one(file_content, &context, true)
    }
}
