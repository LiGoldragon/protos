# The anatomy declaration reads and checks with the pinned logos-zero; a
# refusal is printed before the check fails.
set -eu
# The generator reads its limits from $XDG_CONFIG_HOME/nexus/logos-zero.datom.
export XDG_CONFIG_HOME="$configuration"
status=0
reply="$("$generator/bin/logos-zero" "Check.$declaration" 2>&1)" || status=$?
case "$status:$reply" in
  0:Checked.*) touch "$out" ;;
  *) echo "$declaration (exit $status): $reply" >&2; exit 1 ;;
esac
