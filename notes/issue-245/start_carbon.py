"""Derivation of presets::START_CARBON (#250): the CO₂ moles of 10 bar of CO₂ in the air (20 °C)
in equilibrium with the ocean (10 °C), with the real laws (not the model's trace-gas conversion).
Run: python3 -I start_carbon.py"""
import math

R_PLANET = 6.371e6            # m (the model's planet radius)
A = 4 * math.pi * R_PLANET**2  # m²
G = 9.81                      # m/s² (the model's)
M_CO2 = 0.04401               # kg/mol
P = 10e5                      # Pa, CO₂ partial pressure
OCEAN = 1.25 * 1.335e18 * 1025.0  # kg: the start's 1.25× ocean (#208 phase 3; 1.5× gave 2.02e21 mol)
S = 35.0                      # salinity
TA = 2.3e-3                   # mol/kg, total alkalinity: today's ocean (no carbonate at the start)

# Atmosphere: p = n M g / A (hydrostatic weight of the CO₂; temperature does not enter).
n_atm = P * A / (G * M_CO2)

def weiss_k0(t):
    """CO₂ solubility, mol/(kg atm) of fugacity, Weiss (1974) eq. 12, sea water."""
    x = t / 100.0
    return math.exp(-60.2409 + 93.4517 / x + 23.3585 * math.log(x)
                    + S * (0.023517 - 0.023656 * x + 0.0047036 * x * x))

def fugacity_coefficient(t, p_atm):
    """CO₂ fugacity coefficient, pure CO₂ virial B of Weiss (1974) eq. 6."""
    b = -1636.75 + 12.0408 * t - 3.27957e-2 * t * t + 3.16528e-5 * t**3  # cm³/mol
    return math.exp(b * 1e-6 * p_atm * 101325.0 / (8.314 * t))

def lueker(t):
    """K₁, K₂ (mol/kg, total scale) of Lueker et al. (2000)."""
    pk1 = 3633.86 / t - 61.2172 + 9.67770 * math.log(t) - 0.011555 * S + 0.0001152 * S * S
    pk2 = 471.78 / t + 25.9290 - 3.16967 * math.log(t) - 0.01781 * S + 0.0001122 * S * S
    return 10**-pk1, 10**-pk2

t_ocean = 283.15
p_atm = P / 101325.0
phi = fugacity_coefficient(t_ocean, p_atm)
k0 = weiss_k0(t_ocean)
co2 = k0 * phi * p_atm                      # mol/kg dissolved CO₂ (Henry)
k1, k2 = lueker(t_ocean)
# Alkalinity ≈ HCO₃⁻ + 2 CO₃²⁻ − H⁺ (borate and OH⁻ negligible at this pH):
# solve K₁ CO₂/H − H = TA (CO₃²⁻ is ~10⁻⁸).
h = (-TA + math.sqrt(TA * TA + 4 * k1 * co2)) / 2
hco3 = k1 * co2 / h
co3 = k2 * hco3 / h
dic = co2 + hco3 + co3
n_ocean = dic * OCEAN

# Sensitivity: calcite saturation instead of today's alkalinity ([Ca²⁺] 10.3 mmol/kg,
# K_sp* of calcite at 10 °C, S 35 ≈ 4.3e-7 mol²/kg², Mucci 1983).
co3_cal = 4.3e-7 / 10.3e-3
hco3_cal = math.sqrt(co3_cal * co2 * k1 / k2)
dic_cal = co2 + hco3_cal + co3_cal

total = n_atm + n_ocean
print(f"A = {A:.5e} m², atmosphere n = {n_atm:.4e} mol")
print(f"ocean 10 °C: K0 = {k0:.5f} mol/(kg atm), phi = {phi:.4f}, CO2* = {co2:.4f} mol/kg,"
      f" pH = {-math.log10(h):.2f}, HCO3 = {hco3:.4e}, CO3 = {co3:.2e}, DIC = {dic:.4f} mol/kg")
print(f"ocean n = {n_ocean:.4e} mol (ocean {OCEAN:.4e} kg); total = {total:.4e} mol")
print(f"calcite-saturated alternative: DIC = {dic_cal:.4f} mol/kg, total = {n_atm + dic_cal * OCEAN:.4e} mol")

# What the model shows for the rounded constant (trace-gas conversion with air's molar mass,
# its fixed solubility and buffer; carbon::exogenic_carbon).
C = 1.884e21
def model_exogenic(r):
    return r * 280e-6 * 1e5 * A / (G * 0.029) + OCEAN * (2e-3 * r ** (1 / 3) + 0.04 * r * 280e-6)
lo, hi = 1.0, 1e8
for _ in range(300):
    m = math.sqrt(lo * hi)
    lo, hi = (m, hi) if model_exogenic(m) < C else (lo, m)
x = math.log(lo)
print(f"model reads {C:.3e} mol as pCO2 = {lo * 280e-6:.3f} bar, forcing {5.35 * x + 0.39 * x * x:.2f} W/m²")
