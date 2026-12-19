# Toy model of the lagged coupling of torque balance and sheet for a plate of a few cells
# (#303): planar hexagonal cells, the neighbours rigid and at rest. One sweep = torque balance
# with the couplings on the last deformation, then the sheet's solve with the couplings on the
# new deformation. Prints the spectral radius of the map "last deformation -> new deformation"
# for random small plates, with the conventions of the code ("code": a coupling entry of a
# neighbour's cell acts on the plate at the neighbour's cell in the torque balance, at the
# plate's own cell in the sheet) and with one convention for both ("consistent").
import numpy as np, sys
rng = np.random.default_rng(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
NB = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)]
def pos(c): return np.array([c[0] + 0.5 * c[1], np.sqrt(3) / 2 * c[1]])
def grow(n):
    cells = [(0, 0)]
    while len(cells) < n:
        a = cells[rng.integers(len(cells))]; d = NB[rng.integers(6)]
        b = (a[0] + d[0], a[1] + d[1])
        if b not in cells: cells.append(b)
    return cells
def R(x):  # velocity at x of the rigid motion (Vx, Vy, W)
    return np.array([[1, 0, -x[1]], [0, 1, x[0]]])
def model(n, k_shear, k_spring, normal_share, k_normal, k_res, convention, continental_share=0.5):
    cells = grow(n); index = {c: i for i, c in enumerate(cells)}
    centre = np.mean([pos(c) for c in cells], axis=0)
    X = [pos(c) - centre for c in cells]
    drag = np.array([4.0 if rng.random() < continental_share else 1.0 for _ in cells])
    ring = sorted({(c[0] + d[0], c[1] + d[1]) for c in cells for d in NB} - set(cells))
    # Entries: (sample of the plate, point where the torque balance evaluates and applies it,
    # k, direction).
    entries = []
    def normal(own, other):
        n_ = other - own; return n_ / np.linalg.norm(n_)
    def add(sample, point, nrm):
        t = np.array([-nrm[1], nrm[0]])
        entries.append((sample, point, k_shear, t))
        if rng.random() < normal_share:
            entries.append((sample, point, k_normal * 10 ** rng.uniform(-1, 1), nrm))
    for c in cells:  # the plate's own boundary cells
        out = [(c[0] + d[0], c[1] + d[1]) for d in NB if (c[0] + d[0], c[1] + d[1]) not in index]
        if out:
            o = out[rng.integers(len(out))]
            add(index[c], X[index[c]], normal(X[index[c]], pos(o) - centre))
    for o in ring:  # the neighbours' boundary cells
        ins = [(o[0] + d[0], o[1] + d[1]) for d in NB if (o[0] + d[0], o[1] + d[1]) in index]
        c = ins[rng.integers(len(ins))]
        point = pos(o) - centre if convention == "code" else X[index[c]]
        add(index[c], point, normal(pos(o) - centre, X[index[c]]))
    if k_res > 0:  # a trench cell: resistance against the mantle
        i = rng.integers(n); a = rng.uniform(0, 2 * np.pi)
        entries.append((i, X[i], k_res, np.array([np.cos(a), np.sin(a)])))
    N = 2 * n
    # Sheet operator: drag, springs, couplings (own position).
    B = np.zeros((N, N))
    for i in range(n): B[2 * i:2 * i + 2, 2 * i:2 * i + 2] += drag[i] * np.eye(2)
    for c in cells:
        for d in NB[:3]:
            b = (c[0] + d[0], c[1] + d[1])
            if b in index:
                i, j = index[c], index[b]; e = X[j] - X[i]; e /= np.linalg.norm(e)
                P = k_spring * np.outer(e, e)
                B[2*i:2*i+2, 2*i:2*i+2] += P; B[2*j:2*j+2, 2*j:2*j+2] += P
                B[2*i:2*i+2, 2*j:2*j+2] -= P; B[2*j:2*j+2, 2*i:2*i+2] -= P
    Rs = np.vstack([R(x) for x in X])                # own positions
    Drr = Rs.T @ np.kron(np.diag(drag), np.eye(2)) @ Rs
    Krr = np.zeros((3, 3)); Klag = np.zeros((3, N)); Fur = np.zeros((N, 3)); KlagS = np.zeros((3, N))
    for (i, point, k, d) in entries:
        Rp = R(point); Ro = R(X[i]); dd = np.outer(d, d)
        Krr += k * Rp.T @ dd @ Rp                    # torque balance: block
        Klag[:, 2*i:2*i+2] += k * Rp.T @ dd          # torque balance: on the last deformation
        Fur[2*i:2*i+2, :] += k * dd @ Rp             # sheet: force at the rotation, on the sample
        KlagS[:, 2*i:2*i+2] += k * Ro.T @ dd         # sheet: torque of the last deformation
        B[2*i:2*i+2, 2*i:2*i+2] += k * dd            # sheet: on the new deformation
    D = np.kron(np.diag(drag), np.eye(2))
    # g = -(Drr+Krr)^-1 Klag u_old ; f = -(D Rs + Fur) g ; removal ; u_new = B^-1 f
    G = -np.linalg.solve(Drr + Krr, Klag)
    F = -(D @ Rs + Fur) @ G
    rot = np.linalg.solve(Drr, Rs.T @ F - KlagS)
    F = F - D @ Rs @ rot
    M = np.linalg.solve(B, F)
    return max(abs(np.linalg.eigvals(M))), M, G, Rs, drag
if __name__ == "__main__":
    print("cells  k_shear/drag  convention   median  p90   max   share>1   (spectral radius of one sweep, 400 random plates)")
    for n in (2, 3, 5, 9, 16, 40):
        for ks in (1.2, 19.3):         # shear coupling over the drag of an oceanic cell: today's drag, derived drag at 1600 C
            for convention in ("code", "consistent"):
                rng = np.random.default_rng(7)
                rho = [model(n, ks, 4000.0, 0.5, 30.0, 1230.0 if k % 3 == 0 else 0.0, convention)[0] for k in range(400)]
                rho = np.array(rho)
                print("%5d %12.1f  %-11s %7.3f %5.3f %6.3f %8.3f" % (n, ks, convention, np.median(rho), np.quantile(rho, 0.9), rho.max(), (rho > 1).mean()))
