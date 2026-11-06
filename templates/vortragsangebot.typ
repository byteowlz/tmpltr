// =============================================================================
// Vortragsangebot / Speaker Offer
// @description: Angebot für Keynotes, Vorträge und Workshops (Speaker-Angebot)
// @version: 1.0.0
// Usage: tmpltr compile angebot.toml --brand byteowlz -o angebot.pdf
//
// Layout: moderner Briefkopf, Meta-Streifen, Empfänger-/Ansprechpartner-Block,
// Leistungsumfang, Honorartabelle mit USt-Ausweis, optionale Zusatzleistungen,
// Konditionen und Unterschrift. Optionaler Anhang (Kurzvita) als zweite Seite.
// =============================================================================

#import "@local/tmpltr-lib:1.0.0": tmpltr-data, editable, get, brand-color, brand-logo, brand-font

#let data = tmpltr-data()

// -----------------------------------------------------------------------------
// Brand
// -----------------------------------------------------------------------------
#let logo-path = brand-logo(data, variant: "primary", default: none)
#let body-font = brand-font(data, usage: "body", default: "Helvetica Neue")
#let heading-font = brand-font(data, usage: "heading", default: body-font)
// Palette switches (content: [style] monochrome = true / compact = true)
#let monochrome = get(data, "style.monochrome", default: false)
#let compact = get(data, "style.compact", default: false)

#let primary = if monochrome { luma(0) } else { rgb(brand-color(data, "primary", default: "#0f172a")) }
#let secondary = if monochrome { luma(100) } else { rgb(brand-color(data, "secondary", default: "#64748b")) }
#let accent = if monochrome { luma(0) } else { rgb(brand-color(data, "accent", default: "#38bdf8")) }
#let text-color = if monochrome { luma(0) } else { rgb(brand-color(data, "text", default: "#0b1120")) }

// Vertical rhythm scale
#let g = if compact { 0.62 } else { 1.0 }
#let base-size = if compact { 9.4pt } else { 10pt }

#let contact = get(data, "brand.contact", default: (:))
#let company = contact.at("company", default: data.at("brand", default: (:)).at("name", default: ""))
#let legal-form = contact.at("legal-form", default: "")
#let company-name = if legal-form != "" { company + " " + legal-form } else { company }
#let street = contact.at("street", default: "")
#let postal-code = contact.at("postal-code", default: "")
#let city = contact.at("city", default: "")
#let email = contact.at("email", default: "")
#let phone = contact.at("phone", default: "")
#let website = contact.at("website", default: "")
#let brand-people = contact.at("people", default: ())

// -----------------------------------------------------------------------------
// Content accessors
// -----------------------------------------------------------------------------
#let offer-number = get(data, "offer.number", default: "")
#let offer-date = get(data, "offer.date", default: "")
#let valid-until = get(data, "offer.valid-until", default: "")
#let title = get(data, "offer.title", default: "")
#let subtitle = get(data, "offer.subtitle", default: "")
#let salutation = get(data, "offer.salutation", default: "Sehr geehrte Damen und Herren,")
#let intro = get(data, "offer.intro", default: "")
#let closing = get(data, "offer.closing", default: "Wir freuen uns auf Ihre Rückmeldung.")
#let closure = get(data, "offer.closure", default: "Mit freundlichen Grüßen")

#let recipient-name = get(data, "recipient.name", default: "")
#let recipient-contact = get(data, "recipient.contact", default: "")
#let recipient-street = get(data, "recipient.street", default: "")
#let recipient-city = get(data, "recipient.city", default: "")

#let sender-name = get(data, "sender.name", default: "")
#let sender-role = get(data, "sender.role", default: "")
#let sender-phone = get(data, "sender.phone", default: phone)
#let sender-email = get(data, "sender.email", default: email)

