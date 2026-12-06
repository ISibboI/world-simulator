"""Moho temperature, transition depth and foundering time of mafic columns (#228), mirroring
src/tectonics/eclogite.rs with its default parameters."""
import math
R, g, MYR = 8.314, 9.81, 1e6 * 365.25 * 86400
Tref, P0, slope = 800.0, 1.2e9, 1.0e6
tr, Er, eta0, Ec, rho_e, rho_m = 1.0, 250e3, 1e20, 300e3, 3450.0, 3300.0
def arr(E, T): return math.exp(min(200, E / R * (1 / (T + 273.15) - 1 / (Tref + 273.15))))
def moho(h, felsic, age, Tm=1350.0):
    scale = (Tm - 10) / (1350 - 10)
    steady = scale * 0.030 * h / 2.5
    cooling = (Tm - 10) * math.erf(h / (2 * math.sqrt(1e-6 * max(age, 1) * MYR)))
    hf = h * felsic
    if hf > 0:
        d = hf * 10 / 35; x = hf / d; a0 = 0.9e-6 * hf / (d * (1 - math.exp(-x)))
        rf = a0 * d * d * (1 - math.exp(-x) * (1 + x))
    else:
        rf = 0
    rad = (rf + 0.2e-6 * (h * h - hf * hf) / 2) / 2.5
    return min(Tm, 10 + max(steady, cooling) + rad)
print("h_km felsic age  T_moho  z_ecl_km  ecl_km  tau_r  tau_d  tau_Myr")
for felsic in (0.0, 0.3, 0.6):
    for age in (20, 200):
        for h in (35e3, 40e3, 45e3, 50e3, 60e3, 70e3):
            rho = 2950 - felsic * 150
            T = moho(h, felsic, age)
            z = (P0 + slope * (min(T, 1100) - Tref)) / g / rho
            e = max(0, min(h * (1 - felsic), h - z))
            t_r = tr * arr(Er, T)
            t_d = (1 / 0.15) * eta0 * arr(Ec, T) / ((rho_e - rho_m) * g * e) / MYR if e > 0 else float("inf")
            print(f"{h/1e3:4.0f} {felsic:5.1f} {age:4d} {T:7.0f} {z/1e3:8.1f} {e/1e3:7.1f} {t_r:7.3g} {t_d:7.3g} {t_r+t_d:7.3g}")
