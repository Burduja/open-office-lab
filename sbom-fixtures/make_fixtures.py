import json, sys, os
out = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
def comp(name, ver, typ="library"):
    return {"bom-ref": f"pkg:cargo/{name}@{ver}", "type": typ, "name": name, "version": ver, "purl": f"pkg:cargo/{name}@{ver}"}
def doc(root, comps, deps):
    d = {"bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
         "metadata": {"timestamp": "2026-12-17T09:00:00Z",
                      "component": {"bom-ref": root, "type": "application", "name": root}},
         "components": comps}
    if deps is not None: d["dependencies"] = deps
    return d
def dep(ref, *on): return {"ref": ref, "dependsOn": list(on)}
P = lambda n, v: f"pkg:cargo/{n}@{v}"
fixtures = {}

# 1. No dependency graph at all.
fixtures["01-no-graph.json"] = doc("lab-no-graph",
    [comp("smallvec","1.6.0"), comp("time","0.1.45"), comp("crossbeam-utils","0.7.2")], None)

# 2. A graph where some packages are present but nothing first-party reaches them.
fixtures["02-unreachable-and-incomplete.json"] = doc("lab-partial",
    [comp("chrono","0.4.19"), comp("time","0.1.45"),
     comp("crossbeam","0.7.3"), comp("crossbeam-utils","0.7.2"), comp("crossbeam-utils","0.6.6"),
     comp("lock_api","0.3.4")],
    [dep("lab-partial", P("chrono","0.4.19"), P("crossbeam","0.7.3")),
     dep(P("chrono","0.4.19"), P("time","0.1.45")),
     dep(P("crossbeam","0.7.3"), P("crossbeam-utils","0.7.2")),
     dep(P("time","0.1.45")), dep(P("crossbeam-utils","0.7.2")),
     dep(P("crossbeam-utils","0.6.6")), dep(P("lock_api","0.3.4"))])

# 3. A chain of 36 packages before the vulnerable one: longer than the 32-hop cap.
hops = [comp(f"p4s-lab-hop-{i:02d}", "1.0.0") for i in range(1, 37)]
chain = [h["bom-ref"] for h in hops] + [P("time","0.1.45")]
deps = [dep("lab-long-chain", chain[0])] + [dep(a, b) for a, b in zip(chain, chain[1:])] + [dep(chain[-1])]
fixtures["03-long-chain.json"] = doc("lab-long-chain", hops + [comp("time","0.1.45")], deps)

for name, d in fixtures.items():
    with open(os.path.join(out, name), "w") as f: json.dump(d, f, indent=2); f.write("\n")
print("\n".join(sorted(fixtures)))
