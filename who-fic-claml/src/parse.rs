//! Internal event-based ClaML parser, built on `quick-xml`'s pull-parser
//! (`quick_xml::reader::Reader`) rather than any serde-derive style
//! deserialization. Not part of the public API.

use quick_xml::XmlVersion;
use quick_xml::events::{BytesDecl, BytesRef, BytesStart, Event};
use quick_xml::reader::Reader;
use std::io;
use std::sync::Arc;

use crate::{ClamlDocument, ClamlError, Class, Label, Modifier, ModifierClass, Rubric};

/// Parses a complete ClaML document from a string already in memory.
pub(crate) fn parse_document(xml: &str) -> Result<ClamlDocument, ClamlError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_comments = true;
    let mut doc = None;
    let mut saw_doctype = false;
    loop {
        let position = reader.buffer_position();
        match read_document_event(&mut reader)? {
            Event::Eof => {
                return doc.ok_or_else(|| ClamlError::unexpected_eof("ClaML", position));
            }
            Event::Start(e) | Event::Empty(e)
                if doc.is_none() && e.local_name().as_ref() != "ClaML" =>
            {
                return Err(ClamlError::UnexpectedRoot { position });
            }
            Event::Start(_) if doc.is_none() => {
                doc = Some(parse_root_children(&mut reader)?);
            }
            Event::Empty(_) if doc.is_none() => {
                doc = Some(ClamlDocument::default());
            }
            Event::Decl(decl) if doc.is_none() => {
                if position != 0 {
                    return Err(xml_invalid_data(
                        "XML declaration is allowed only at the start of the document",
                        position,
                    ));
                }
                validate_declaration(&decl, position)?;
            }
            Event::DocType(_) if doc.is_none() => {
                if saw_doctype {
                    return Err(xml_invalid_data("duplicate doctype", position));
                }
                saw_doctype = true;
            }
            Event::Comment(_) | Event::PI(_) => {}
            Event::Text(t)
                if t.as_ref()
                    .bytes()
                    .all(|b| matches!(b, b' ' | b'\n' | b'\r' | b'\t')) => {}
            _ => return Err(ClamlError::OutsideRoot { position }),
        }
    }
}

/// Builds a [`ClamlError::Xml`] for well-formedness violations that
/// `quick-xml`'s pull parser does not reject itself.
fn xml_invalid_data(message: &'static str, position: u64) -> ClamlError {
    ClamlError::xml(
        quick_xml::Error::Io(Arc::new(io::Error::new(
            io::ErrorKind::InvalidData,
            message,
        ))),
        position,
    )
}

/// XML 1.0 §2.2. Rust chars already exclude surrogate code points.
fn invalid_xml_char(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}')
}

/// Checks XML 1.0 `NameStartChar` (excluding non-characters).
fn is_xml_name_start_char(c: char) -> bool {
    matches!(
        c,
        ':' | 'A'..='Z'
            | '_'
            | 'a'..='z'
            | '\u{C0}'..='\u{D6}'
            | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}'
            | '\u{370}'..='\u{37D}'
            | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2070}'..='\u{218F}'
            | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}'
            | '\u{F900}'..='\u{FDCF}'
            | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}'
    )
}

/// Checks XML 1.0 `NameChar`.
fn is_xml_name_char(c: char) -> bool {
    is_xml_name_start_char(c)
        || matches!(
            c,
            '-' | '.' | '0'..='9' | '\u{B7}' | '\u{0300}'..='\u{036F}' | '\u{203F}'..='\u{2040}'
        )
}

fn is_xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(is_xml_name_start_char) && chars.all(is_xml_name_char)
}

/// Validates a processing instruction target per XML 1.0 §2.6.
fn validate_pi(text: &str, position: u64) -> Result<(), ClamlError> {
    let target = text.split([' ', '\t', '\r', '\n']).next().unwrap_or("");
    if !is_xml_name(target) {
        return Err(xml_invalid_data(
            "invalid processing instruction target",
            position,
        ));
    }
    if target.eq_ignore_ascii_case("xml") {
        return Err(xml_invalid_data(
            "processing instruction target must not be 'xml'",
            position,
        ));
    }
    Ok(())
}

/// Enforce XML 1.0 §2.8 on the original quoted values. Declaration fields
/// cannot contain references, and their order matters.
fn validate_declaration(decl: &BytesDecl<'_>, position: u64) -> Result<(), ClamlError> {
    // The reader includes the "xml" target. Use the complete attribute
    // iterator because the individual BytesDecl accessors skip extra fields.
    let fields = BytesStart::from_content(decl.as_ref(), "xml".len());
    validate_attribute_syntax(fields.attributes_raw(), position)?;
    let mut previous = None;
    for result in fields.attributes() {
        let field = result.map_err(|source| ClamlError::xml(source.into(), position))?;
        let key = field.key.into_inner();
        let value = field.value.as_ref();
        let valid = match (previous, key) {
            (None, "version") => value.strip_prefix("1.").is_some_and(|minor| {
                !minor.is_empty() && minor.bytes().all(|b| b.is_ascii_digit())
            }),
            (Some("version"), "encoding") => {
                let mut bytes = value.bytes();
                bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
                    && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            }
            (Some("version" | "encoding"), "standalone") => matches!(value, "yes" | "no"),
            _ => false,
        };
        if !valid {
            return Err(xml_invalid_data("invalid XML declaration field", position));
        }
        previous = Some(key);
    }
    if previous.is_none() {
        return Err(xml_invalid_data(
            "missing XML declaration version",
            position,
        ));
    }
    Ok(())
}

