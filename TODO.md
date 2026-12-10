## Packages:
# Most likely will look like this:
- pkg.conf
- docs/ { 
    stmt, 
    in, 
    out, 
    opt. scoring, notes, examples 
}.tex
- opt.(1) in/ {tests}.in
- opt.(1) out/ {tests}.out
- prog/ {
    - opt.(0,2) creator solution
    - opt. custom checker
    - opt.(2) in,out generators
}

0 = wtv
if !1 = 2!
if 1 = opt.!2

examples.tex, would have placeholders for tests (e.g. 0a, 0b) which you can put there to display them,
