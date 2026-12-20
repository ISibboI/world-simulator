"""Offline true-polar-wander estimate from TPWDIAG log lines (#219 research diagnostic).

Usage: python3 tpw_offline.py RUNDIR [--profile model|ricard] [--T kyr]
Reads RUNDIR/seed-*/log.txt. Not part of the model."""
import math, re, sys, glob, os
import numpy as np
from kernels2 import stage_geoid_sg, stage_geoid, LAYERS

M_E, A_E = 5.972e24, 6.371e6
MA2 = M_E * A_E ** 2
BETA0 = 1.0712e-3 * MA2            # hydrostatic C - A at a 24 h day (Chambat et al. 2010)
RHO_M = 3300.0
NCELLS = 40962
PROFILES = {"model": LAYERS, "ricard": [(100e3, 10.0), (660e3, 1.0), (2891e3, 30.0)]}
DAY = [(4000.0, 13.2), (3200.0, 15.2), (2460.0, 17.0), (1400.0, 18.7), (500.0, 21.8), (0.0, 24.0)]


def day_length(time):
    age = 4000.0 - time
    if age <= 0:
        return 24.0 - age * (24.0 - 17.0) / 2460.0
    for (old, od), (young, yd) in zip(DAY[:-1], DAY[1:]):
        if age >= young:
            return od if age >= old else yd + (od - yd) * (age - young) / (old - young)
    return 24.0


def sym(v):
    xx, yy, zz, xy, xz, yz = v
    return np.array([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]])


def parse(path):
    kv = re.compile(r"(\w+)=([-+0-9.eE]+|NaN|inf)")
    slabs, plumes, cont = {}, {}, {}
    temps = []
    for line in open(path, errors="replace"):
        m = re.search(r"mantle: T_p ([0-9.]+)", line)
        if m:
            temps.append(float(m.group(1)))
        if "TPWDIAG" not in line:
            continue
        line = re.sub(r"\x1b\[[0-9;]*m", "", line)
        kind = line.split("TPWDIAG ")[1].split()[0]
        d = {k: float(v) for k, v in kv.findall(line.split("TPWDIAG")[1])}
        t = round(d["time"], 6)
        if kind == "slab":
            slabs.setdefault(t, {})[int(d["stage"])] = (d["mass"], sym([d[k] for k in ("xx", "yy", "zz", "xy", "xz", "yz")]))
        elif kind == "plume":
            plumes.setdefault(t, []).append((np.array([d["x"], d["y"], d["z"]]), d["swell"]))
        elif kind == "continents":
            cont[t] = (d["n"], sym([d[k] for k in ("xx", "yy", "zz", "xy", "xz", "yz")]))
    return slabs, plumes, cont, temps


def deviator(t):
    return t - np.trace(t) / 3 * np.eye(3)


