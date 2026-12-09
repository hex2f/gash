# parity: mode=c
# parity: serial=1

exec 3>>log
echo first >&3
printf fi > log
/usr/bin/echo x >&3
exec 3>&-
od -c log
