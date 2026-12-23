//! A long XML file gone through once, one record after the other.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::error::Error;

/// Elements in each other at most: the deepest of these lists has some fifteen.
const DEEP: usize = 48;
/// Elements in one record at most: the longest has some five thousand.
const WIDE: usize = 200_000;

/// An element with all that is in it.
#[derive(Debug, Default)]
pub(crate) struct Node {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    text: String,
    pub inside: Vec<Node>,
}

impl Node {
    pub fn text(&self) -> &str {
        self.text.trim()
    }

    pub fn get(&self, name: &str) -> &str {
        self.attributes
            .iter()
            .find(|(n, _)| n == name)
            .map_or("", |(_, v)| v.trim())
    }

    /// All elements at the end of a path of names: `idList/id`.
    pub fn all<'a>(&'a self, path: &str) -> Vec<&'a Node> {
        let mut found = vec![self];
        for name in path.split('/') {
            found = found
                .into_iter()
                .flat_map(|n| n.inside.iter())
                .filter(|n| n.name == name)
                .collect();
        }
        found
    }

    /// The text at the end of a path; empty if there is none.
    pub fn said(&self, path: &str) -> &str {
        let mut names = path.split('/');
        names
            .try_fold(self, |node, name| {
                node.inside.iter().find(|n| n.name == name)
            })
            .map_or("", Node::text)
    }
}

fn open(tag: &BytesStart<'_>, at: usize) -> Result<Node, Error> {
    let mut node = Node {
        name: tag.local_name().as_ref().to_owned(),
        ..Node::default()
    };
    for one in tag.attributes() {
        let one = one.map_err(|_| Error::Damaged(at))?;
        let value = one
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|_| Error::Damaged(at))?;
        node.attributes
            .push((one.key.local_name().as_ref().to_owned(), value.into_owned()));
    }
    Ok(node)
}

/// The outermost element without what is in it; `None` if this is no XML.
pub(crate) fn root(text: &str) -> Option<Node> {
    let mut reader = Reader::from_str(text);
    loop {
        match reader.read_event().ok()? {
            Event::Start(tag) | Event::Empty(tag) => return open(&tag, 0).ok(),
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
            Event::Text(text) if text.as_ref().trim().is_empty() => {}
            _ => return None,
        }
    }
}

/// Gives every element with one of these names, whole, as it ends. Then tells the names of elements and attributes
/// that are not among those `known`, each once: a publisher who calls something differently from now on would leave
/// it out without anybody knowing.
pub(crate) fn records(
    text: &str,
    wanted: &[&str],
    known: &[&str],
    mut each: impl FnMut(&Node) -> Result<(), Error>,
) -> Result<Vec<String>, Error> {
    let mut reader = Reader::from_str(text);
    let mut odd: Vec<String> = Vec::new();
    let mut check = |name: &str, attribute: bool| {
        let found = if attribute {
            known.binary_search_by(|k| {
                k.strip_prefix('@')
                    .map_or(std::cmp::Ordering::Greater, |k| k.cmp(name))
            })
        } else {
            known.binary_search(&name)
        };
        if found.is_err() && odd.len() < 100 && !odd.iter().any(|o| o == name) {
            odd.push(name.to_owned());
        }
    };
    // Elements that are open: those outside of a record only by number.
    let mut outside = 0usize;
    let mut stack: Vec<Node> = Vec::new();
    let mut count = 0usize;
    let mut seen = false;
    loop {
        let at = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|_| Error::Damaged(at))?;
        let mut ends = false;
        match event {
            Event::Start(ref tag) | Event::Empty(ref tag) => {
                let empty = matches!(event, Event::Empty(_));
                if outside == 0 && seen || outside + stack.len() >= DEEP {
                    return Err(Error::Damaged(at));
                }
                seen = true;
                check(tag.local_name().as_ref(), false);
                for one in tag.attributes().flatten() {
                    if !one.key.as_ref().starts_with("xmlns") {
                        check(one.key.local_name().as_ref(), true);
                    }
                }
                if stack.is_empty() && !wanted.contains(&tag.local_name().as_ref()) {
                    outside += usize::from(!empty);
                } else {
                    count += 1;
                    if count > WIDE {
                        return Err(Error::TooLarge("record"));
                    }
                    stack.push(open(tag, at)?);
                    ends = empty;
                }
            }
            Event::End(_) if stack.is_empty() => {
                outside = outside.checked_sub(1).ok_or(Error::Damaged(at))?
            }
            Event::End(_) => ends = true,
            Event::Text(ref part) => match stack.last_mut() {
                Some(open) => open
                    .text
                    .push_str(&part.xml_content(XmlVersion::Implicit1_0)),
                // Something behind the end, or before the beginning.
                None if outside == 0 && !part.as_ref().trim().is_empty() => {
                    return Err(Error::Damaged(at));
                }
                None => {}
            },
            Event::CData(ref part) => {
                if let Some(open) = stack.last_mut() {
                    open.text.push_str(part.as_ref());
                }
            }
            Event::GeneralRef(ref part) => {
                let c = match part.as_ref() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => part.resolve_char_ref().ok().flatten(),
                };
                if let Some(open) = stack.last_mut() {
                    open.text.push(c.ok_or(Error::Damaged(at))?);
                }
            }
            // Nothing may be declared, let alone fetched.
            Event::DocType(_) => return Err(Error::Damaged(at)),
            Event::Eof if outside == 0 && stack.is_empty() && seen => return Ok(odd),
            Event::Eof => return Err(Error::Damaged(at)),
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
        }
        if ends && let Some(node) = stack.pop() {
            match stack.last_mut() {
                Some(around) => around.inside.push(node),
                None => {
                    count = 0;
                    each(&node)?;
                }
            }
        }
    }
}