/// Check whitespace between fields and literal `<` inside quoted values
/// in both XML declarations and element tags.
fn validate_attribute_syntax(raw: &str, position: u64) -> Result<(), ClamlError> {
    let mut quote: Option<u8> = None;
    let mut need_ws = false;
    for byte in raw.bytes() {
        if let Some(q) = quote {
            if byte == q {
                quote = None;
                need_ws = true;
            } else if byte == b'<' {
                return Err(xml_invalid_data(
                    "literal '<' is not allowed in an attribute value",
                    position,
                ));
            }
        } else if need_ws {
            if matches!(byte, b' ' | b'\t' | b'\r' | b'\n') {
                need_ws = false;
            } else {
                return Err(xml_invalid_data(
                    "whitespace required between attributes",
                    position,
                ));
            }
        } else if matches!(byte, b'"' | b'\'') {
            quote = Some(byte);
        }
    }

    Ok(())
}

fn validate_element(element: &BytesStart<'_>, position: u64) -> Result<(), ClamlError> {
    if !is_xml_name(element.name().as_ref()) {
        return Err(xml_invalid_data("invalid element name", position));
    }
    validate_attribute_syntax(element.attributes_raw(), position)?;
    for result in element.attributes() {
        let attribute = result.map_err(|source| ClamlError::xml(source.into(), position))?;
        if !is_xml_name(attribute.key.as_ref()) {
            return Err(xml_invalid_data("invalid attribute name", position));
        }
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|source| ClamlError::xml(source, position))?;
        // The raw tag check cannot see characters introduced by references.
        if value.chars().any(invalid_xml_char) {
            return Err(xml_invalid_data(
                "invalid XML attribute character",
                position,
            ));
        }
    }
    Ok(())
}

/// Reads the next event, mapping any `quick-xml` error into a [`ClamlError`]
/// with the position of the failure, and enforcing attribute and processing
/// instruction well-formedness rules across both modeled and skipped tags.
fn read_document_event<'a>(reader: &mut Reader<&'a [u8]>) -> Result<Event<'a>, ClamlError> {
    let event = reader
        .read_event()
        .map_err(|source| ClamlError::xml(source, reader.error_position()))?;
    let position = reader.buffer_position();
    if event.chars().any(invalid_xml_char) {
        return Err(xml_invalid_data("invalid XML character", position));
    }
    match &event {
        Event::Text(t) if t.contains("]]>") => {
            return Err(xml_invalid_data(
                "literal ']]>' in character data",
                position,
            ));
        }
        Event::PI(pi) => validate_pi(pi.as_ref(), position)?,
        Event::Start(e) | Event::Empty(e) => validate_element(e, position)?,
        _ => {}
    }
    Ok(event)
}

/// Within the root, declarations are forbidden even in skipped subtrees.
fn read_content_event<'a>(reader: &mut Reader<&'a [u8]>) -> Result<Event<'a>, ClamlError> {
    let position = reader.buffer_position();
    match read_document_event(reader)? {
        Event::Decl(_) | Event::DocType(_) => Err(xml_invalid_data(
            "declaration inside the root element",
            position,
        )),
        event => Ok(event),
    }
}

/// Structural readers discard character data but must still check references.
fn read_event<'a>(reader: &mut Reader<&'a [u8]>) -> Result<Event<'a>, ClamlError> {
    let event = read_content_event(reader)?;
    if let Event::GeneralRef(reference) = &event {
        resolve_reference(reference, reader.buffer_position())?;
    }
    Ok(event)
}

/// Extract modeled values after read_document_event has checked the full tag.
fn attributes<const N: usize>(
    element: &BytesStart<'_>,
    keys: [&str; N],
    reader: &Reader<&[u8]>,
) -> Result<[Option<String>; N], ClamlError> {
    let mut values = [const { None }; N];
    for result in element.attributes() {
        let attribute =
            result.map_err(|source| ClamlError::xml(source.into(), reader.buffer_position()))?;
        for (key, slot) in keys.iter().zip(&mut values) {
            if attribute.key.as_ref() == *key {
                let value = attribute
                    .normalized_value(XmlVersion::Implicit1_0)
                    .map_err(|source| ClamlError::xml(source, reader.buffer_position()))?;
                *slot = Some(value.into_owned());
                break;
            }
        }
    }
    Ok(values)
}

/// The required `code` of an element that refers to another one.
fn reference_code(
    element: &BytesStart<'_>,
    name: &'static str,
    reader: &Reader<&[u8]>,
) -> Result<String, ClamlError> {
    let [code] = attributes(element, ["code"], reader)?;
    code.ok_or_else(|| ClamlError::missing_attribute(name, "code", reader.buffer_position()))
}

/// Resolve numeric references and check names without expanding custom entities.
fn resolve_reference(reference: &BytesRef<'_>, position: u64) -> Result<Option<char>, ClamlError> {
    match reference
        .resolve_char_ref()
        .map_err(|source| ClamlError::xml(source, position))?
    {
        Some(c) if invalid_xml_char(c) => Err(xml_invalid_data(
            "invalid XML character reference",
            position,
        )),
        None if !is_xml_name(reference) => Err(xml_invalid_data("invalid entity name", position)),
        resolved => Ok(resolved),
    }
}

fn increment_depth(depth: u32, position: u64) -> Result<u32, ClamlError> {
    depth
        .checked_add(1)
        .ok_or(ClamlError::DepthOverflow { position })
}

/// Reads events until the end tag matching the element whose start tag was
/// just consumed, discarding everything. Used for elements this crate does
/// not model (e.g. `Identifier`, `ClassKinds`).
fn skip_element(reader: &mut Reader<&[u8]>) -> Result<(), ClamlError> {
    let mut depth = 0u32;
    loop {
        let position = reader.buffer_position();
        match read_event(reader)? {
            Event::Start(_) => depth = increment_depth(depth, position)?,
            Event::End(_) => {
                let Some(inner) = depth.checked_sub(1) else {
                    return Ok(());
                };
                depth = inner;
            }
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "element",
                    reader.buffer_position(),
                ));
            }
            _ => {}
        }
    }
}

