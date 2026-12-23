// Darlehensvertrag – Gesellschafterdarlehen einer UG (tmpltr edition)
//
// Usage:
//   tmpltr compile content.toml -o out.pdf
//   tmpltr compile content.toml --brand byteowlz -o out.pdf
//
// Verwendet fuer Darlehen von nahestehenden Personen/Gesellschaftern an eine
// Gesellschaft (UG/GmbH): mehrere Darlehensgeber, unverzinslich oder verzinst,
// Kuendigungsrecht je Anteil, optionaler § 181-BGB-Abschnitt fuer
// Doppelfunktion desvertreters, Unterschriftenblock pro Darlehensgeber.
//
// Datenstruktur (siehe beigelegtes Starter-TOML):
//   darlehensnehmer: { firma, strasse, plz_ort, register, vertretter,
//                      vertretter_funktion, befreit_von_181 }
//   darlehensgeber:  [ { name, geburtsdatum?, plz_ort, betrag }, ... ]
//   darlehen:        { zinssatz, kuendigungsfrist_monate, zweck, iban? }
//   anlagen:         { liste: [ "..." ] }
//   unterschrift:    { ort, datum? }

#import "@local/tmpltr-lib:1.0.0": tmpltr-data, get, brand-color, brand-logo, brand-font

#let data = tmpltr-data()
#let g(path, default: "") = get(data, path, default: default)

// ---------------------------------------------------------------------------
// Zahlformatierung (deutsche Schreibweise)
// ---------------------------------------------------------------------------

#let einser = ("null", "ein", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf", "zwölf", "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn", "achtzehn", "neunzehn")
#let zehner = ("", "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig")

#let _div(a, b) = calc.floor(a / b)
#let _rem(a, b) = a - b * _div(a, b)

#let unter-tausend(k) = {
  let h = _rem(_div(k, 100), 10)
  let z = _rem(k, 100)
  let teile = ()
  if h > 0 { teile.push(if h == 1 { "einhundert" } else { einser.at(h) + "hundert" }) }
  if z > 0 {
    if z < 20 {
      teile.push(einser.at(z))
    } else {
      let zg = _div(z, 10)
      let e = _rem(z, 10)
      if e > 0 { teile.push(einser.at(e) + "und") }
      teile.push(zehner.at(zg))
    }
  }
  teile.join("")
}

#let zahl-wort(k) = {
  k = int(k)
  if k == 0 { return "null" }
  let millionen = _div(k, 1000000)
  let rest = _rem(k, 1000000)
  let teile = ()
  if millionen > 0 {
    teile.push(if millionen == 1 { "eine Million" } else { unter-tausend(millionen) + " Millionen" })
  }
  if rest >= 1000 {
    let tausend = _div(rest, 1000)
    rest = _rem(rest, 1000)
    teile.push(if tausend == 1 { "eintausend" } else { unter-tausend(tausend) + "tausend" })
  }
  if rest > 0 { teile.push(unter-tausend(rest)) }
  teile.join("")
}

#let geld(x) = {
  let v = calc.round(float(x), digits: 2)
  let i = int(v)
  let c = int(calc.round((v - i) * 100))
  if c == 100 { i += 1; c = 0 }
  let s = str(i)
  let out = ""
  let n = s.clusters().len()
  for (k, ch) in s.clusters().enumerate() {
    out += ch
    let rem = n - k - 1
    if rem > 0 and calc.rem(rem, 3) == 0 { out += "." }
  }
  out + "," + (if c < 10 { "0" } else { "" }) + str(c) + " €"
}

#let wort(x) = zahl-wort(int(x)) + " Euro"

// ---------------------------------------------------------------------------
// Daten
// ---------------------------------------------------------------------------

#let nehmer = g("darlehensnehmer", default: (:))
#let geber = g("darlehensgeber", default: ())
#let darlehen = g("darlehen", default: (:))
#let anlagen = g("anlagen.liste", default: ())
#let unterschrift = g("unterschrift", default: (:))
#let iban = darlehen.at("iban", default: "")

