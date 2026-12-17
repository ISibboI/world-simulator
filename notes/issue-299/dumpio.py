"""Load a cell dump CSV (main's --cell-dump) into a dict of numpy arrays."""
import csv
import numpy as np


def load(path):
    with open(path) as f:
        r = csv.reader(f)
        head = next(r)
        rows = list(r)
    out = {}
    for j, name in enumerate(head):
        col = [row[j] for row in rows]
        try:
            out[name] = np.array([float(x) if x != "" else np.nan for x in col])
        except ValueError:
            out[name] = np.array(col)
    return out


def neighbors(mesh_path):
    nb = []
    with open(mesh_path) as f:
        next(f)
        for line in f:
            p = line.strip().split(",")
            nb.append([int(x) for x in p[4].split(";")])
    return nb