/// Whether an element of ClaML 2.0 label content is a block. Its text is
/// separated from the text around it; other elements are inline.
fn is_block(local_name: &str) -> bool {
    matches!(
        local_name,
        "Para"
            | "Fragment"
            | "List"
            | "ListItem"
            | "Table"
            | "Caption"
            | "THead"
            | "TBody"
            | "TFoot"
            | "Row"
            | "Cell"
    )
}

/// Appends `piece`, after one space when a block boundary lies between it and
/// the text so far and neither side already has white space there.
fn append_text(text: &mut String, piece: &str, at_boundary: &mut bool) {
    const SPACE: [char; 4] = [' ', '\t', '\n', '\r'];
    if piece.is_empty() {
        return;
    }
    if *at_boundary && !text.is_empty() && !text.ends_with(SPACE) && !piece.starts_with(SPACE) {
        text.push(' ');
    }
    *at_boundary = false;
    text.push_str(piece);
}

/// Read the text of a title or label, including text within nested markup.
fn read_flattened_text(
    reader: &mut Reader<&[u8]>,
    element: &'static str,
) -> Result<String, ClamlError> {
    let mut text = String::new();
    let mut depth = 0u32;
    let mut at_boundary = false;
    loop {
        let position = reader.buffer_position();
        match read_content_event(reader)? {
            Event::Start(e) => {
                depth = increment_depth(depth, position)?;
                at_boundary |= is_block(e.local_name().as_ref());
            }
            Event::Empty(e) => at_boundary |= is_block(e.local_name().as_ref()),
            Event::End(e) => {
                let Some(inner) = depth.checked_sub(1) else {
                    break;
                };
                depth = inner;
                at_boundary |= is_block(e.local_name().as_ref());
            }
            // XML 1.0 §2.11: `\r\n` and a lone `\r` read as `\n`. A `&#13;`
            // reference arrives as `GeneralRef` and stays a carriage return.
            Event::Text(t) => append_text(&mut text, &t.xml10_content(), &mut at_boundary),
            Event::CData(t) => append_text(&mut text, &t.xml10_content(), &mut at_boundary),
            Event::GeneralRef(r) => {
                if let Some(c) = resolve_reference(&r, reader.buffer_position())? {
                    append_text(&mut text, c.encode_utf8(&mut [0; 4]), &mut at_boundary);
                } else if let Some(value) = quick_xml::escape::resolve_predefined_entity(&r) {
                    append_text(&mut text, value, &mut at_boundary);
                } else {
                    append_text(&mut text, "&", &mut at_boundary);
                    text.push_str(&r);
                    text.push(';');
                }
            }
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    element,
                    reader.buffer_position(),
                ));
            }
            _ => {}
        }
    }
    Ok(text.trim().to_string())
}

/// Parses the children of the root element: `Title`, `Class`,
/// `Modifier`, `ModifierClass`, and anything else (skipped generically), up to the
/// root's own end tag.
fn parse_root_children(reader: &mut Reader<&[u8]>) -> Result<ClamlDocument, ClamlError> {
    let mut title = None;
    let mut classes = Vec::new();
    let mut modifier_classes = Vec::new();
    let mut modifiers = Vec::new();

    loop {
        match read_event(reader)? {
            Event::End(_) => break,
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "ClaML",
                    reader.buffer_position(),
                ));
            }
            Event::Start(e) => match e.local_name().as_ref() {
                "Title" => {
                    title = Some(read_flattened_text(reader, "Title")?);
                }
                "Class" => classes.push(parse_class(reader, &e)?),
                "Modifier" => modifiers.push(parse_modifier(reader, &e)?),
                "ModifierClass" => modifier_classes.push(parse_modifier_class(reader, &e)?),
                _ => skip_element(reader)?,
            },
            Event::Empty(e) => match e.local_name().as_ref() {
                "Title" => {
                    title = Some(String::new());
                }
                "Class" => classes.push(finish_class(reader, &e)?),
                "Modifier" => modifiers.push(finish_modifier(reader, &e)?),
                "ModifierClass" => modifier_classes.push(finish_modifier_class(reader, &e)?),
                _ => {}
            },
            _ => {}
        }
    }

    Ok(ClamlDocument {
        title,
        classes,
        modifier_classes,
        modifiers,
    })
}

/// Builds a `Class` with no children, from a self-closing `<Class .../>`
/// tag.
fn finish_class(reader: &Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Class, ClamlError> {
    let [code, kind] = attributes(start, ["code", "kind"], reader)?;
    let code = code
        .ok_or_else(|| ClamlError::missing_attribute("Class", "code", reader.buffer_position()))?;
    // RCA-IN-3: absent only; documented on `Class::kind` / `Label::lang` (absent attribute).
    let kind = kind.unwrap_or_else(|| "".to_owned());
    Ok(Class {
        code,
        kind,
        super_classes: Vec::new(),
        sub_classes: Vec::new(),
        modified_by: Vec::new(),
        rubrics: Vec::new(),
    })
}

/// Parses a `Class` element and its children, up to its own end tag.
fn parse_class(reader: &mut Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Class, ClamlError> {
    let mut class = finish_class(reader, start)?;
    loop {
        let event = read_event(reader)?;
        let paired = matches!(event, Event::Start(_));
        match event {
            Event::End(_) => return Ok(class),
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "Class",
                    reader.buffer_position(),
                ));
            }
            Event::Start(e) | Event::Empty(e) => {
                match e.local_name().as_ref() {
                    "Rubric" => {
                        class.rubrics.push(if paired {
                            parse_rubric(reader, &e)?
                        } else {
                            finish_rubric(reader, &e)?
                        });
                        continue;
                    }
                    "SuperClass" => {
                        class
                            .super_classes
                            .push(reference_code(&e, "SuperClass", reader)?);
                    }
                    "SubClass" => {
                        class
                            .sub_classes
                            .push(reference_code(&e, "SubClass", reader)?);
                    }
                    "ModifiedBy" => {
                        class
                            .modified_by
                            .push(reference_code(&e, "ModifiedBy", reader)?);
                    }
                    _ => {}
                }
                if paired {
                    skip_element(reader)?;
                }
            }
            _ => {}
        }
    }
}

