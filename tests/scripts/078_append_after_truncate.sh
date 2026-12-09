# A program started with a >> fd writes at the end of the file after another handle has
# truncated it.
t=$(mktemp -d)
cd "$t" || exit 1
exec 3>>log
echo first >&3
: > log
/usr/bin/echo x >&3
exec 3>&-
od -c log
cd / && rm -rf "$t"
