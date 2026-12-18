use pulldown_cmark::{html::push_html, Options, Parser};

pub struct PostParser {
    markdown_text: String,
}

impl PostParser {
    pub fn new(markdown_text: &str) -> PostParser {
        PostParser {
            markdown_text: markdown_text.to_string(),
        }
    }

    fn split_header(&self) -> Result<(&str, &str), &'static str> {
        let text = self.markdown_text.as_str();
        let mut lines = text.split_inclusive('\n');
        let opening = lines.next().ok_or("empty post")?;
        if opening.trim_end() != "---" {
            return Err("expected opening --- before the YAML header");
        }
        let mut offset = opening.len();
        for line in lines {
            if line.trim_end() == "---" {
                return Ok((&text[opening.len()..offset], &text[offset + line.len()..]));
            }
            offset += line.len();
        }
        Err("expected closing --- after the YAML header")
    }

    pub fn try_parse(&self) -> Result<(serde_yaml::Value, String), Box<dyn std::error::Error>> {
        let (header, body) = self.split_header()?;
        Ok((serde_yaml::from_str(header)?, Self::render(body)))
    }

    pub fn parse_header(&self) -> serde_yaml::Value {
        serde_yaml::from_str(self.split_header().expect("Invalid post header").0)
            .expect("Could not parse the yaml header")
    }

    pub fn parse_md(&self) -> String {
        Self::render(self.split_header().expect("Invalid post header").1)
    }

    fn render(md: &str) -> String {
        let parser = Parser::new_ext(md, Options::all());

        let mut html = String::new();

        push_html(&mut html, parser);

        html
    }
}

#[cfg(test)]
mod tests {
    use super::PostParser;

    #[test]
    fn only_standalone_delimiters_end_the_header() {
        let post = PostParser::new("---\r\ntitle: Notes---\r\n---\r\n# Hello\r\n");
        let (header, body) = post.try_parse().unwrap();
        assert_eq!(header["title"].as_str(), Some("Notes---"));
        assert!(body.contains("<h1>Hello</h1>"));
    }

    #[test]
    fn rejects_missing_delimiters_and_invalid_yaml() {
        for text in ["# Hello", "---\ntitle: Test", "---\ntitle: [\n---\n"] {
            assert!(PostParser::new(text).try_parse().is_err());
        }
    }
}
