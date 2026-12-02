//! Reads the UBL XSD files into a model the code generator works from.
//!
//! The UBL schemas are generated themselves and very regular, so this is not
//! a general XSD parser. It relies on three facts, and fails loudly when a
//! schema breaks one of them:
//!
//! - every `cbc` element is a simple content extension of an unqualified data
//!   type such as `udt:AmountType`;
//! - every aggregate and document type is one flat `xsd:sequence` of element
//!   references;
//! - every document schema declares exactly one root element.

use std::collections::BTreeMap;
use std::path::Path;

use roxmltree::{Document, Node};

const XSD: &str = "http://www.w3.org/2001/XMLSchema";
const CCTS: &str = "urn:un:unece:uncefact:documentation:2";

type LoadResult<T> = Result<T, Box<dyn std::error::Error>>;

/// The UBL data type behind a `cbc` element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DataType {
    Amount,
    BinaryObject,
    Code,
    Date,
    Identifier,
    Indicator,
    Measure,
    Numeric,
    Quantity,
    Text,
    Time,
}

impl DataType {
    /// Maps the base type of a `cbc` element, such as `udt:AmountType`.
    fn from_base(base: &str) -> Option<Self> {
        Some(match base.strip_prefix("udt:")? {
            "AmountType" => Self::Amount,
            "BinaryObjectType" | "GraphicType" | "PictureType" | "SoundType" | "VideoType" => {
                Self::BinaryObject
            }
            "CodeType" => Self::Code,
            "DateType" => Self::Date,
            "IdentifierType" => Self::Identifier,
            "IndicatorType" => Self::Indicator,
            "MeasureType" => Self::Measure,
            "NumericType" | "PercentType" | "RateType" | "ValueType" => Self::Numeric,
            "QuantityType" => Self::Quantity,
            "TextType" | "NameType" => Self::Text,
            "TimeType" => Self::Time,
            _ => return None,
        })
    }
}

/// What a field of an aggregate holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    /// A `cbc` leaf element of the given data type.
    Basic(DataType),
    /// A `cac` element; the string is the name of its aggregate type.
    Aggregate(String),
    /// The `ext:UBLExtensions` element every document starts with.
    Extensions,
}

/// One element reference inside an aggregate or document type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// Local name of the element, such as `ID`.
    pub element: String,
    pub kind: FieldKind,
    pub min_occurs: u32,
    /// `None` stands for `unbounded`.
    pub max_occurs: Option<u32>,
    /// The definition from the schema annotation.
    pub definition: String,
}

/// A complex type that groups elements: an aggregate or a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aggregate {
    /// Name of the type, such as `AddressType`.
    pub type_name: String,
    pub definition: String,
    pub fields: Vec<Field>,
}

/// A document schema: its root element plus the type behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentType {
    /// Local name of the root element, such as `Invoice`.
    pub root_element: String,
    pub namespace: String,
    pub body: Aggregate,
}

/// Everything the generator needs from one UBL release.
#[derive(Debug)]
pub struct Schema {
    pub aggregates: Vec<Aggregate>,
    pub documents: Vec<DocumentType>,
}

impl Schema {
    /// Loads the `common` and `maindoc` schemas below `xsd_dir`.
    pub fn load(xsd_dir: &Path) -> LoadResult<Self> {
        let basic = read_file(&xsd_dir.join("common/UBL-CommonBasicComponents-2.1.xsd"))?;
        let aggregate = read_file(&xsd_dir.join("common/UBL-CommonAggregateComponents-2.1.xsd"))?;

        let basic = Document::parse(&basic)?;
        let aggregate = Document::parse(&aggregate)?;
        let elements = Elements {
            basic: basic_elements(&basic)?,
            aggregate: element_types(&aggregate),
        };

        let aggregates = complex_types(&aggregate)
            .map(|node| read_aggregate(node, &elements))
            .collect::<LoadResult<Vec<_>>>()?;

        let mut documents = Vec::new();
        let mut paths: Vec<_> = std::fs::read_dir(xsd_dir.join("maindoc"))?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<_, _>>()?;
        // Directory order differs per platform; sorting keeps the output stable.
        paths.sort();
        for path in paths
            .iter()
            .filter(|path| path.extension().is_some_and(|extension| extension == "xsd"))
        {
            let text = read_file(path)?;
            documents.push(read_document(&Document::parse(&text)?, &elements)?);
        }

        Ok(Self {
            aggregates,
            documents,
        })
    }
}

/// The global element declarations that element references resolve against.
struct Elements {
    /// `cbc` element name to its data type.
    basic: BTreeMap<String, DataType>,
    /// `cac` element name to the name of its aggregate type.
    aggregate: BTreeMap<String, String>,
}

fn read_file(path: &Path) -> LoadResult<String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()).into())
}

fn xsd_children<'a>(node: Node<'a, 'a>, name: &'static str) -> impl Iterator<Item = Node<'a, 'a>> {
    node.children()
        .filter(move |child| child.has_tag_name((XSD, name)))
}

