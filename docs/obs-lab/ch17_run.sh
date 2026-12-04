#!/usr/bin/env bash
# Lab 17: send alerts to a real Alertmanager and watch what reaches the pager and the ticket queue.
# Usage: bash ch17_run.sh /path/to/alertmanager /path/to/amtool
AM=$1; AMTOOL=$2; URL=http://127.0.0.1:9093
rm -rf amdata; mkdir amdata
python3 ch17_receiver.py 9501 pager  > recv_pager.log  & P1=$!
python3 ch17_receiver.py 9502 ticket > recv_ticket.log & P2=$!
$AM --config.file=ch17_alertmanager.yml --storage.path=amdata --web.listen-address=127.0.0.1:9093 --cluster.listen-address= > am.log 2>&1 & A=$!
sleep 3
$AMTOOL check-config ch17_alertmanager.yml 2>&1 | grep -E "SUCCESS|Found|inhibit|receivers" | sed 's/^/  /'
fire() { # fire name severity service extra-label-key extra-label-value
  curl -s -XPOST $URL/api/v2/alerts -H 'Content-Type: application/json' -d "[{\"labels\":{\"alertname\":\"$1\",\"severity\":\"$2\",\"service\":\"$3\",\"$4\":\"$5\"},\"annotations\":{\"summary\":\"$1\"}}]" > /dev/null; }
echo; echo "== 1. Three pods of one service crash-loop (ticket level): one notification, not three"
for p in a b c; do fire PodCrashLooping ticket checkout pod checkout-$p; done
sleep 8
echo; echo "== 2. The checkout budget burns fast (page level), while the crash-loop tickets are still firing"
fire CheckoutBudgetBurnFast page checkout zone eu-west-1a; fire CheckoutBudgetBurnMedium page checkout zone eu-west-1a
for p in a b c; do fire PodCrashLooping ticket checkout pod checkout-$p; done      # re-sent, as a rule evaluator would every interval
sleep 8
echo; echo "== 3. What Alertmanager thinks is happening (amtool): active only, then with the inhibited ones"
$AMTOOL --alertmanager.url=$URL alert query -o simple 2>&1 | sed 's/^/  /' | cut -c1-110
echo "  --- including inhibited:"
$AMTOOL --alertmanager.url=$URL alert query --inhibited -o simple 2>&1 | sed 's/^/  /' | cut -c1-110
echo; echo "== 4. A silence for the ticket alerts (a planned node drain), then a new ticket alert"
$AMTOOL --alertmanager.url=$URL silence add alertname=NodeDraining --comment="planned drain" --duration=10m --author=tiago 2>&1 | sed 's/^/  silence id: /'
fire NodeDraining ticket platform node ip-10-0-1-11; sleep 8
echo "  (nothing from NodeDraining should appear below)"
echo; echo "== 5. Everything stops firing: resolved notifications"
sleep 62
echo; echo "== Notifications the receivers saw, in order"
cat recv_pager.log recv_ticket.log | sort -t+ -k2 -n | sed 's/^/  /'
kill $P1 $P2 $A 2>/dev/null
