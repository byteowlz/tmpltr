#import "@local/tmpltr-lib:1.0.0": editable, tmpltr-data
#let note = tmpltr-data().note
#set page(width: 350pt, height: 465pt, margin: 30pt, fill: rgb("#f8f6ec"))
#set text(font: "Libertinus Serif", size: 12pt)
FIELD SERIES #h(1fr) / RECORD
#line(length: 100%)
#v(42pt)
#text(size: 26pt)[#editable("note.title", note.title, label: "Title")]
#v(10pt)
#rect(width: 100%, height: 17pt, fill: rgb("#446b5a"), stroke: none)
#v(24pt)
*Station*
#parbreak()
#editable("note.station", note.station, label: "Station")
