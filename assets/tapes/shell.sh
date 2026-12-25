prompt() {
  PS1="\[\e[38;5;208m\]${1:+$1 }❯\[\e[0m\] "
  PATH="$DEMO/$2:$SYSTEM_PATH"
  clear
}

laptop() {
  hostname laptop
  prompt laptop laptop
}

token() {
  local token
  token=$(<"$DEMO/token")
  READLINE_LINE+=$token
  READLINE_POINT=${#READLINE_LINE}
}

SYSTEM_PATH=${SYSTEM_PATH:-$PATH}
PROMPT_COMMAND=
HISTFILE=
if [[ ${DEMO_REMOTE:-} ]]; then
  hestia() { command hestia "$@" | tee "$DEMO/token"; }
  bind -x '"\C-t": token'
  prompt homeserver host
else
  prompt "" host
fi