/// Builds a `Rubric` with no labels, from a self-closing `<Rubric .../>`
/// tag.
fn finish_rubric(reader: &Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Rubric, ClamlError> {
    let [kind] = attributes(start, ["kind"], reader)?;
    Ok(Rubric {
        // RCA-IN-3: absent only; documented on `Class::kind` (absent attribute).
        kind: kind.unwrap_or_else(|| "".to_owned()),
        labels: Vec::new(),
    })
}

/// Parses a `Rubric` element and its `Label` children, up to its own end
/// tag.
fn parse_rubric(reader: &mut Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Rubric, ClamlError> {
    let mut rubric = finish_rubric(reader, start)?;
    loop {
        match read_event(reader)? {
            Event::End(_) => break,
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "Rubric",
                    reader.buffer_position(),
                ));
            }
            Event::Start(e) => match e.local_name().as_ref() {
                "Label" => rubric.labels.push(parse_label(reader, &e)?),
                _ => skip_element(reader)?,
            },
            Event::Empty(e) if e.local_name().as_ref() == "Label" => {
                rubric.labels.push(finish_label(reader, &e)?);
            }
            _ => {}
        }
    }

    Ok(rubric)
}

/// Builds a `Label` with empty text, from a self-closing `<Label .../>`
/// tag.
fn finish_label(reader: &Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Label, ClamlError> {
    // RCA-IN-3: absent only; documented on `Class::kind` / `Label::lang` (absent attribute).
    let [lang] = attributes(start, ["xml:lang"], reader)?;
    let lang = lang.unwrap_or_else(|| "en".to_string());
    Ok(Label {
        lang,
        text: String::new(),
    })
}

/// Parses a `Label` element, flattening any nested markup into its text
/// (see [`crate::Label`]'s docs for the rationale).
fn parse_label(reader: &mut Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Label, ClamlError> {
    let mut label = finish_label(reader, start)?;
    label.text = read_flattened_text(reader, "Label")?;
    Ok(label)
}

/// Builds a `ModifierClass` with no children, from a self-closing
/// `<ModifierClass .../>` tag.
fn finish_modifier_class(
    reader: &Reader<&[u8]>,
    start: &BytesStart<'_>,
) -> Result<ModifierClass, ClamlError> {
    let [code, modifier] = attributes(start, ["code", "modifier"], reader)?;
    let code = code.ok_or_else(|| {
        ClamlError::missing_attribute("ModifierClass", "code", reader.buffer_position())
    })?;
    Ok(ModifierClass {
        modifier,
        code,
        rubrics: Vec::new(),
        modifiers: Vec::new(),
    })
}

/// Parses a `ModifierClass` element and its `Rubric`/`Modifier` children,
/// up to its own end tag.
fn parse_modifier_class(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart<'_>,
) -> Result<ModifierClass, ClamlError> {
    let mut class = finish_modifier_class(reader, start)?;
    loop {
        match read_event(reader)? {
            Event::End(_) => break,
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "ModifierClass",
                    reader.buffer_position(),
                ));
            }
            Event::Start(e) => match e.local_name().as_ref() {
                "Rubric" => class.rubrics.push(parse_rubric(reader, &e)?),
                "Modifier" => class.modifiers.push(parse_modifier(reader, &e)?),
                _ => skip_element(reader)?,
            },
            Event::Empty(e) => match e.local_name().as_ref() {
                "Rubric" => class.rubrics.push(finish_rubric(reader, &e)?),
                "Modifier" => class.modifiers.push(finish_modifier(reader, &e)?),
                _ => {}
            },
            _ => {}
        }
    }

    Ok(class)
}

/// Builds a `Modifier` with no rubrics, from a self-closing
/// `<Modifier .../>` tag.
fn finish_modifier(reader: &Reader<&[u8]>, start: &BytesStart<'_>) -> Result<Modifier, ClamlError> {
    let code = reference_code(start, "Modifier", reader)?;
    Ok(Modifier {
        code,
        rubrics: Vec::new(),
    })
}

