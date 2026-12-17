"""Offline thermal history of the mantle for #208 phase 3: the radiogenic heat (U, Th, K
decay) and the forward evolution C dT/dt = H(t) + Q_core - Q(T) from epoch 0 (4.0 Ga) to today,
for several heat-loss scalings. Prints the start temperature that reaches 1350 C today."""
import math

GYR = 3.15576e16  # s
# Heat production of the isotopes (W per kg of the element's isotope) and decay constants (1/Gyr).
ISOTOPES = {  # name: (W/kg isotope, lambda 1/Gyr, isotope share of the element)
    "U238": (9.46e-5, 0.155125, 0.9928),
    "U235": (5.69e-4, 0.98485, 0.0072),
    "Th232": (2.64e-5, 0.049475, 1.0),
    "K40": (2.92e-5, 0.5543, 1.17e-4),
}
# Bulk silicate Earth (McDonough & Sun 1995): U 20 ppb, Th/U 3.9 (≈80 ppb), K/U 12 400 (≈250 ppm).
U = 20e-9
CONC = {"U238": U, "U235": U, "Th232": 3.9 * U, "K40": 12400 * U}


def shares_today():
    h = {k: CONC[k] * ISOTOPES[k][0] * ISOTOPES[k][2] for k in ISOTOPES}
    total = sum(h.values())
    return {k: v / total for k, v in h.items()}, total


def factor(age_gyr):
    """Heat production at `age_gyr` before today relative to today's."""
    s, _ = shares_today()
    return sum(s[k] * math.exp(ISOTOPES[k][1] * age_gyr) for k in s)


H_MANTLE = 13e12  # W today: BSE 20 TW less the continental crust's ~7 TW
Q_CORE = 10e12    # W, core-mantle boundary (5-15 TW, Lay et al. 2008)
C = 5.0e27        # J/K, mantle 4.0e24 kg x 1250 J/(kg K)
T_SURF, T_REF = 10.0, 1350.0
Q_REF = 38e12     # W mantle heat loss today: oceans 32 TW + continental basal ~6 TW


def loss(T, beta):
    """Heat loss: Q_REF (dT/dT_ref)^(1+beta) with beta = 0 for plates of fixed speed
    (half-space cooling), 1/3 classical boundary-layer theory without the viscosity."""
    return Q_REF * ((T - T_SURF) / (T_REF - T_SURF)) ** (1.0 + beta)


def run(T0, beta, dt=0.001, t_end=4.0, h_today=H_MANTLE, q_core=Q_CORE):
    T, path = T0, []
    t = 0.0
    while t < t_end - 1e-9:
        age = 4.0 - t
        H = h_today * factor(age)
        path.append((t, T, H, loss(T, beta)))
        T += (H + q_core - loss(T, beta)) * dt * GYR / C
        t += dt
    path.append((t, T, h_today, loss(T, beta)))
    return path


def solve(beta, **kw):
    lo, hi = 1000.0, 2500.0
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if run(mid, beta, **kw)[-1][1] > T_REF:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


if __name__ == "__main__":
    s, per_kg = shares_today()
    print("BSE heat today %.2f TW (4.0e24 kg); shares %s" % (per_kg * 4.0e24 / 1e12,
          {k: round(v, 3) for k, v in s.items()}))
    for age in (4.0, 3.5, 3.0, 2.5, 2.0, 1.0, 0.0):
        print("  heat production at %.1f Ga: %.2f x today" % (age, factor(age)))
    for beta in (0.0, 1.0 / 3.0, -0.15):
        for hq in ((H_MANTLE, Q_CORE), (10e12, 10e12), (16e12, 10e12), (13e12, 5e12), (13e12, 15e12)):
            T0 = solve(beta, h_today=hq[0], q_core=hq[1])
            path = run(T0, beta, h_today=hq[0], q_core=hq[1])
            peak = max(path, key=lambda p: p[1])
            at = {round(p[0], 3): p for p in path}
            print("beta %+.2f H %2.0f TW core %2.0f TW: start %.0f C; 1 Gyr %.0f, 1.5 Gyr %.0f, peak %.0f at %.1f Ga; Q start %.1f TW, H start %.1f TW; today dT/dt %.0f K/Gyr, Urey %.2f" % (
                beta, hq[0] / 1e12, hq[1] / 1e12, T0, at[1.0][1], at[1.5][1], peak[1], 4.0 - peak[0],
                path[0][3] / 1e12, path[0][2] / 1e12,
                (hq[0] + hq[1] - Q_REF) * GYR / C, hq[0] / Q_REF))