#let tax-rate = get(data, "pricing.vat-rate", default: 19)
#let price-net = get(data, "pricing.net", default: "")
#let price-currency = get(data, "pricing.currency", default: "€")
#let price-note = get(data, "pricing.note", default: "")
#let price-total-override = get(data, "pricing.gross", default: "")

#let included = get(data, "scope.included", default: ())
#let excluded = get(data, "scope.not-included", default: ())

// -----------------------------------------------------------------------------
// Helpers
// -----------------------------------------------------------------------------
#let pad2(n) = if n < 10 { "0" + str(n) } else { str(n) }

#let fmt-money(value) = {
  let v = if type(value) == str { float(value) } else { value }
  let cents = calc.round(v * 100)
  let negative = cents < 0
  let abs-cents = calc.abs(cents)
  let whole = int(calc.floor(abs-cents / 100))
  let rest = int(abs-cents - whole * 100)
  let digits = str(whole)
  let chars = digits.clusters()
  let n = chars.len()
  let out = ()
  for (i, c) in chars.enumerate() {
    if i > 0 and calc.rem(n - i, 3) == 0 { out.push(".") }
    out.push(c)
  }
  (if negative { "-" } else { "" }) + out.join("") + "," + pad2(rest)
}

#let has-net = price-net != ""
#let net-value = if has-net { float(price-net) } else { 0.0 }
#let vat-value = net-value * tax-rate / 100
#let gross-value = net-value + vat-value
#let gross-display = if price-total-override != "" { price-total-override } else if has-net { fmt-money(gross-value) } else { "" }

#let section-title(label) = {
  v(0.32cm * g)
  text(font: heading-font, size: 10.5pt, weight: "bold", fill: primary)[#upper(label)]
  v(0.12cm * g)
  line(length: 100%, stroke: 0.9pt + accent)
  v(0.2cm * g)
}

#let detail-row(label, value) = grid(
  columns: (3.6cm, 1fr),
  column-gutter: 0.4cm,
  align: (left, left),
  text(size: 9pt, fill: secondary)[#label],
  text(size: base-size)[#value],
)

#let bullet-list(items) = {
  for item in items {
    grid(
      columns: (0.42cm, 1fr),
      column-gutter: 0.1cm,
      align: (left, top),
      box(text(fill: primary, size: 5.5pt, baseline: 1.6pt)[#sym.square.filled], height: 0.45em),
      text(size: base-size)[#item],
    )
    v(0.07cm * g)
  }
}

#let meta-box(label, value) = if monochrome {
  rect(stroke: 0.8pt + luma(0), inset: 8pt, width: 100%)[
    #text(size: 7.5pt, fill: secondary)[#upper(label)]
    #linebreak()
    #text(size: 10.5pt, weight: "bold", fill: luma(0))[#value]
  ]
} else {
  rect(fill: primary, inset: 8pt, radius: 2pt, width: 100%)[
    #text(size: 7.5pt, fill: white)[#upper(label)]
    #linebreak()
    #text(size: 10.5pt, weight: "bold", fill: white)[#value]
  ]
}

#set page(
  paper: "a4",
  margin: (top: if compact { 1.25cm } else { 1.6cm }, right: 2cm, bottom: if compact { 1.45cm } else { 1.8cm }, left: 2cm),
  numbering: "1 / 1",
  number-align: center + bottom,
  footer: context [
    #line(length: 100%, stroke: 0.5pt + secondary)
    #v(0.15cm)
    #grid(
      columns: (1fr, auto),
      align: (left, right),
      text(size: 7.5pt, fill: secondary)[
        #company-name
        #if street != "" [ · #street]
        #if postal-code != "" or city != "" [ · #postal-code #city]
        #if phone != "" [ · #phone]
        #if email != "" [ · #email]
        #if website != "" [ · #website]
      ],
      text(size: 7.5pt, fill: secondary)[Seite #counter(page).display()],
    )
  ],
)

#set text(font: body-font, size: base-size, lang: "de", fill: text-color)
#set par(justify: true, leading: if compact { 0.58em } else { 0.66em })

// -----------------------------------------------------------------------------
// Letterhead
// -----------------------------------------------------------------------------
#grid(
  columns: (1fr, auto),
  column-gutter: 1cm,
  align: (left, right),
  [
    #if logo-path != none {
      image(logo-path, width: 4.2cm)
    } else {
      text(font: heading-font, size: 15pt, weight: "bold", fill: primary)[#company-name]
    }
  ],
  [
    #align(right)[
      #text(font: heading-font, size: 18pt, weight: "bold", fill: primary)[ANGEBOT]
      #v(0.05cm)
      #if offer-number != "" [
        #text(size: 9pt, fill: secondary)[Nr. #offer-number]
      ]
    ]
  ],
)

