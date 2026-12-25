Source common.tape
Set Height 420
Output ../demo/backup.gif

Hide
Type "source shell.sh" Enter
Wait
Show
Sleep 500ms

Type "hestia server backup create survival"
Sleep 300ms
Enter
Wait
Sleep 1500ms

Type "hestia server schedule add survival backup --at 04:00 --keep 7"
Sleep 300ms
Enter
Wait
Sleep 1s

Type "hestia server schedule add survival restart --at 05:00 --on mon,thu"
Sleep 300ms
Enter
Wait
Sleep 1s

Type "hestia server schedule ls survival"
Sleep 300ms
Enter
Wait
Sleep 4s
