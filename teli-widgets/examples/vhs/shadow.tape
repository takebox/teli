# This is a vhs script. See https://github.com/charmbracelet/vhs for more info.
# To run this script, install vhs and run `vhs ./teli-widgets/examples/vhs/shadow.tape`
Output "target/shadow.gif"
Set Theme "Aardvark Blue"
Set Width 1200
Set Height 800
Hide
Type "cargo run -p teli-widgets --example shadow"
Enter
Sleep 1s
Show
Sleep 5s