/// Parses a `Modifier` element and its `Rubric` children, up to its own
/// end tag.
fn parse_modifier(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart<'_>,
) -> Result<Modifier, ClamlError> {
    let mut modifier = finish_modifier(reader, start)?;
    loop {
        match read_event(reader)? {
            Event::End(_) => break,
            Event::Eof => {
                return Err(ClamlError::unexpected_eof(
                    "Modifier",
                    reader.buffer_position(),
                ));
            }
            Event::Start(e) => match e.local_name().as_ref() {
                "Rubric" => modifier.rubrics.push(parse_rubric(reader, &e)?),
                _ => skip_element(reader)?,
            },
            Event::Empty(e) if e.local_name().as_ref() == "Rubric" => {
                modifier.rubrics.push(finish_rubric(reader, &e)?);
            }
            _ => {}
        }
    }

    Ok(modifier)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::{ClamlDocument, ClamlError};

    fn parse(xml: &str) -> Result<ClamlDocument, ClamlError> {
        ClamlDocument::from_str(xml)
    }

    fn eof_in(xml: &str, element: &str) {
        match parse(xml) {
            Err(ClamlError::UnexpectedEof { element: found, .. }) => assert_eq!(found, element),
            other => panic!("expected UnexpectedEof in {element}, got {other:?}"),
        }
    }

    #[test]
    fn self_closing_root_is_an_empty_document() {
        assert_eq!(parse("<ClaML/>").unwrap(), ClamlDocument::default());
        assert_eq!(
            parse("<?xml version=\"1.0\"?><!-- c --><ClaML/>").unwrap(),
            ClamlDocument::default()
        );
    }

    #[test]
    fn xml_declaration_allows_optional_fields_in_order() {
        for declaration in [
            "<?xml version='1.0'?>",
            "\u{feff}<?xml version=\"1.0\" encoding='UTF-8' standalone=\"yes\"?>",
            "<?xml\tversion = '1.12'\r\nencoding = 'A.b_c-9' ?>",
            "<?xml version='1.0' standalone='no'?>",
            "<?xml version='1.1' encoding='ISO-8859-1'?>",
            "<?xml-stylesheet type='text/xsl'?>",
        ] {
            let xml = format!("{declaration}<ClaML version='2.0'><Title>É</Title></ClaML>");
            let doc = parse(&xml).unwrap();
            assert_eq!(doc.title(), Some("É"));
            assert_eq!(ClamlDocument::from_reader(xml.as_bytes()).unwrap(), doc);
        }
    }

    #[test]
    fn malformed_xml_declarations_are_xml_errors() {
        for fields in [
            "",
            " ",
            " encoding='UTF-8'",
            " encoding='UTF-8' version='1.0'",
            " Version='1.0'",
            " version=1.0",
            " version='1.'",
            " version='2.0'",
            " version='1.٠'",
            " version='1.0 '",
            " version='1.&#48;'",
            " version='1.0' version='1.0'",
            " version='1.0' extra='yes'",
            " version='1.0'encoding='UTF-8'",
            " version='1.0' encoding=''",
            " version='1.0' encoding='8bit'",
            " version='1.0' encoding='é'",
            " version='1.0' encoding='utf 8'",
            " version='1.0' encoding='UTF-8' encoding='UTF-8'",
            " version='1.0' standalone='true'",
            " version='1.0' standalone='YES'",
            " version='1.0' standalone='yes' standalone='no'",
            " version='1.0' standalone='yes' encoding='UTF-8'",
            " version='1.0' standalone",
        ] {
            let xml = format!("<?xml{fields}?><ClaML/>");
            for result in [parse(&xml), ClamlDocument::from_reader(xml.as_bytes())] {
                assert!(matches!(result, Err(ClamlError::Xml { .. })), "{xml}");
            }
        }
    }

    #[test]
    fn input_without_a_root_is_an_error() {
        for xml in ["", " \n", "<?xml version=\"1.0\"?><!-- only a comment -->"] {
            eof_in(xml, "ClaML");
        }
    }

    #[test]
    fn root_must_be_claml_in_any_namespace() {
        for xml in [
            "<html><body/></html>",
            "<html/>",
            "<!DOCTYPE html><html></html>",
            "<claml/>",
            "<ClaML2/>",
        ] {
            assert!(
                matches!(parse(xml), Err(ClamlError::UnexpectedRoot { .. })),
                "{xml}"
            );
        }
        let doc = parse("<c:ClaML xmlns:c=\"urn:example\"><c:Class code=\"A\"/></c:ClaML>");
        assert_eq!(doc.unwrap().classes().len(), 1);
        assert!(parse("<x:ClaML xmlns:x=\"urn:example\"/>").is_ok());
        assert!(matches!(
            parse("<!-- c --><html/>"),
            Err(ClamlError::UnexpectedRoot { position: 10 })
        ));
    }

    #[test]
    fn block_elements_separate_text_and_inline_elements_do_not() {
        for (label, expected) in [
            ("<Para>one</Para><Para>two</Para>", "one two"),
            ("lead<Para>one</Para>tail", "lead one tail"),
            ("<Para>one </Para><Para>two</Para>", "one two"),
            ("<Para>one</Para>\n<Para>two</Para>", "one\ntwo"),
            ("<Para>one</Para><Para></Para><Para>two</Para>", "one two"),
            ("one<Para/>two", "one two"),
            ("one<Para/><![CDATA[]]>two", "one two"),
            ("<Para/>one<Para/>", "one"),
            (
                "<Para>one</Para><Para>&amp;</Para><Para><![CDATA[two]]></Para>",
                "one & two",
            ),
            ("<c:Para>one</c:Para><c:Para>two</c:Para>", "one two"),
            (
                "<List><ListItem>one</ListItem><ListItem>two</ListItem></List>",
                "one two",
            ),
            (
                "<Fragment type=\"list\">one</Fragment><Fragment type=\"list\">two</Fragment>",
                "one two",
            ),
            (
                "<Table><Caption>c</Caption><THead><Row><Cell>h</Cell></Row></THead>\
                 <TBody><Row><Cell>1</Cell><Cell>2</Cell></Row></TBody>\
                 <TFoot><Row><Cell>f</Cell></Row></TFoot></Table>",
                "c h 1 2 f",
            ),
            ("H<Term class=\"sub\">2</Term>O", "H2O"),
            ("see (<Reference>A00</Reference>)", "see (A00)"),
        ] {
            let xml = format!(
                "<ClaML><Class code=\"A\"><Rubric kind=\"preferred\"><Label>{label}</Label></Rubric></Class></ClaML>"
            );
            let doc = parse(&xml).unwrap();
            assert_eq!(
                doc.classes()[0].preferred_label("en"),
                Some(expected),
                "{label}"
            );
        }
    }

    #[test]
    fn rejects_content_outside_the_root() {
        for xml in [
            "<ClaML></ClaML><ClaML/>",
            "<ClaML/><ClaML></ClaML>",
            "<ClaML/><!DOCTYPE ClaML>",
            "<ClaML/><?xml version=\"1.0\"?>",
            "<ClaML/><Other/>",
            "<ClaML></ClaML>text",
            "<ClaML/>&amp;",
            "before<ClaML/>",
            "<ClaML/><![CDATA[text]]>",
        ] {
            assert!(
                matches!(parse(xml), Err(ClamlError::OutsideRoot { .. })),
                "{xml}"
            );
        }
        assert!(matches!(parse("<ClaML/><!--"), Err(ClamlError::Xml { .. })));
        assert!(parse("<ClaML/> \n<!-- ok --><?after ok?>").is_ok());
    }

    #[test]
    fn normalizes_line_endings_in_text() {
        let doc = parse(
            "<ClaML><Title>a\r\nb\rc&#13;d</Title><Class code=\"X\"><Rubric kind=\"preferred\">\
             <Label><![CDATA[e\r\nf]]></Label></Rubric></Class></ClaML>",
        )
        .unwrap();
        assert_eq!(doc.title(), Some("a\nb\nc\rd"));
        assert_eq!(doc.classes()[0].preferred_label("en"), Some("e\nf"));
    }

    #[test]
    fn depth_boundaries() {
        assert_eq!(super::increment_depth(0, 1).unwrap(), 1);
        assert_eq!(super::increment_depth(u32::MAX - 1, 1).unwrap(), u32::MAX);
        assert!(matches!(
            super::increment_depth(u32::MAX, 42),
            Err(ClamlError::DepthOverflow { position: 42 })
        ));
    }

    #[test]
    fn modifier_links_preserve_order_and_rubrics() {
        let xml = r#"<ClaML>
            <Modifier code="M1"><Rubric kind="preferred"><Label>Example scheme</Label></Rubric></Modifier>
            <Modifier code="M2"/>
            <ModifierClass modifier="M1" code="0"><Rubric><Label>Example option</Label></Rubric></ModifierClass>
            <ModifierClass modifier="M2" code="0"/>
            <Class code="A00"><ModifiedBy code="M2"/><ModifiedBy code="M1"><ValidModifierClass code="0"/></ModifiedBy><SubClass code="A00.1"/></Class>
        </ClaML>"#;
        let doc = parse(xml).unwrap();
        assert_eq!(doc.modifiers().len(), 2);
        assert_eq!(doc.modifiers()[0].code(), "M1");
        assert_eq!(
            doc.modifiers()[0].rubrics()[0].labels()[0].text(),
            "Example scheme"
        );
        assert_eq!(doc.modifiers()[1].code(), "M2");
        assert_eq!(doc.modifier_classes()[0].modifier(), Some("M1"));
        assert_eq!(
            doc.modifier_classes()[0].rubrics()[0].labels()[0].text(),
            "Example option"
        );
        assert_eq!(doc.modifier_classes()[1].modifier(), Some("M2"));
        assert_eq!(doc.classes()[0].modified_by(), ["M2", "M1"]);
        assert_eq!(doc.classes()[0].sub_classes(), ["A00.1"]);
        #[cfg(feature = "serde")]
        assert_eq!(
            serde_json::from_str::<ClamlDocument>(&serde_json::to_string(&doc).unwrap()).unwrap(),
            doc
        );
    }

    #[test]
    fn truncated_documents_report_the_open_element() {
        eof_in("<ClaML><Class code=\"A\">", "Class");
        eof_in("<ClaML>", "ClaML");
        eof_in("<ClaML><Class code=\"A\"><Rubric kind=\"k\">", "Rubric");
        eof_in("<ClaML><Class code=\"A\"><Rubric><Label>x", "Label");
        eof_in("<ClaML><Title>x", "Title");
        eof_in("<ClaML><ModifierClass code=\"M\">", "ModifierClass");
        eof_in(
            "<ClaML><ModifierClass code=\"M\"><Modifier code=\"m\">",
            "Modifier",
        );
        eof_in("<ClaML><Identifier><a>", "element");
    }

    #[test]
    fn unknown_elements_are_skipped_at_every_level() {
        let xml = "<ClaML><Meta><a><b/></a></Meta><Unknown/>\
            <Class code=\"A\"><Extra><x/></Extra><Unknown/>\
            <Rubric kind=\"k\"><Extra><y/></Extra><Unknown/></Rubric></Class>\
            <ModifierClass code=\"M\"><Extra/><Extra><z/></Extra>\
            <Modifier code=\"m\"><Extra><w/></Extra><Unknown/></Modifier></ModifierClass></ClaML>";
        let doc = parse(xml).unwrap();
        assert_eq!(doc.classes().len(), 1);
        assert_eq!(doc.classes()[0].rubrics().len(), 1);
        assert_eq!(doc.modifier_classes()[0].modifiers().len(), 1);
    }

    #[test]
    fn self_closing_elements_build_empty_values() {
        let xml = "<ClaML><Class code=\"A\" kind=\"block\"/><ModifierClass code=\"M\"/>\
            <Class code=\"B\"><Rubric kind=\"r\"/><SuperClass code=\"A\"/><SubClass code=\"C\"/></Class>\
            <Class code=\"D\"><Rubric kind=\"r\"><Label xml:lang=\"fr\"/><Label/></Rubric></Class>\
            <ModifierClass code=\"N\"><Rubric kind=\"r\"/><Modifier code=\"m\"/></ModifierClass>\
            <Class code=\"E\"><Other/></Class>\
            <ModifierClass code=\"O\"><Other/></ModifierClass>\
            <Other/></ClaML>";
        let doc = parse(xml).unwrap();
        assert_eq!(doc.classes()[0].kind(), "block");
        assert_eq!(doc.classes()[1].super_classes(), ["A"]);
        assert_eq!(doc.classes()[1].sub_classes(), ["C"]);
        let labels = doc.classes()[2].rubrics()[0].labels();
        assert_eq!(labels[0].lang(), "fr");
        assert_eq!(labels[0].text(), "");
        assert_eq!(doc.modifier_classes()[1].modifiers()[0].rubrics().len(), 0);
        assert_eq!(doc.modifier_classes()[1].rubrics()[0].kind(), "r");
        assert_eq!(parse("<ClaML><Title/></ClaML>").unwrap().title(), Some(""));
        assert_eq!(
            parse("<ClaML><Title/></ClaML>").unwrap().title(),
            parse("<ClaML><Title></Title></ClaML>").unwrap().title()
        );
        assert_eq!(
            parse("<ClaML><Title>First</Title><Title/></ClaML>")
                .unwrap()
                .title(),
            Some("")
        );
    }

    #[test]
    fn self_closing_rubrics_and_other_elements_are_told_apart() {
        let xml = "<ClaML><Class code=\"A\"><Rubric kind=\"r\"><Other/><Label/></Rubric></Class>\
            <Modifier code=\"M\"><Other/><Rubric kind=\"r\"/></Modifier></ClaML>";
        let doc = parse(xml).unwrap();
        assert_eq!(doc.classes()[0].rubrics()[0].labels().len(), 1);
        assert_eq!(doc.modifiers()[0].rubrics().len(), 1);
        assert_eq!(doc.modifiers()[0].rubrics()[0].kind(), "r");
    }

    #[test]
    fn start_end_pairs_for_super_and_sub_classes_are_recorded() {
        let xml = "<ClaML><Class code=\"A\"><SuperClass code=\"P\"></SuperClass>\
            <SubClass code=\"S\"></SubClass></Class></ClaML>";
        let doc = parse(xml).unwrap();
        assert_eq!(doc.classes()[0].super_classes(), ["P"]);
        assert_eq!(doc.classes()[0].sub_classes(), ["S"]);
    }

    #[test]
    fn entities_cdata_and_nested_markup_flatten_into_label_text() {
        let xml =
            "<ClaML><Title>T &amp; U &#65; &custom;<b>in</b><![CDATA[<raw>]]></Title></ClaML>";
        assert_eq!(parse(xml).unwrap().title(), Some("T & U A &custom;in<raw>"));
    }

    #[test]
    fn xml_characters_are_checked_in_literals_and_references() {
        for invalid in [
            "\0", "\u{1}", "\u{B}", "\u{C}", "\u{1F}", "\u{FFFE}", "\u{FFFF}", "&#1;", "&#xB;",
            "&#31;", "&#xFFFF;",
        ] {
            for xml in [
                format!("<ClaML><Title>a{invalid}b</Title></ClaML>"),
                format!("<ClaML><Class code='A{invalid}'/></ClaML>"),
                format!("<ClaML><Other><Meta value='{invalid}'/></Other></ClaML>"),
                format!("<ClaML><Other>{invalid}</Other></ClaML>"),
            ] {
                assert!(
                    matches!(parse(&xml), Err(ClamlError::Xml { .. })),
                    "{xml:?}"
                );
            }
        }
        for xml in [
            "<!--\u{1}--><ClaML/>",
            "<ClaML/><?test \u{1}?>",
            "<ClaML><Title><![CDATA[\u{1}]]></Title></ClaML>",
        ] {
            assert!(matches!(parse(xml), Err(ClamlError::Xml { .. })), "{xml:?}");
        }
    }

    #[test]
    fn malformed_text_is_rejected_even_when_skipped() {
        for invalid in [
            "&#xZZ;",
            "&#xD800;",
            "&#1114112;",
            "&1name;",
            "&a$;",
            "a]]>b",
        ] {
            for content in [
                invalid.to_owned(),
                format!("<Other><Meta>{invalid}</Meta></Other>"),
                format!("<Class code='A'><SuperClass code='B'>{invalid}</SuperClass></Class>"),
                format!(
                    "<Class code='A'><Rubric><Label><Term>{invalid}</Term></Label></Rubric></Class>"
                ),
            ] {
                let xml = format!("<ClaML>{content}</ClaML>");
                assert!(matches!(parse(&xml), Err(ClamlError::Xml { .. })), "{xml}");
            }
        }
    }

    #[test]
    fn invalid_skipped_reference_reports_its_byte_position_through_both_entry_points() {
        let prefix = "<ClaML><Other>é&#1;";
        let expected = u64::try_from(prefix.len()).unwrap();
        let xml = format!("{prefix}</Other></ClaML>");
        for result in [parse(&xml), ClamlDocument::from_reader(xml.as_bytes())] {
            assert!(matches!(
                result,
                Err(ClamlError::Xml { position, .. }) if position == expected
            ));
        }
    }

    #[test]
    fn xml_character_boundaries_and_literal_reference_syntax_are_preserved() {
        let doc = parse(
            "<!--&#1;--><ClaML><?test &#1;?><Title>A&#9;&#10;&#13;&#x20;&#xD7FF;\
             &#xE000;&#xFFFD;&#x10000;&#x10FFFF;&é:nom;]]&gt;<![CDATA[&#1;]]>Z</Title>\
             <Class code='A&#x9;&#13;&#xA;Z'/></ClaML>",
        )
        .unwrap();
        assert_eq!(
            doc.title(),
            Some("A\t\n\r \u{D7FF}\u{E000}\u{FFFD}\u{10000}\u{10FFFF}&é:nom;]]>&#1;Z")
        );
        assert_eq!(doc.classes()[0].code(), "A\t\r\nZ");
    }

    #[test]
    fn missing_code_attributes_are_errors_for_every_element() {
        for (xml, element) in [
            ("<ClaML><Class/></ClaML>", "Class"),
            ("<ClaML><Modifier/></ClaML>", "Modifier"),
            (
                "<ClaML><Class code='A'><ModifiedBy/></Class></ClaML>",
                "ModifiedBy",
            ),
            (
                "<ClaML><Class code='A'><SuperClass/></Class></ClaML>",
                "SuperClass",
            ),
            (
                "<ClaML><Class code='A'><SuperClass></SuperClass></Class></ClaML>",
                "SuperClass",
            ),
            (
                "<ClaML><Class code='A'><SubClass/></Class></ClaML>",
                "SubClass",
            ),
            (
                "<ClaML><Class code='A'><SubClass></SubClass></Class></ClaML>",
                "SubClass",
            ),
            ("<ClaML><Class></Class></ClaML>", "Class"),
            ("<ClaML><ModifierClass/></ClaML>", "ModifierClass"),
            (
                "<ClaML><ModifierClass></ModifierClass></ClaML>",
                "ModifierClass",
            ),
            (
                "<ClaML><ModifierClass code=\"M\"><Modifier/></ModifierClass></ClaML>",
                "Modifier",
            ),
            (
                "<ClaML><ModifierClass code=\"M\"><Modifier></Modifier></ModifierClass></ClaML>",
                "Modifier",
            ),
        ] {
            match parse(xml) {
                Err(ClamlError::MissingAttribute {
                    element: found,
                    attribute,
                    ..
                }) => {
                    assert_eq!((found, attribute), (element, "code"));
                }
                other => panic!("{xml}: {other:?}"),
            }
        }
    }

    #[test]
    fn duplicate_attributes_are_rejected_in_any_order() {
        for content in [
            "<Class code='A00' kind='category' code='B00'/>",
            "<Class code='A00' code='B00' kind='category'></Class>",
            "<Class kind='a' code='A00' kind='b'/>",
            "<ModifierClass code='M' modifier='X' code='N'></ModifierClass>",
            "<Modifier code='M' code='N'/>",
            "<Class code='A00'><Rubric kind='a' kind='b'/></Class>",
            "<Class code='A00'><Rubric><Label xml:lang='en' xml:lang='fr'/></Rubric></Class>",
            "<Class code='A00' kind='category' broken/>",
            "<Class code='&#xZZ;'/>",
            "<Title a='1' a='2'/>",
        ] {
            let xml = format!("<ClaML>{content}</ClaML>");
            assert!(matches!(parse(&xml), Err(ClamlError::Xml { .. })), "{xml}");
        }
        for tag in ["SuperClass", "SubClass", "ModifiedBy"] {
            for end in ["/>".to_string(), format!("></{tag}>")] {
                let xml = format!(
                    "<ClaML><Class code='A00'><{tag} code='B00' code='C00'{end}</Class></ClaML>"
                );
                assert!(matches!(parse(&xml), Err(ClamlError::Xml { .. })), "{xml}");
            }
        }
    }

    #[test]
    fn malformed_xml_and_bad_attributes_are_errors() {
        for xml in [
            "<ClaML><Class code=\"A\"></Wrong></ClaML>",
            "<ClaML><Class code=\"A\" code=\"B\"/></ClaML>",
            "<ClaML><Class code=A/></ClaML>",
            "<ClaML><Title>&#xZZ;</Title></ClaML>",
            "<ClaML><Title>&#1114112;</Title></ClaML>",
            "<ClaML><Class code=\"A00\"kind=\"category\"/></ClaML>",
            "<ClaML><Class code='A00'kind='category'/></ClaML>",
            "<ClaML><Class code=\"A00\" extra=\"a<b\"/></ClaML>",
            "<ClaML><Class code='A00' extra='a<b'/></ClaML>",
            "<ClaML><Other extra=\"a<b\"/></ClaML>",
            "<ClaML><Class code=\"A00\" extra=\"&#xD800;\"/></ClaML>",
            "<ClaML/><??>",
            "<ClaML/><?9bad?>",
            "<ClaML/><?bad$?>",
            "<ClaML/><?XmL version=\"1.0\"?>",
            "<ClaML><?9bad?></ClaML>",
            "<ClaML><?xml version='1.0'?></ClaML>",
            "<ClaML><Other><?xml version='1.0'?></Other></ClaML>",
            "<ClaML><Title><!DOCTYPE ClaML></Title></ClaML>",
            "<!DOCTYPE ClaML><!DOCTYPE ClaML><ClaML/>",
            "<ClaML><9bad/></ClaML>",
            "<ClaML><Other><bad$/></Other></ClaML>",
            "<ClaML><Title><9bad>text</9bad></Title></ClaML>",
            "<ClaML><Other 9bad='value'/></ClaML>",
            "<ClaML><Class code='A00' bad$='value'/></ClaML>",
            " <?xml version=\"1.0\"?><ClaML/>",
        ] {
            assert!(
                matches!(parse(xml), Err(ClamlError::Xml { .. })),
                "expected Xml error for {xml}, got {:?}",
                parse(xml)
            );
        }

        // Valid spaced attributes, escaped '<' in unknown attribute, and valid PIs.
        let doc = parse("<?target data?><ClaML><Class code=\"A00\" kind=\"category\" extra=\"a&lt;b\"/></ClaML><?target?>").unwrap();
        assert_eq!(doc.classes().len(), 1);
        assert_eq!(doc.classes()[0].code(), "A00");
        assert_eq!(doc.classes()[0].kind(), "category");
    }
}
