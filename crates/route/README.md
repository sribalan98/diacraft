# diacraft-route

`diacraft-route` finds right-angle paths for connectors. A path goes round boxes and keeps clear of other connectors. The search
stops when its work budget runs out.

It is a layer-2 crate on the standard library alone. It knows nothing of a document, so it can move into craft-libs for the other
Craft apps. The engine decides which shapes are obstacles; this crate finds the route. The engine's second try of a connector
whose path meets a shape takes the router's way round (`crates/engine/src/draw/route/obstacle_detour.rs`), and the window's routing
preview calls it too.

## What it does

`route(&Obstacles, &Wires, &Request, &Settings, &mut Work) -> Outcome` takes:

- the boxes to go round (`Obstacle`: an id, a box, and whether level or upright legs may run through it);
- the legs of the other connectors (`Wire`: legs and the shapes their ends are glued to);
- two ends (`End`: a point, the ways it may leave, and the obstacle it stands on);
- the settings: clearance, stub, spacing, and the costs of a bend, a crossing, running near a wire and leaning against a flow.

It returns the corners of a route (`Outcome::Routed`), or `NoWay`, `OutOfWork` or a refusal in words.

A route leaves each end by a **stub** along a way the end allows, shortened when another box is nearer, and arrives against the
end's way. It enters no obstacle grown by the clearance unless the obstacle lets it through or is exempt. Its cost is its length
plus a cost for each bend, each wire leg crossed and each unit run too near a wire.

With no route at the full clearance, the search runs again at half, a quarter and none, with the stub at half, a quarter and none
too. At each of these, a try that finds no way runs again on an area about three times as wide before the next smaller clearance. The
route is then centred: a Z's middle leg lies half way between the boxes.

`enters_any(&Obstacles, &[Point], exempt, &mut Work) -> bool` tells whether a leg goes into a box that does not let it through.
The engine keeps its first try of a connector by this test.

## The algorithm, and where it comes from

The algorithm is ours, written from the published one: Wybrow, Marriott and Stuckey, *Orthogonal Connector Routing*, Graph
Drawing 2009 (LNCS 5849).

- **The grid** is the Hanan grid of the routing area: lines along the grown obstacles' edges, through the ends and their stubs,
  and at the spacing beside each kept-apart wire. It is never built: its lines are two sorted lists, a vertex is a pair of
  indexes, and the search asks the obstacle buckets whether an edge is blocked.
- **The search** is A\* over (vertex, way of arrival). The heuristic is the Manhattan distance plus the bends the ends force
  (`forced_bends`, from a table of every sequence of at most six legs). It is a consistent lower bound, so the route found is the
  cheapest of the grid.
- **The buckets** are the uniform grid of the engine's snap index: a `BTreeMap` of cells and a list of big boxes. Each entry
  visited is charged.

No code was copied from `ortho-router` or `connector-routing`, and nothing of the LGPL routing library their surveys name was
read. `docs/provenance.md` has no row for this crate.

## Limits (every input is hostile)

| Limit | Value | Past it |
|---|---|---|
| Coordinates | within 1e6 of the origin, finite | A box or a leg is left out and counted; an end is refused |
| Obstacles in an area / wires in an area | 2,048 / 4,096 | `OutOfWork` |
| Lines on one axis | 8,192 | `OutOfWork` |
| States one route's searches expand | 200,000 | `OutOfWork` |
| Steps of one route (states, pushes, bucket entries, lines) | 2,000,000, and no more than the work it is given | `OutOfWork` |
| Bucket entries one edge query visits | 4,096 | The edge counts as blocked and the answer's `cut` says so |
| Points of a route | 48 | `Refused` |

Every loop charges a `Work` before it runs. The same input gives the same route, bit for bit, on every machine: no hash map's
order is in any result, and there is no clock, no thread and no recursion.

## What it does not do

It does not nudge connectors already routed, route Steiner trees, curve a route or read a document. Straight and
centre-to-centre connectors are not searched.

## Tests

`integration-tests/crates/route/it/` holds the composed vectors (`vectors.rs`), two oracles written apart from the search (`oracle.rs`) that `props.rs`
holds the router's cost to on random scenes, mirrored and turned scenes (`symmetry.rs`), and counted hostile inputs
(`hostile.rs`). `fuzz/` is the `route_scene` target.
