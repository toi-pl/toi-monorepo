Packages:
- Most likely will look like this:
pkg.conf
doc.{doc type}
opt.(1) in/ {tests}.in
opt.(1) out/ {tests}.out
prog/ {
    - opt.(0,2) creator solution
    - opt. custom checker
    - opt.(2) in,out generators
}

0 = wtv
if !1 = 2!
if 1 = opt.!2