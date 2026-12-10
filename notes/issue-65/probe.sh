#!/bin/bash
# usage: probe.sh RUNDIR TIME(5 digits e.g. 01000)
cd ~/worktrees/issue-65
T=$((10#$2))
for s in 0 1 2 3 4 5 6 7; do
  log=$1/seed-$s/log.txt
  c=$(grep "carbon: pCO" $log | grep "time=$T.0" | head -1 | grep -o "forcing [+-][0-9.]*" | head -1 | awk '{print $2}')
  g=$(grep "forcing of the reduced" $log | grep "time=$T.0" | head -1 | grep -o "reduced gases [+-][0-9.]*" | awk '{print $3}')
  a=$(awk -v t="t = *$T.0 Myr" '$0 ~ t {f=1} f && /aerosol: sources/ {print; exit}' $log)
  v=$(echo "$a" | grep -o "volcanic [0-9.]*" | awk '{print $2}'); d=$(echo "$a" | grep -o "dust [0-9.]*" | awk '{print $2}')
  F=$(python3 -c "print($c+$g)")
  echo "seed $s forcing $F volcanic $v dust $d"
  PROBE_K=${PROBE_K:-13}   PROBE_VOLCANIC=$v PROBE_DUST=$d PROBE_CELLS=$1/seed-$s/cells_$2.csv PROBE_FORCING=$F PROBE_TIME=$T agent-scratch/probe-bin coupling_probe --ignored --nocapture 2>&1 | grep PROBE
done