#let gesamt = {
  let s = 0.0
  for ge in geber { s += float(ge.at("betrag", default: 0)) }
  s
}
#let zinssatz = float(darlehen.at("zinssatz", default: 0))
#let frist = int(darlehen.at("kuendigungsfrist_monate", default: 3))
#let vertretter = nehmer.at("vertretter", default: "")
#let doppelt = {
  let d = false
  for ge in geber { if ge.at("name", default: "") == vertretter { d = true } }
  d
}

// ---------------------------------------------------------------------------
// Markenintegration
// ---------------------------------------------------------------------------

#let farbe-primary = brand-color(data, "primary", default: "#0f172a")
#let farbe-akzent = brand-color(data, "accent", default: "#38bdf8")
#let schrift = brand-font(data, usage: "body", default: "Helvetica Neue")
#let logo = brand-logo(data, variant: "primary", default: none)

#set page(paper: "a4", margin: (top: 2.6cm, bottom: 2.4cm, left: 2.6cm, right: 2.4cm),
  footer: context [
    #set text(size: 8pt, fill: gray.darken(30%))
    #align(center)[Darlehensvertrag · Seite #counter(page).display()]
  ])
#set text(font: schrift, size: 10.5pt, lang: "de", fill: rgb("#0b1120"))
#set par(justify: true, leading: 0.62em)

#if logo != none {
  place(top + right, dx: 0cm, dy: -1.4cm, image(logo, width: 3.2cm))
}

#align(center)[
  #text(size: 17pt, weight: "bold", fill: rgb(farbe-primary))[Darlehensvertrag]
  #v(2pt)
  #text(size: 9.5pt, fill: gray.darken(45%))[Gesellschafterdarlehen — §§ 488 ff. BGB]
  #v(4pt)
  #line(length: 4cm, stroke: 1.2pt + rgb(farbe-akzent))
]
#v(14pt)

Zwischen

#pad(left: 1.2cm)[
  *#nehmer.at("firma", default: "")* \
  #nehmer.at("strasse", default: ""), #nehmer.at("plz_ort", default: "") \
  #text(size: 9pt)[#nehmer.at("register", default: "")] \
  vertreten durch #vertretter, #nehmer.at("vertreter_funktion", default: "") \
  #text(size: 9pt, fill: gray.darken(40%))[— nachfolgend „Darlehensnehmerin“ —]
]

und

#for (idx, ge) in geber.enumerate() [
  #pad(left: 1.2cm)[
    #(idx + 1). #text(weight: "bold")[#ge.at("name", default: "")]#if ge.at("geburtsdatum", default: "") != "" [, geboren am #ge.at("geburtsdatum")] \
    #ge.at("plz_ort", default: "") \
    #text(size: 9pt, fill: gray.darken(40%))[— nachfolgend „Darlehensgeber“ —]
  ]
  #v(4pt)
]

wird auf der Grundlage der folgenden Vereinbarungen Darlehensvertrag geschlossen:

#v(6pt)
#let par-title(no, t) = [
  #v(8pt)
  #text(weight: "bold", fill: rgb(farbe-primary))[§ #no #h(4pt) #t]
  #v(2pt)
]

#par-title(1)[Darlehensbetrag und Zweck]
Die Darlehensgeber gewähren der Darlehensnehmerin ein Darlehen in Höhe von
insgesamt *#geld(gesamt)* (*#wort(gesamt)*).

#for (idx, ge) in geber.enumerate() [
  #h(1em)– #text(weight: "bold")[#ge.at("name", default: "")]: *#geld(float(ge.at("betrag", default: 0)))* (#wort(float(ge.at("betrag", default: 0)))) \
]

Der Darlehensanspruch eines jeden Darlehensgebers entsteht in dem jeweils
genannten Betrag selbstständig. Die Darlehensgeber haften einander nicht für
den Darlehensbetrag des anderen.

Das Darlehen darf ausschließlich verwendet werden zur
#darlehen.at("zweck", default: "Verwendung ohne besondere Zweckbindung").

#par-title(2)[Auszahlung]
Die Auszahlung erfolgt durch Überweisung auf das Geschäftskonto der
Darlehensnehmerin#if iban != "" [ (IBAN #iban)]. Der Darlehensbetrag gilt mit dem
Zugang auf dem Konto der Darlehensnehmerin als gewährt.

