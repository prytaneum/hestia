Source common.tape
Output ../demo/server.gif

Hide
Type "source shell.sh" Enter
Wait
Show
Sleep 500ms

Type "hestia server create survival --software paper --game-version 26.3 --eula"
Sleep 300ms
Enter
Wait
Sleep 1500ms

Type "hestia server start survival"
Sleep 300ms
Enter
Wait
Sleep 1s

Type "hestia server console survival"
Sleep 300ms
Enter
Sleep 2500ms
Type "say Welcome!"
Sleep 300ms
Enter
Sleep 1500ms
Type "difficulty hard"
Sleep 300ms
Enter
Sleep 2s
Ctrl+D
Wait
Sleep 500ms

Type "hestia server ls"
Sleep 300ms
Enter
Wait
Sleep 4s
