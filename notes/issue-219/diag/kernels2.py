"""Degree-2 geoid kernels of the model's layered viscous mantle (#219 research diagnostic).
Same propagator as src/tectonics/kernels.rs (Hager & O'Connell 1981), no self-gravitation,
constant g, free slip at surface and CMB. Returns K_s (surface share of the load's weight),
K_c (CMB share) and the geoid kernel G = (r/R)^l - K_s - K_c (r_c/R)^l, per unit load mass."""
import math
import numpy as np

R = 6371e3
CMB = 2891e3
LAYERS = [(100e3, 100.0), (300e3, 0.1), (660e3, 1.0), (2891e3, 30.0)]
EXPANSIVITY = [(0.0, 3.1e-5), (660e3, 2.0e-5), (1500e3, 1.45e-5), (2891e3, 1.0e-5)]
STAGES = [(100e3, 660e3), (660e3, 1200e3), (1200e3, 2000e3), (2000e3, 2891e3)]


def a_matrix(l, eta):
    L = l * (l + 1)
    return np.array([[-2, L, 0, 0], [-1, 1, 0, 1 / eta],
                     [12 * eta, -6 * L * eta, 1, L],
                     [-6 * eta, 2 * (2 * L - 1) * eta, -1, -2]], float)


def visc(depth, layers):
    for bottom, eta in layers:
        if depth < bottom:
            return eta
    return layers[-1][1]


def expm(a):
    # scaling and squaring with a Taylor series
    n = max(0, int(math.ceil(math.log2(max(1e-16, np.abs(a).sum(axis=1).max())))) + 6)
    b = a / 2 ** n
    term = np.eye(4); out = np.eye(4)
    for k in range(1, 20):
        term = term @ b / k
        out = out + term
    for _ in range(n):
        out = out @ out
    return out


def propagate(y, l, d_from, d_to, layers):
    """Propagates the columns y (4 x 2) from depth d_from to d_to."""
    cuts = sorted({d_from, d_to} | {b for b, _ in layers if min(d_from, d_to) < b < max(d_from, d_to)})
    if d_to < d_from:
        cuts = cuts[::-1]
    for a, b in zip(cuts[:-1], cuts[1:]):
        eta = visc(0.5 * (a + b), layers)
        dx = math.log((R - b) / R) - math.log((R - a) / R)
        y = expm(a_matrix(l, eta) * dx) @ y
    return y


def kernels(l, depth, layers=LAYERS, cmb=CMB):
    r = (R - depth) / R
    rc = (R - cmb) / R
    y0 = np.array([[0, 0], [1, 0], [0, 1], [0, 0]], float)  # u_theta = 1; r sigma_rr = 1
    above = propagate(y0, l, 0.0, depth, layers)
    below = propagate(y0, l, cmb, depth, layers)
    m = np.hstack([above, -below])
    c = np.linalg.solve(m, np.array([0, 0, r, 0.0]))
    ks = c[1] / r ** 2                    # surface: r sigma_rr = c[1] at r = 1
    kc = -c[3] * rc / r ** 2              # CMB: sigma_rr = c[3] / rc, force ratio rc^2 / r^2
    g = r ** l - ks - kc * rc ** l
    return ks, kc, g


def interp(table, d):
    if d <= table[0][0]:
        return table[0][1]
    for (d0, v0), (d1, v1) in zip(table[:-1], table[1:]):
        if d <= d1:
            return v0 + (v1 - v0) * (d - d0) / (d1 - d0)
    return table[-1][1]


def stage_geoid(l=2, layers=LAYERS, stages=STAGES, n=16, expansivity=EXPANSIVITY):
    out = []
    for top, bottom in stages:
        vals = []
        for i in range(n):
            d = top + (bottom - top) * (i + 0.5) / n
            f = interp(expansivity, d) / interp(expansivity, 0.0)
            vals.append(kernels(l, d, layers)[2] * f)
        out.append(sum(vals) / n)
    return out


if __name__ == "__main__":
    for name, layers in [("isoviscous", [(2891e3, 1.0)]), ("model", LAYERS),
                         ("no weak asthenosphere", [(100e3, 100.0), (660e3, 1.0), (2891e3, 30.0)]),
                         ("lower mantle x10", [(100e3, 100.0), (300e3, 0.1), (660e3, 1.0), (2891e3, 10.0)]),
                         ("lower mantle x100", [(100e3, 100.0), (300e3, 0.1), (660e3, 1.0), (2891e3, 100.0)])]:
        print(name)
        for d in [10e3, 150e3, 400e3, 660e3, 1000e3, 1500e3, 2000e3, 2500e3, 2880e3]:
            ks, kc, g = kernels(2, d, layers)
            print(f"  d={d/1e3:6.0f} km  K_s={ks:7.4f}  K_c={kc:7.4f}  G2={g:8.4f}")
        print("  stage means (with expansivity):", [f"{v:.4f}" for v in stage_geoid(2, layers)])


RHO_MEAN = 5515.0
RHO_M = 3300.0
DRHO_CMB = 4340.0   # PREM: 9903 - 5566
# Constant gravity throughout, as in the propagator (review finding 6): the CMB's stress sheet
# and its equipotential term must use the same g.
G_RATIO_CMB = 1.0


def geoid_sg(l, depth, layers=LAYERS, cmb=CMB, rho_s=RHO_M, drho_c=DRHO_CMB):
    """Self-gravitating geoid kernel: boundaries deflect relative to the perturbed equipotentials
    (exact for a uniform-density incompressible mantle). Normalised like G (unit = a surface mass)."""
    ks, kc, _ = kernels(l, depth, layers, cmb)
    r = (R - depth) / R
    rc = (R - cmb) / R
    k = 3.0 / ((2 * l + 1) * RHO_MEAN)      # 4 pi G R / ((2l+1) g), per unit R: N/R = k * sum(...)
    # unknowns Ns, Nc (m per kg/m^2 of load); load sigma_L = 1 at radius r (areal density at its radius)
    ss0 = -ks * r ** 2                       # surface sheet without the equipotential term
    sc0 = -kc * (r / rc) ** 2
    # Ns = k [ r^(l+2) + (ss0 + rho_s Ns) + rc^(l+2) (sc0 + drho_c Nc) ]
    # Nc g_c/g = k [ r (rc/r)^l + rc^l (ss0 + rho_s Ns) + rc (sc0 + drho_c Nc) ]
    a = np.array([[1 - k * rho_s, -k * rc ** (l + 2) * drho_c],
                  [-k * rc ** l * rho_s, G_RATIO_CMB - k * rc * drho_c]])
    b = np.array([k * (r ** (l + 2) + ss0 + rc ** (l + 2) * sc0),
                  k * (r * (rc / r) ** l + rc ** l * ss0 + rc * sc0)])
    ns, nc = np.linalg.solve(a, b)
    return ns / (k * r ** 2)


def stage_geoid_sg(l=2, layers=LAYERS, stages=STAGES, n=16, expansivity=EXPANSIVITY):
    out = []
    for top, bottom in stages:
        vals = [geoid_sg(l, top + (bottom - top) * (i + 0.5) / n, layers)
                * interp(expansivity, top + (bottom - top) * (i + 0.5) / n) / interp(expansivity, 0.0)
                for i in range(n)]
        out.append(sum(vals) / n)
    return out
