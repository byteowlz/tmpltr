// =============================================================================
// tmpltr Helper Library for Typst Templates
// Version: 1.0.0
//
// This library provides helper functions for tmpltr templates to:
// - Parse data from CLI input
// - Access brand configuration (colors, logos, fonts)
// - Mark editable fields and blocks
// - Render markdown content
// =============================================================================

// -----------------------------------------------------------------------------
// DATA ACCESS
// -----------------------------------------------------------------------------

/// Get parsed data from tmpltr CLI input.
/// Returns empty dictionary if no data is provided.
#let tmpltr-data() = {
  let raw = sys.inputs.at("data", default: "{}")
  // Modern Typst: pass bytes directly to json() instead of using json.decode()
  json(bytes(raw))
}

/// Safely get a nested value from data using dot-path notation.
/// Example: get(data, "workshop.title", default: "Untitled")
#let get(data, path, default: none) = {
  let parts = if type(path) == str { path.split(".") } else { path }
  let current = data
  
  for part in parts {
    if type(current) == dictionary {
      current = current.at(part, default: none)
      if current == none {
        return default
      }
    } else {
      return default
    }
  }
  
  if current == none { default } else { current }
}

// -----------------------------------------------------------------------------
// BRAND HELPERS
// -----------------------------------------------------------------------------

/// Get a brand color by name with fallback.
/// Example: brand-color(data, "primary", default: "#000000")
#let brand-color(data, name, default: "#000000") = {
  let colors = get(data, "brand.colors", default: (:))
  colors.at(name, default: default)
}

/// Get logo path for a variant with fallback.
/// Example: brand-logo(data, variant: "primary", default: none)
#let brand-logo(data, variant: "primary", default: none) = {
  let logos = get(data, "brand.logos", default: (:))
  logos.at(variant, default: default)
}

/// Render a brand logo image with fallback placeholder.
/// Example: brand-logo-image(data, variant: "primary", width: 4cm)
#let brand-logo-image(data, variant: "primary", width: 4cm, fallback: none) = {
  let logo-path = brand-logo(data, variant: variant, default: none)
  
  if logo-path != none {
    image(logo-path, width: width)
  } else if fallback != none {
    fallback
  } else {
    // Default placeholder
    rect(
      width: width,
      height: width * 0.4,
      stroke: 0.5pt + luma(200),
      inset: 4pt,
      align(center + horizon)[
        #text(fill: luma(150), size: 9pt)[\[Logo\]]
      ]
    )
  }
}

/// Get font family for a usage category with fallback.
/// Example: brand-font(data, usage: "body", default: "Arial")
#let brand-font(data, usage: "body", default: "Arial") = {
  let typography = get(data, "brand.typography", default: (:))
  let font-config = typography.at(usage, default: (:))
  
  if type(font-config) == dictionary {
    font-config.at("family", default: default)
  } else if type(font-config) == str {
    font-config
  } else {
    default
  }
}

/// Get contact information field with fallback.
/// Example: brand-contact(data, "email", default: "")
#let brand-contact(data, field, default: "") = {
  let contact = get(data, "brand.contact", default: (:))
  contact.at(field, default: default)
}

// -----------------------------------------------------------------------------
// EDITABLE FIELDS
// -----------------------------------------------------------------------------

// Every editable marker also emits an invisible slot record:
//
//   metadata((fieldKey, label, slotKind, description, styleGuide,
//             contextSources, required, mustBeExact,     // Optimaite SlotMeta
//             marker, valueType, format,                   // tmpltr marker info
//             page, x, y, width, height))<tmpltr-slot>     // anchor in pt
//
// The record adds no visible content, so rendering is unchanged. Read the
// records with `tmpltr slots <content.toml>` (or
// `typst eval 'query(<tmpltr-slot>).map(it => it.value)' --in <file.typ>`).
// `x`/`y` is where the marker sits in the layout: the baseline at the start of
// an inline value, or the top-left corner when the value is a block.
// `width`/`height` are the measured size of an `editable` value and `none` for
// `editable-block`, whose size depends on the surrounding layout.

#let _slot-kinds = ("data", "authored")

#let _round-pt(length) = calc.round(length.pt(), digits: 2)

#let _emit-slot(record, measured: none) = context {
  let pos = here().position()
  let size = if measured == none { none } else { measure(measured) }
  [#metadata(record + (
    page: pos.page,
    x: _round-pt(pos.x),
    y: _round-pt(pos.y),
    width: if size == none { none } else { _round-pt(size.width) },
    height: if size == none { none } else { _round-pt(size.height) },
  ))<tmpltr-slot>]
}

#let _slot-record(id, marker, label, slot-kind, description, style-guide, context-sources, required, must-be-exact) = {
  assert(
    slot-kind in _slot-kinds,
    message: marker + "(\"" + id + "\"): slot-kind must be \"data\" or \"authored\", got " + repr(slot-kind),
  )
  (
    fieldKey: id,
    label: label,
    slotKind: slot-kind,
    description: description,
    styleGuide: style-guide,
    contextSources: context-sources,
    required: required,
    mustBeExact: must-be-exact,
    marker: marker,
  )
}

/// Mark an inline field as editable and emit its slot record.
/// Renders the value (or `default` when the value is empty).
/// Example: editable("invoice.number", g("invoice.number"), label: "Invoice no.", must-be-exact: true)
#let editable(
  id,
  value,
  type: "text",
  default: none,
  label: none,
  slot-kind: "data",
  description: none,
  style-guide: none,
  context-sources: none,
  required: false,
  must-be-exact: false,
) = {
  let display-value = if value == none or value == "" { default } else { value }
  let record = _slot-record(id, "editable", label, slot-kind, description, style-guide, context-sources, required, must-be-exact)
  _emit-slot(record + (valueType: type, format: none), measured: [#display-value])
  display-value
}

/// Mark a content block as editable and emit its slot record.
/// Blocks default to `slot-kind: "authored"`; `label` defaults to `title`.
/// Example: editable-block("intro", title: "Introduction", format: "markdown")[Content here]
#let editable-block(
  id,
  title: none,
  format: "text",
  label: none,
  slot-kind: "authored",
  description: none,
  style-guide: none,
  context-sources: none,
  required: false,
  must-be-exact: false,
  body,
) = {
  let record = _slot-record(id, "editable-block", if label == none { title } else { label }, slot-kind, description, style-guide, context-sources, required, must-be-exact)
  _emit-slot(record + (valueType: none, format: format))
  if title != none {
    [*#title*]
    linebreak()
  }
  body
}

// -----------------------------------------------------------------------------
// MARKDOWN RENDERING
// -----------------------------------------------------------------------------

/// Render markdown content (already converted to Typst by tmpltr).
/// This is a passthrough for pre-processed content.
#let md(content) = {
  if type(content) == str {
    eval(content, mode: "markup")
  } else {
    content
  }
}

// -----------------------------------------------------------------------------
// TABLE RENDERING
// -----------------------------------------------------------------------------

/// Render a table from block data.
/// Expects a dictionary with "columns" (array of headers) and "rows" (array of arrays).
/// Example: render-table(get(data, "blocks.timeline"))
#let render-table(block-data) = {
  if block-data == none {
    return []
  }
  
  let columns = block-data.at("columns", default: ())
  let rows = block-data.at("rows", default: ())
  
  if columns.len() == 0 {
    return []
  }
  
  table(
    columns: columns.len() * (1fr,),
    stroke: 0.5pt,
    // Header row
    ..columns.map(c => [*#c*]),
    // Data rows
    ..rows.flatten().map(cell => [#cell])
  )
}
