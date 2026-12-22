//! Lecteur du format texte de Valve (`KeyValues`), limité à ce que Steam écrit dans
//! `libraryfolders.vdf` et `appmanifest_*.acf` : textes entre guillemets et blocs.

use super::IgnoredReason;
use std::path::Path;

/// Les fichiers lus en ont trois. La limite protège la pile d'un fichier abîmé.
const MAX_DEPTH: usize = 32;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Value {
    Text(String),
    Block(Block),
}

#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct Block(pub Vec<(String, Value)>);
impl Block {
    /// Steam change parfois la casse de ses clés.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.0.iter().find_map(|(name, value)| match value {
            Value::Text(text) if name.eq_ignore_ascii_case(key) => Some(text.as_str()),
            _ => None,
        })
    }
}

/// Le bloc racine du fichier. Un octet hors UTF-8 ne fait pas perdre le reste.
pub(super) fn read(path: &Path) -> Result<Block, IgnoredReason> {
    let bytes = std::fs::read(path)?;
    parse(&String::from_utf8_lossy(&bytes)).ok_or(IgnoredReason::UnknownFormat)
}

fn parse(text: &str) -> Option<Block> {
    let mut rest = text.trim_start_matches('\u{feff}');
    let (Token::Text(_), Token::Open) = (token(&mut rest)?, token(&mut rest)?) else {
        return None;
    };
    block(&mut rest, 1)
}

enum Token {
    Text(String),
    Open,
    Close,
}

/// Lit jusqu'à l'accolade fermante. `None` si le fichier est tronqué ou inconnu.
fn block(rest: &mut &str, depth: usize) -> Option<Block> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut entries = Vec::new();
    loop {
        let key = match token(rest)? {
            Token::Text(key) => key,
            Token::Close => return Some(Block(entries)),
            Token::Open => return None,
        };
        let value = match token(rest)? {
            Token::Text(text) => Value::Text(text),
            Token::Open => Value::Block(block(rest, depth + 1)?),
            Token::Close => return None,
        };
        entries.push((key, value));
    }
}

fn token(rest: &mut &str) -> Option<Token> {
    *rest = rest.trim_start();
    let mut chars = rest.chars();
    let token = match chars.next()? {
        '{' => Token::Open,
        '}' => Token::Close,
        '"' => {
            let mut text = String::new();
            loop {
                match chars.next()? {
                    '"' => break,
                    // Seuls `\\` et `\"` sont décodés : un chemin retouché à la main peut contenir
                    // des `\` simples.
                    '\\' if chars.as_str().starts_with(['\\', '"']) => text.extend(chars.next()),
                    other => text.push(other),
                }
            }
            Token::Text(text)
        }
        _ => return None,
    };
    *rest = chars.as_str();
    Some(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_blocks_and_escaped_texts_are_read() {
        let root = parse(
            "\u{feff}\"Root\"\r\n{\r\n\t\"Path\"\t\t\"D:\\\\Jeux \\\"A\\\"\"\n\t\"0\" { \"vide\" \"\" }\n}\n",
        )
        .unwrap();
        assert_eq!(root.text("path"), Some(r#"D:\Jeux "A""#));
        assert_eq!(
            root.0[1],
            (
                "0".into(),
                Value::Block(Block(vec![("vide".into(), Value::Text(String::new()))]))
            )
        );
    }

    #[test]
    fn single_backslashes_are_kept() {
        let root = parse(r#""r" { "path" "D:\new\SteamLibrary" }"#).unwrap();
        assert_eq!(root.text("path"), Some(r"D:\new\SteamLibrary"));
    }

    #[test]
    fn truncated_or_unknown_texts_are_refused() {
        let complete = r#""r" { "a" "1" "b" { "c" "2" } }"#;
        assert!(parse(complete).is_some());
        for end in 0..complete.len() {
            assert_eq!(parse(&complete[..end]), None, "{}", &complete[..end]);
        }
        assert_eq!(parse("{}"), None);
        assert_eq!(parse(r#""r" "texte""#), None);
        assert_eq!(parse(&"\"a\"{".repeat(100_000)), None);
    }
}