#v(0.2cm * g)
#line(length: 100%, stroke: 1.4pt + primary)
#v(0.4cm * g)

// Meta strip
#grid(
  columns: (1fr, 1fr, 1fr),
  column-gutter: 0.22cm,
  meta-box("Angebotsnummer", if offer-number != "" { offer-number } else { "—" }),
  meta-box("Datum", if offer-date != "" { offer-date } else { "—" }),
  meta-box("Gültig bis", if valid-until != "" { valid-until } else { "—" }),
)

#v(0.45cm * g)

// Recipient + contact
#grid(
  columns: (1fr, 5.2cm),
  column-gutter: 0.8cm,
  align: (left, top),
  [
    #text(size: 7.5pt, fill: secondary)[EMPFÄNGER]
    #v(0.15cm)
    #text(size: 10.5pt, weight: "bold")[#recipient-name]
    #if recipient-contact != "" [
      #linebreak()
      #text(size: 10pt)[#recipient-contact]
    ]
    #if recipient-street != "" [
      #linebreak()
      #text(size: 10pt)[#recipient-street]
    ]
    #if recipient-city != "" [
      #linebreak()
      #text(size: 10pt)[#recipient-city]
    ]
  ],
  [
    #if sender-name != "" [
      #text(size: 7.5pt, fill: secondary)[IHR ANSPRECHPARTNER]
      #v(0.15cm)
      #text(size: 10pt, weight: "bold")[#sender-name]
      #if sender-role != "" [
        #linebreak()
        #text(size: 9pt, fill: secondary)[#sender-role]
      ]
      #if sender-phone != "" [
        #linebreak()
        #text(size: 9pt)[#sender-phone]
      ]
      #if sender-email != "" [
        #linebreak()
        #text(size: 9pt)[#sender-email]
      ]
      #if street != "" or postal-code != "" or city != "" [
        #linebreak()
        #v(0.12cm)
        #linebreak()
        #text(size: 8pt, fill: secondary)[
          #if street != "" [#street]
          #if postal-code != "" or city != "" [ · #postal-code #city]
        ]
      ]
    ]
  ],
)

#v(0.5cm * g)

// Title
#block(
  width: 100%,
  inset: (x: 0pt, y: 0.45cm * g),
  stroke: (left: 3pt + accent),
  [
    #pad(left: 0.45cm)[
      #text(font: heading-font, size: 15pt, weight: "bold", fill: primary)[#title]
      #if subtitle != "" [
        #v(0.2cm)
        #text(size: 10.5pt, fill: secondary)[#subtitle]
      ]
    ]
  ],
)

#v(0.4cm * g)

// Salutation + intro
#salutation

#if intro != "" [
  #v(0.25cm * g)
  #intro
]

// -----------------------------------------------------------------------------
// Scope
// -----------------------------------------------------------------------------
#if included.len() > 0 [
  #section-title("Leistungsumfang")
  #bullet-list(included)
]

#if excluded.len() > 0 [
  #v(0.1cm * g)
  #text(size: 9pt, fill: secondary)[_Nicht enthalten:_ #excluded.join(" · ")]
]

