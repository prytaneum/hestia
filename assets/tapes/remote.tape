Source common.tape
Set Height 420
Output ../demo/remote.gif

Hide
Type "source shell.sh" Enter
Wait
Show
Sleep 500ms

Type "hestia pair"
Sleep 300ms
Enter
Wait
Sleep 3s

Hide
Type "laptop" Enter
Wait
Show
Sleep 500ms

Type "hestia context add home tcp://192.168.1.10:7420 --token "
Ctrl+T
Sleep 500ms
Enter
Wait
Sleep 1500ms

Type "hestia server ls"
Sleep 300ms
Enter
Wait
Sleep 2s

Type "hestia server exec survival list"
Sleep 300ms
Enter
Wait
Sleep 4s
