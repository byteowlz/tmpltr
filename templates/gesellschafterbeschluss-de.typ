// Gesellschafterbeschluss einer UG/GmbH (tmpltr edition)
//
// Usage:
//   tmpltr compile content.toml -o out.pdf
//   tmpltr compile content.toml --brand byteowlz -o out.pdf
//
// Beschluss des (alleinigen) Gesellschafters einer Gesellschaft, z. B. zur
// Genehmigung einer Darlehensaufnahme oder eines Vertrags mit
// Gesellschafternahe-Bezug (typischerweise als Anlage zu einem Vertrag).
//
// Datenstruktur:
//   beschluss:      { gesellschaft, strasse, plz_ort, register,
//                     gesellschafter, datum? }
//   anhang:         { referenz? }   // z. B. "Anlage 1 zum Darlehensvertrag vom ..."
//   beschluesse:    [ { titel, text }, ... ]
//   unterschrift:   { ort, datum?, unterzeichner, rolle }

#import "@local/tmpltr-lib:1.0.0": tmpltr-data, get, brand-color, brand-logo, brand-font

#let data = tmpltr-data()
#let g(path, default: "") = get(data, path, default: default)

#let beschluss = g("beschluss", default: (:))
#let anhang = g("anhang", default: (:))
#let beschluesse = g("beschluesse", default: ())
#let unterschrift = g("unterschrift", default: (:))

#let farbe-primary = brand-color(data, "primary", default: "#0f172a")
#let farbe-akzent = brand-color(data, "accent", default: "#38bdf8")
#let schrift = brand-font(data, usage: "body", default: "Helvetica Neue")
#let logo = brand-logo(data, variant: "primary", default: none)

#set page(paper: "a4", margin: (top: 2.6cm, bottom: 2.4cm, left: 2.6cm, right: 2.4cm),
  footer: context [
    #set text(size: 8pt, fill: gray.darken(30%))
    #align(center)[Gesellschafterbeschluss · #beschluss.at("gesellschaft", default: "") · Seite #counter(page).display()]
  ])
#set text(font: schrift, size: 10.5pt, lang: "de", fill: rgb("#0b1120"))
#set par(justify: true, leading: 0.62em)

#if logo != none {
  place(top + right, dx: 0cm, dy: -1.4cm, image(logo, width: 3.2cm))
}

#align(center)[
  #text(size: 16pt, weight: "bold", fill: rgb(farbe-primary))[Gesellschafterbeschluss]
  #v(2pt)
  #text(size: 10pt)[#beschluss.at("gesellschaft", default: "")] \
  #text(size: 9pt, fill: gray.darken(45%))[#beschluss.at("strasse", default: ""), #beschluss.at("plz_ort", default: "") · #beschluss.at("register", default: "")]
  #v(4pt)
  #line(length: 4cm, stroke: 1.2pt + rgb(farbe-akzent))
]

#if anhang.at("referenz", default: "") != "" [
  #v(6pt)
  #align(right)[#text(size: 9pt, fill: gray.darken(40%))[#anhang.at("referenz")]]
]

#v(14pt)

Der Gesellschafter der Gesellschaft, #beschluss.at("gesellschafter", default: ""),
hat am #if beschluss.at("datum", default: "") != "" [#beschluss.at("datum")] else [#line(length: 4cm, stroke: 0.6pt + luma(600))]
den folgenden Beschluss gefasst:

#v(8pt)
#let par-title(no, t) = [
  #v(8pt)
  #text(weight: "bold", fill: rgb(farbe-primary))[#no. #h(4pt) #t]
  #v(2pt)
]

#for (idx, b) in beschluesse.enumerate() [
  #par-title(idx + 1, b.at("titel", default: ""))
  #b.at("text", default: "")
  #v(4pt)
]

#v(24pt)
#unterschrift.at("ort", default: "Paderborn"), den #if unterschrift.at("datum", default: "") != "" [#unterschrift.at("datum")] else [#line(length: 4cm, stroke: 0.6pt + luma(600))]

#v(34pt)
#line(length: 90%, stroke: 0.7pt)
#v(1pt)
#text(size: 9pt)[#unterschrift.at("unterzeichner", default: "")] \
#text(size: 9pt, fill: gray.darken(40%))[#unterschrift.at("rolle", default: "Gesellschafter")]