def analyse(path, gk, T_kyr, plume_kernel, hot=False, interval=100.0):
    slabs, plumes, cont, temps = parse(path)
    def factor(t):
        if not hot or len(temps) < 2:
            return 1.0
        x = min(t / interval, len(temps) - 1.001)
        i = int(x); tp = temps[i] + (temps[i + 1] - temps[i]) * (x - i)
        return math.exp(300e3 / 8.314 * (1 / (tp + 273.15) - 1 / 1623.15))
    times = sorted(slabs)
    n = np.array([0.0, 0.0, 1.0])          # spin axis in the solid frame
    out = []
    prev_mid = None
    for i, t in enumerate(times):
        dt = t - times[i - 1] if i else times[0]
        # non-hydrostatic inertia tensor (kg m^2), deviatoric: I = -R^2 sum G m (rr - 1/3)
        E_stage = [-A_E ** 2 * gk[s] * deviator(slabs[t][s][1]) for s in sorted(slabs[t])]
        E = sum(E_stage)
        Ep = np.zeros((3, 3))
        for p, swell in plumes.get(t, []):
            mass = -RHO_M * swell * 2 * math.pi * 450e3 ** 2   # deficit of the ponded head
            Ep += -A_E ** 2 * plume_kernel * mass * deviator(np.outer(p, p))
        w, v = np.linalg.eigh(E)
        mid = v[:, 2]
        beta = BETA0 * (24.0 / day_length(t)) ** 2
        # exact step of dn/dt = (E n - (n.E n) n) / (T beta)
        Tk = T_kyr * factor(t)
        if i == 0:
            # initial alignment (plan 3.6): start on the maximum-inertia axis
            align = math.degrees(math.acos(min(1.0, abs(n @ mid))))
            n = mid if mid @ n >= 0 else -mid
        k = dt / (Tk * 1e-3 * beta)
        c = v.T @ n
        c = c * np.exp((w - w[2]) * k)
        n_new = v @ c
        n_new /= np.linalg.norm(n_new)
        step = math.degrees(math.acos(min(1.0, abs(n @ n_new)))) if i else 0.0
        mid_move = math.degrees(math.acos(min(1.0, abs(mid @ prev_mid)))) if prev_mid is not None else 0.0
        n = n_new if n_new @ n >= 0 else -n_new
        prev_mid = mid
        lag = math.degrees(math.acos(min(1.0, abs(n @ mid))))
        cn, ct = cont.get(t, (0, np.zeros((3, 3))))
        # Lithosphere: continents stand ~6 m higher in the isostatic geoid than old ocean
        # basins (dipole moment of the column); as an equivalent surface mass 5 rho_mean N / 3.
        cell_area = 4 * math.pi * A_E ** 2 / NCELLS
        Ec = -A_E ** 2 * (5 * 5515.0 * 6.0 / 3) * cell_area * deviator(ct)
        cos_c = 0.0
        if np.linalg.norm(Ec) > 0:
            cos_c = float(np.sum(Ec * E) / (np.linalg.norm(Ec) * np.linalg.norm(E)))
        out.append(dict(t=t, rate=step / dt, mid_rate=mid_move / dt, lag=lag,
                        gap31=(w[2] - w[0]) / MA2, gap32=(w[2] - w[1]) / MA2,
                        plume=np.linalg.norm(Ep, 2) / MA2, cont=np.linalg.norm(Ec, 2) / MA2, cos_c=cos_c,
                        stage=[np.linalg.norm(e, 2) / MA2 for e in E_stage],
                        mass=[slabs[t][s][0] for s in sorted(slabs[t])],
                        nz=n.copy(), align=align, limit=math.degrees((w[2] - w[0]) / (2 * Tk * 1e-3 * beta)), Ti=[Tk * 1e-3 * beta / max(1e-40, w[2] - w[j]) for j in (0, 1)],
                        cont_fixed=ct[2, 2] / max(cn, 1), cont_tpw=(n @ ct @ n) / max(cn, 1),
                        slab_fixed=None))
    return out


