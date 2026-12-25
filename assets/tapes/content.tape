Source common.tape
Set Height 420
Output ../demo/content.gif

Hide
Type "source shell.sh" Enter
Wait
Show
Sleep 500ms

Type "hestia server content search survival chunky --sort downloads"
Sleep 300ms
Enter
Wait
Sleep 2500ms

Type "hestia server content add survival chunky"
Sleep 300ms
Enter
Wait
Sleep 1s

Type "hestia server content add survival luckperms"
Sleep 300ms
Enter
Wait
Sleep 1s

Type "hestia server content ls survival"
Sleep 300ms
Enter
Wait
Sleep 4s