// -----------------------------------------------------------------------------
// Termin & Ort
// -----------------------------------------------------------------------------
#let event-rows = get(data, "event.rows", default: ())
#if event-rows.len() > 0 [
  #block(breakable: false)[
    #section-title("Termin und Ort")
    #for row in event-rows {
      detail-row(row.at("label", default: ""), row.at("value", default: ""))
      v(0.11cm * g)
    }
  ]
]

// -----------------------------------------------------------------------------
// Honorar
// -----------------------------------------------------------------------------
#section-title("Honorar")

#table(
  columns: (1fr, auto),
  stroke: none,
  inset: (x: 0pt, y: 4pt),
  [*Position*], [#align(right)[*Preis*]],
  table.hline(stroke: 0.6pt + secondary),
  ..get(data, "pricing.positions", default: ()).map(p => (
    [#p.at("label", default: "")],
    [#align(right)[#p.at("price", default: "")]],
  )).flatten(),
  table.hline(stroke: 0.6pt + secondary),
  [#text(size: 9pt, fill: secondary)[Nettobetrag]],
  [#align(right)[#text(size: 9pt, fill: secondary)[#if has-net { fmt-money(net-value) + " " + price-currency } else { "—" }]]],
  [#text(size: 9pt, fill: secondary)[zzgl. #tax-rate % USt.]],
  [#align(right)[#text(size: 9pt, fill: secondary)[#if has-net { fmt-money(vat-value) + " " + price-currency } else { "—" }]]],
  table.hline(stroke: 0.6pt + secondary),
  [#text(weight: "bold")[Gesamtbetrag]],
  [#align(right)[#text(weight: "bold")[#gross-display #if gross-display != "" { price-currency }]]],
)

#if price-note != "" [
  #v(0.2cm * g)
  #text(size: 9pt, fill: secondary)[#price-note]
]

// -----------------------------------------------------------------------------
// Optional extras
// -----------------------------------------------------------------------------
#let extras = get(data, "extras.positions", default: ())
#let extras-title = get(data, "extras.title", default: "Optionale Zusatzleistungen")
#if extras.len() > 0 [
  #section-title(extras-title)
  #table(
    columns: (1fr, auto),
    stroke: none,
    inset: (x: 0pt, y: 4pt),
    ..extras.map(p => (
      [#text(size: 10pt)[#p.at("label", default: "")]],
      [#align(right)[#text(size: 10pt)[#p.at("price", default: "")]]],
    )).flatten(),
  )
  #let extras-note = get(data, "extras.note", default: "")
  #if extras-note != "" [
    #v(0.1cm * g)
    #text(size: 9pt, fill: secondary)[#extras-note]
  ]
]

// -----------------------------------------------------------------------------
// Terms
// -----------------------------------------------------------------------------
#let terms = get(data, "terms.rows", default: ())
#if terms.len() > 0 [
  #block(breakable: false)[
    #section-title("Konditionen")
    #for row in terms {
      detail-row(row.at("label", default: ""), row.at("value", default: ""))
      v(0.11cm * g)
    }
  ]
]

// -----------------------------------------------------------------------------
// Notes / next steps
// -----------------------------------------------------------------------------
#let notes = get(data, "notes.items", default: ())
#if notes.len() > 0 [
  #section-title("Hinweise")
  #bullet-list(notes)
]

// -----------------------------------------------------------------------------
// Closing
// -----------------------------------------------------------------------------
#v(0.4cm * g)
#block(breakable: false)[
  #if closing != "" [#closing]

  #v(0.55cm * g)
  #closure

  #v(0.9cm * g)
  #grid(
    columns: (auto, 1fr),
    column-gutter: 0.4cm,
    align: (left, bottom),
    [
      #text(size: 10.5pt, weight: "bold")[#if sender-name != "" { sender-name } else { company-name }]
      #if sender-role != "" [
        #linebreak()
        #text(size: 9pt, fill: secondary)[#sender-role]
      ]
    ],
    [],
  )
]