#par-title(3)[Verzinsung]
#if zinssatz == 0 [
  Die Darlehen sind *unverzinslich*. Es entsteht insbesondere für die Dauer
  der Überlassung keine Zinsforderung. Die gesetzlichen Verzugszinsen
  (§§ 286, 288 BGB) bleiben unberührt.
] else [
  Die Darlehen werden mit *#(str(zinssatz).replace(".", ",")) % p. a.* verzinst.
  Die gesetzlichen Verzugszinsen (§§ 286, 288 BGB) bleiben unberührt.
]

#par-title(4)[Laufzeit und Kündigung]
Die Darlehen werden auf unbestimmte Zeit gewährt. Jeder Darlehensgeber ist
berechtigt, seinen Darlehensanteil mit einer Frist von *#frist Monaten* in
Textform zu kündigen; eine Teilkündigung ist zulässig. Die
Darlehensnehmerin ist jederzeit ohne Frist zur vorzeitigen Rückzahlung, auch
in Teilbeträgen, berechtigt.

#par-title(5)[Rückzahlung]
Rückzahlungen erfolgen auf das von dem jeweiligen Darlehensgeber in Textform
mitgeteilte Konto. Bei nicht bestimmten Teilrückzahlungen erfolgt die
Rückzahlung verhältnisgleich zu den offenen Darlehensbeträgen.

#par-title(6)[Vertretung; § 181 BGB]
Die Darlehensnehmerin wird durch #vertretter,
#nehmer.at("vertreter_funktion", default: "Geschäftsführer"), vertreten.
#if nehmer.at("befreit_von_181", default: false) and doppelt [
  Der Vertreter ist gemäß Satzung von den Beschränkungen des § 181 BGB
  befreit; er schließt diesen Vertrag sowohl in seiner Eigenschaft als
  gesetzlicher Vertreter der Darlehensnehmerin als auch in eigener Person als
  Darlehensgeber. Die Befreiung sowie die Genehmigung durch den Gesellschafter
  umfassen diese Doppelfunktion.
] else if nehmer.at("befreit_von_181", default: false) [
  Der Vertreter ist gemäß Satzung von den Beschränkungen des § 181 BGB
  befreit.
]

#par-title(7)[Schriftform]
Änderungen und Ergänzungen dieses Vertrags, einschließlich einer Änderung
dieser Klausel, bedürfen der Schriftform.

#par-title(8)[Salvatorische Klausel]
Sollte eine Bestimmung dieses Vertrags unwirksam sein oder werden, bleibt die
Wirksamkeit der übrigen Bestimmungen davon unberührt.

#par-title(9)[Anwendbares Recht; Gerichtsstand]
Auf diesen Vertrag findet deutsches Recht Anwendung. Ausschließlicher
Gerichtsstand, soweit zulässig, ist der Registerort der Darlehensnehmerin.

#if anlagen.len() > 0 [
  #par-title(10)[Schlussbestimmungen]
  Bestandteil dieses Vertrags sind:
  #for anlage in anlagen [
    #h(1em)– #anlage \
  ]
]

#v(20pt)
#unterschrift.at("ort", default: "Paderborn"), den #if unterschrift.at("datum", default: "") != "" [#unterschrift.at("datum")] else [#line(length: 4cm, stroke: 0.6pt + luma(600))]

#v(30pt)
#grid(columns: (1fr, 1fr), column-gutter: 2em,
  [
    #line(length: 90%, stroke: 0.7pt)
    #v(1pt)
    #text(size: 8.5pt)[*Darlehensnehmerin:* #nehmer.at("firma", default: "")] \
    #text(size: 8.5pt)[#vertretter (#nehmer.at("vertreter_funktion", default: ""))]
  ],
  [
    #line(length: 90%, stroke: 0.7pt)
    #v(1pt)
    #text(size: 8.5pt)[*Darlehensgeber:*] \
    #text(size: 8.5pt)[#geber.at(0, default: (:)).at("name", default: "")]
  ]
)

#if geber.len() > 1 [
  #v(24pt)
  #grid(columns: (1fr, 1fr), column-gutter: 2em,
    ..geber.slice(1).map(ge => [
      #line(length: 90%, stroke: 0.7pt)
      #v(1pt)
      #text(size: 8.5pt)[*Darlehensgeber:* #ge.at("name", default: "")]
    ])
  )
]