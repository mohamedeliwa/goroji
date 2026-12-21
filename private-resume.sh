#!/bin/sh
# Builds your private résumé PDF into private/, with the personal email, phone and place
# from private/contact.toml. Both stay on this computer: git ignores private/.
cd "$(dirname "$0")"
exec ./build.sh run -q -- private-resume