def summarise(rows, skip=2.0):
    r = [x for x in rows if x["t"] > skip]
    rate = np.array([x["rate"] for x in r])
    mid = np.array([x["mid_rate"] for x in r])
    cum = float(np.sum([x["rate"] * 1.0 for x in r]))
    n0, n1 = r[0]["nz"], r[-1]["nz"]
    net = math.degrees(math.acos(min(1.0, abs(n0 @ n1))))
    # largest excursion over any 100 Myr window
    ns = np.array([x["nz"] for x in r])
    win = 0.0
    for i in range(0, len(ns) - 100, 10):
        win = max(win, math.degrees(math.acos(min(1.0, abs(ns[i] @ ns[i + 100])))))
    return dict(mean=rate.mean(), median=np.median(rate), p95=np.percentile(rate, 95), max=rate.max(),
                mid_mean=mid.mean(), mid_p95=np.percentile(mid, 95), cum=cum, net=net, win100=win,
                lag=np.mean([x["lag"] for x in r]),
                gap31=np.mean([x["gap31"] for x in r]), gap32=np.mean([x["gap32"] for x in r]),
                gap32_min=np.min([x["gap32"] for x in r]),
                plume=np.mean([x["plume"] for x in r]), cont=np.mean([x["cont"] for x in r]), cos_c=np.mean([x["cos_c"] for x in r]),
                stage=np.mean([x["stage"] for x in r], axis=0), mass=np.mean([x["mass"] for x in r], axis=0),
                T2=np.median([x["Ti"][1] for x in r]), T1=np.median([x["Ti"][0] for x in r]),
                cont_fixed=np.mean([x["cont_fixed"] for x in r]), cont_tpw=np.mean([x["cont_tpw"] for x in r]),
                fast=float(np.mean(rate > 1.0)), align=rows[0]['align'],
                early=float(np.mean([x['rate'] for x in r if x['t'] <= 300])), late=float(np.mean([x['rate'] for x in r if x['t'] > 700])),
                limit=float(np.median([x['limit'] for x in r])))


if __name__ == "__main__":
    rundir = sys.argv[1]
    profile = sys.argv[sys.argv.index("--profile") + 1] if "--profile" in sys.argv else "model"
    T = float(sys.argv[sys.argv.index("--T") + 1]) if "--T" in sys.argv else 30.0
    from kernels2 import geoid_sg
    gk = stage_geoid_sg(2, PROFILES[profile])
    pk = geoid_sg(2, 150e3, PROFILES[profile])
    print(f"profile {profile}  T = {T} kyr  stage geoid kernels (self-gravitating) {['%+.4f' % g for g in gk]}  plume kernel {pk:+.4f}")
    print("seed | rate deg/Myr mean median p95 max | MID rate mean p95 | cum deg | net deg | max 100-Myr excursion | lag deg | gaps (C3-C1, C3-C2, min C3-C2) 1e-5 Ma2 | plume, continents 1e-5 (corr. with slabs) | Ti med Myr | frac>1deg/Myr | cont sin2lat fixed -> tpw | slab mass 1e21 kg")
    for path in sorted(glob.glob(os.path.join(rundir, "seed-*", "log.txt"))):
        rows = analyse(path, gk, T, pk, hot='--hot' in sys.argv)
        if len(rows) < 150:
            print(path, "too short", len(rows)); continue
        s = summarise(rows)
        seed = path.split("seed-")[1].split("/")[0]
        print(f"{seed:>4} | {s['mean']:.2f} {s['median']:.2f} {s['p95']:.2f} {s['max']:.2f} | {s['mid_mean']:.2f} {s['mid_p95']:.2f} | {s['cum']:.0f} | {s['net']:.0f} | {s['win100']:.0f} | {s['lag']:.1f} | "
              f"{s['gap31']*1e5:.2f} {s['gap32']*1e5:.2f} {s['gap32_min']*1e5:.3f} | {s['plume']*1e5:.4f} {s['cont']*1e5:.3f} ({s['cos_c']:+.2f}) | {s['T1']:.1f} {s['T2']:.1f} | {s['fast']:.2f} | align {s['align']:.0f} | rate 0-300 {s['early']:.2f}, 700-1000 {s['late']:.2f} | limit med {s['limit']:.1f} | {s['cont_fixed']:.3f} -> {s['cont_tpw']:.3f} | {sum(s['mass'])/1e21:.2f} ({' '.join('%.2f' % (m/1e21) for m in s['mass'])})")
        if "--series" in sys.argv:
            np.save(os.path.join(os.path.dirname(path), f"tpw_{profile}_{int(T)}.npy"),
                    np.array([[x["t"], x["rate"], x["mid_rate"], x["lag"], x["gap31"], x["gap32"], *x["nz"], x["cont_fixed"], x["cont_tpw"]] for x in rows]))
