#!/bin/sh
# Mean sea-floor production over the snapshots 100..1000 Myr: kinematic (plate divergence) and
# created (cells filled with new sea floor), per seed. Usage: production.sh RUN_DIR
for s in 0 1 2 3 4 5 6 7; do
  awk '/t = +[0-9.]+ Myr \|/{t=$0; sub(/.*t = +/,"",t); sub(/ Myr.*/,"",t)}
       /sea floor production/{ if (t+0>0 && t+0<=1000) {match($0,/kinematic [0-9.]+/); k=substr($0,RSTART+10,RLENGTH-10);
         match($0,/created [0-9.]+/); c=substr($0,RSTART+8,RLENGTH-8); sk+=k; sc+=c; n++}}
       END{printf "seed %d kinematic %.2f created %.2f km²/yr, ratio %.2f\n", '$s', sk/n, sc/n, sc/sk}' "$1/seed-$s/log.txt"
done
