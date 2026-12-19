# Toy model of the lagged coupling of torque balance and sheet for a plate of a few cells
# (#303), second part: the fixed point of the iteration when the neighbours move. Planar
# hexagonal cells; the neighbours are rigid plates, half of the ring moving with (+1, 0), the
# other half with (-1, 0) (a tiny plate caught in a shear zone); linear couplings only. With
# one convention for torque balance and sheet the fixed point is the solution of the force
# balance (the plate moves with speeds between its neighbours'). With the code's conventions
# (a coupling entry of a neighbour's cell acts on the tiny plate at the neighbour's cell in the
# torque balance, at the tiny plate's own cell in the sheet) the two half-steps disagree about
# the net torque, and the iteration drifts along its nearly neutral mode (rotation against
# deformation) to a fixed point far away. Prints, per plate size and coupling/drag ratio:
# the fastest rotation, deformation and material speed at the fixed point and after 1, 5 and
# 20 sweeps from rest, in units of the neighbours' speed.
import numpy as np, sys
NB = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)]
def pos(c): return np.array([c[0] + 0.5 * c[1], np.sqrt(3) / 2 * c[1]])
def R(x): return np.array([[1, 0, -x[1]], [0, 1, x[0]]])
def model(rng, n, k_shear, k_spring, normal_share, k_normal, convention):
    cells = [(0, 0)]
    while len(cells) < n:
        a = cells[rng.integers(len(cells))]; d = NB[rng.integers(6)]
        b = (a[0] + d[0], a[1] + d[1])
        if b not in cells: cells.append(b)
    index = {c: i for i, c in enumerate(cells)}
    centre = np.mean([pos(c) for c in cells], axis=0)
    X = [pos(c) - centre for c in cells]
    drag = np.ones(n)
    ring = sorted({(c[0] + d[0], c[1] + d[1]) for c in cells for d in NB} - set(cells))
    vel = lambda o: np.array([1.0, 0.0]) if pos(o)[1] - centre[1] > 0 else np.array([-1.0, 0.0])
    entries = []  # sample, point of the torque balance, k, direction, neighbour's velocity
    def normal(own, other):
        v = other - own; return v / np.linalg.norm(v)
    def add(sample, point, nrm, v):
        t = np.array([-nrm[1], nrm[0]])
        entries.append((sample, point, k_shear, t, v))
        if rng.random() < normal_share:
            entries.append((sample, point, k_normal * 10 ** rng.uniform(-1, 1), nrm, v))
    for c in cells:
        out = [(c[0] + d[0], c[1] + d[1]) for d in NB if (c[0] + d[0], c[1] + d[1]) not in index]
        if out:
            o = out[rng.integers(len(out))]
            add(index[c], X[index[c]], normal(X[index[c]], pos(o) - centre), vel(o))
    for o in ring:
        ins = [(o[0] + d[0], o[1] + d[1]) for d in NB if (o[0] + d[0], o[1] + d[1]) in index]
        c = ins[rng.integers(len(ins))]
        point = pos(o) - centre if convention == "code" else X[index[c]]
        add(index[c], point, normal(pos(o) - centre, X[index[c]]), vel(o))
    N = 2 * n
    B = np.zeros((N, N))
    for i in range(n): B[2*i:2*i+2, 2*i:2*i+2] += drag[i] * np.eye(2)
    for c in cells:
        for d in NB[:3]:
            b = (c[0] + d[0], c[1] + d[1])
            if b in index:
                i, j = index[c], index[b]; e = X[j] - X[i]; e /= np.linalg.norm(e)
                P = k_spring * np.outer(e, e)
                B[2*i:2*i+2, 2*i:2*i+2] += P; B[2*j:2*j+2, 2*j:2*j+2] += P
                B[2*i:2*i+2, 2*j:2*j+2] -= P; B[2*j:2*j+2, 2*i:2*i+2] -= P
    Rs = np.vstack([R(x) for x in X]); D = np.kron(np.diag(drag), np.eye(2)); Drr = Rs.T @ D @ Rs
    Krr = np.zeros((3, 3)); Klag = np.zeros((3, N)); Fur = np.zeros((N, 3)); KlagS = np.zeros((3, N))
    g0 = np.zeros(3); f0 = np.zeros(N)   # the neighbours' motion: torque balance, sheet
    for (i, point, k, d, v) in entries:
        Rp = R(point); Ro = R(X[i]); dd = np.outer(d, d)
        Krr += k * Rp.T @ dd @ Rp; Klag[:, 2*i:2*i+2] += k * Rp.T @ dd
        Fur[2*i:2*i+2, :] += k * dd @ Rp; KlagS[:, 2*i:2*i+2] += k * Ro.T @ dd
        B[2*i:2*i+2, 2*i:2*i+2] += k * dd
        g0 += k * Rp.T @ dd @ v; f0[2*i:2*i+2] += k * dd @ v
    def sweep(u):
        g = np.linalg.solve(Drr + Krr, g0 - Klag @ u)            # torque balance
        f = f0 - (D @ Rs + Fur) @ g                              # forces at the rotation
        rot = np.linalg.solve(Drr, Rs.T @ f - KlagS @ u)         # net torque: the lagged one
        f = f - D @ Rs @ rot
        return g, np.linalg.solve(B, f)
    # Affine map u -> M u + c.
    c = sweep(np.zeros(N))[1]
    M = np.column_stack([sweep(e)[1] - c for e in np.eye(N)])
    fixed = np.linalg.solve(np.eye(N) - M, c)
    def speeds(u):
        g = sweep(u)[0]; un = sweep(u)[1]
        rot = (Rs @ g).reshape(n, 2); un = un.reshape(n, 2)
        return np.linalg.norm(rot, axis=1).max(), np.linalg.norm(un, axis=1).max(), np.linalg.norm(rot + un, axis=1).max()
    out = [speeds(fixed)]
    u = np.zeros(N)
    for k in range(20):
        if k in (0, 4, 19): out.append(speeds(u))
        u = sweep(u)[1]
    return out
if __name__ == "__main__":
    print("cells k/drag convention  | fixed point: rot  def  material | sweep 1: rot def mat | sweep 5 | sweep 20   (medians over 300 random plates; p90 of the fixed point's rotation)")
    for n in (2, 3, 5, 9, 16, 40):
        for ks in (1.2, 19.3):
            for convention in ("code", "consistent"):
                rng = np.random.default_rng(11)
                res = np.array([model(rng, n, ks, 4000.0, 0.3, 30.0, convention) for _ in range(300)])
                med = np.median(res, axis=0)
                print("%5d %6.1f %-11s | %7.2f %7.2f %7.2f | %5.2f %5.2f %5.2f | %5.2f %5.2f %5.2f | %5.2f %5.2f %5.2f | p90 rot %.1f, max %.0f" % (
                    n, ks, convention, *med[0], *med[1], *med[2], *med[3], np.quantile(res[:, 0, 0], 0.9), res[:, 0, 0].max()))