fn complex_types<'a>(document: &'a Document<'a>) -> impl Iterator<Item = Node<'a, 'a>> {
    xsd_children(document.root_element(), "complexType")
}

/// Maps each global element of a schema to the name of its type.
fn element_types(document: &Document<'_>) -> BTreeMap<String, String> {
    xsd_children(document.root_element(), "element")
        .filter_map(|element| {
            Some((
                element.attribute("name")?.to_owned(),
                element.attribute("type")?.to_owned(),
            ))
        })
        .collect()
}

/// Resolves every `cbc` element to the data type its complex type extends.
fn basic_elements(document: &Document<'_>) -> LoadResult<BTreeMap<String, DataType>> {
    let mut data_types = BTreeMap::new();
    for complex_type in complex_types(document) {
        let name = complex_type
            .attribute("name")
            .ok_or("complex type without a name")?;
        let base = complex_type
            .descendants()
            .find(|node| node.has_tag_name((XSD, "extension")))
            .and_then(|extension| extension.attribute("base"))
            .ok_or_else(|| format!("{name} does not extend a data type"))?;
        let data_type = DataType::from_base(base)
            .ok_or_else(|| format!("{name} has the unknown base {base}"))?;
        data_types.insert(name.to_owned(), data_type);
    }

    element_types(document)
        .into_iter()
        .map(|(element, type_name)| {
            let data_type = data_types
                .get(&type_name)
                .ok_or_else(|| format!("cbc:{element} has the undeclared type {type_name}"))?;
            Ok((element, *data_type))
        })
        .collect()
}

fn read_aggregate(complex_type: Node<'_, '_>, elements: &Elements) -> LoadResult<Aggregate> {
    let type_name = complex_type
        .attribute("name")
        .ok_or("complex type without a name")?
        .to_owned();
    let sequence = xsd_children(complex_type, "sequence")
        .next()
        .ok_or_else(|| format!("{type_name} is not a sequence"))?;

    let fields = sequence
        .children()
        .filter(Node::is_element)
        .map(|reference| read_field(reference, &type_name, elements))
        .collect::<LoadResult<Vec<_>>>()?;

    Ok(Aggregate {
        definition: definition(complex_type),
        type_name,
        fields,
    })
}

fn read_field(reference: Node<'_, '_>, owner: &str, elements: &Elements) -> LoadResult<Field> {
    let unsupported = || format!("{owner} holds something other than an element reference");
    if !reference.has_tag_name((XSD, "element")) {
        return Err(unsupported().into());
    }
    let (prefix, element) = reference
        .attribute("ref")
        .and_then(|name| name.split_once(':'))
        .ok_or_else(unsupported)?;

    let unknown = || format!("{owner} refers to the undeclared element {prefix}:{element}");
    let kind = match prefix {
        "cbc" => FieldKind::Basic(*elements.basic.get(element).ok_or_else(unknown)?),
        "cac" => FieldKind::Aggregate(elements.aggregate.get(element).ok_or_else(unknown)?.clone()),
        "ext" if element == "UBLExtensions" => FieldKind::Extensions,
        _ => return Err(unknown().into()),
    };

    Ok(Field {
        element: element.to_owned(),
        kind,
        min_occurs: occurs(reference, "minOccurs")?
            .ok_or_else(|| format!("{owner} has an unbounded minOccurs"))?,
        max_occurs: occurs(reference, "maxOccurs")?,
        definition: definition(reference),
    })
}

/// Reads `minOccurs` or `maxOccurs`; `None` stands for `unbounded`.
fn occurs(reference: Node<'_, '_>, attribute: &str) -> LoadResult<Option<u32>> {
    match reference.attribute(attribute) {
        // The XSD default for both attributes is 1.
        None => Ok(Some(1)),
        Some("unbounded") => Ok(None),
        Some(value) => Ok(Some(value.parse()?)),
    }
}

/// The `ccts:Definition` text of a type or element reference.
fn definition(node: Node<'_, '_>) -> String {
    xsd_children(node, "annotation")
        .flat_map(|annotation| annotation.descendants())
        .find(|node| node.has_tag_name((CCTS, "Definition")))
        .and_then(|definition| definition.text())
        .map_or_else(String::new, |text| {
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        })
}

fn read_document(document: &Document<'_>, elements: &Elements) -> LoadResult<DocumentType> {
    let schema = document.root_element();
    let namespace = schema
        .attribute("targetNamespace")
        .ok_or("document schema without target namespace")?;

    let mut roots = xsd_children(schema, "element");
    let (Some(root), None) = (roots.next(), roots.next()) else {
        return Err(format!("{namespace} does not declare exactly one root element").into());
    };
    let root_element = root
        .attribute("name")
        .ok_or("root element without a name")?;
    let type_name = root
        .attribute("type")
        .ok_or("root element without a type")?;

    let complex_type = complex_types(document)
        .find(|node| node.attribute("name") == Some(type_name))
        .ok_or_else(|| format!("{root_element} has the undeclared type {type_name}"))?;

    Ok(DocumentType {
        root_element: root_element.to_owned(),
        namespace: namespace.to_owned(),
        body: read_aggregate(complex_type, elements)?,
    })
}
