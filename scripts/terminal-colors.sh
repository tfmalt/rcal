#!/bin/sh

color=false
if [ -t 1 ] && [ "${TERM:-dumb}" != dumb ] && [ -z "${NO_COLOR+x}" ]; then
    color=true
fi

printf '%-16s %3s %3s' 'Theme color' FG BG
if "$color"; then
    printf '   %-10s %s' Foreground Background
fi
printf '\n'

while IFS='|' read -r name fg bg; do
    printf '%-16s %3s %3s' "$name" "$fg" "$bg"
    if "$color"; then
        printf '   \033[%sm%-10s\033[0m [\033[%sm          \033[0m]' "$fg" 'Aa 123' "$bg"
    fi
    printf '\n'
done <<'PALETTE'
Default|39|49
Black|30|40
Red|31|41
Green|32|42
Yellow|33|43
Blue|34|44
Magenta|35|45
Cyan|36|46
White|37|47
Bright black|90|100
Bright red|91|101
Bright green|92|102
Bright yellow|93|103
Bright blue|94|104
Bright magenta|95|105
Bright cyan|96|106
Bright white|97|107
PALETTE
