use crate::error::NautyError;
use crate::nauty_graph::DenseGraph;
use crate::nauty_graph::RawGraphData;
use crate::nauty_graph::SparseGraph;
use crate::nauty_graph::inv_perm;

use std::cmp::Ord;
use std::convert::Infallible;
use std::fmt::Debug;
use std::hash::Hash;

use nauty_Traces_sys::{
    FALSE, MTOOBIG, NTOOBIG, TRUE, densenauty, empty_graph, optionblk, statsblk,
};
use nauty_Traces_sys::{
    SG_FREE, Traces, TracesOptions, TracesStats, sparsegraph, sparsenauty,
};
use petgraph::graph::UnGraph;
use petgraph::{
    EdgeType,
    graph::{Graph, IndexType},
};

/// Find the canonical labelling for a graph
pub trait IntoCanon {
    fn into_canon(self) -> Self;
}

/// Try to find the canonical labelling for a graph
pub trait TryIntoCanon {
    type Error;

    fn try_into_canon(self) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

/// Use sparse nauty to find the canonical labelling
pub trait IntoCanonNautySparse {
    fn into_canon_nauty_sparse(self) -> Self;
}

/// Use sparse nauty to find the canonical labelling
pub trait TryIntoCanonNautySparse {
    type Error;

    fn try_into_canon_nauty_sparse(self) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

/// Use dense nauty to find the canonical labelling
pub trait IntoCanonNautyDense {
    fn into_canon_nauty_dense(self) -> Self;
}

/// Use dense nauty to find the canonical labelling
pub trait TryIntoCanonNautyDense {
    type Error;

    fn try_into_canon_nauty_dense(self) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

/// Use Traces to find the canonical labelling
pub trait IntoCanonTraces {
    fn into_canon_traces(self) -> Self;
}

/// Use Traces to find the canonical labelling
pub trait TryIntoCanonTraces {
    type Error;

    fn try_into_canon_traces(self) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

impl<N, E, Ty: EdgeType, Ix: IndexType> IntoCanon for Graph<N, E, Ty, Ix>
where
    Graph<N, E, Ty, Ix>: TryIntoCanon,
    <Graph<N, E, Ty, Ix> as TryIntoCanon>::Error: Debug,
{
    fn into_canon(self) -> Self {
        self.try_into_canon().unwrap()
    }
}

impl<N, E, Ty: EdgeType, Ix: IndexType> TryIntoCanon for Graph<N, E, Ty, Ix>
where
    N: Ord,
    E: Hash + Ord,
{
    type Error = NautyError;

    fn try_into_canon(self) -> Result<Self, Self::Error> {
        self.try_into_canon_nauty_dense()
    }
}

impl<N, E, Ty, Ix: IndexType> TryIntoCanonNautySparse for Graph<N, E, Ty, Ix>
where
    N: Ord,
    E: Hash + Ord,
    Ty: EdgeType,
{
    type Error = Infallible;

    fn try_into_canon_nauty_sparse(self) -> Result<Self, Self::Error> {
        if self.node_count() == 0 {
            return Ok(self);
        }
        let mut options = if self.is_directed() {
            optionblk::default_sparse_digraph()
        } else {
            optionblk::default_sparse()
        };
        options.getcanon = TRUE;
        options.defaultptn = FALSE;
        options.digraph = if self.is_directed() { TRUE } else { FALSE };
        let mut stats = statsblk::default();
        let mut sg = SparseGraph::from(self);
        let mut orbits = vec![0; sg.g.v.len()];
        let mut cg = sparsegraph::default();
        unsafe {
            sparsenauty(
                &mut (&mut sg.g).into(),
                sg.nodes.lab.as_mut_ptr(),
                sg.nodes.ptn.as_mut_ptr(),
                orbits.as_mut_ptr(),
                &mut options,
                &mut stats,
                &mut cg,
            );
            SG_FREE(&mut cg);
        }
        debug_assert_eq!(stats.errstatus, 0);
        Ok(sg.into())
    }
}

impl<N, E, Ty, Ix> IntoCanonNautySparse for Graph<N, E, Ty, Ix>
where
    Graph<N, E, Ty, Ix>: TryIntoCanonNautySparse,
    <Graph<N, E, Ty, Ix> as TryIntoCanonNautySparse>::Error: Debug,
{
    fn into_canon_nauty_sparse(self) -> Self {
        self.try_into_canon_nauty_sparse().unwrap()
    }
}

impl<N, E, Ty, Ix: IndexType> TryIntoCanonNautyDense for Graph<N, E, Ty, Ix>
where
    N: Ord,
    E: Hash + Ord,
    Ty: EdgeType,
{
    type Error = NautyError;

    fn try_into_canon_nauty_dense(self) -> Result<Self, Self::Error> {
        use ::std::os::raw::c_int;
        use NautyError::*;

        if self.node_count() == 0 {
            return Ok(self);
        }
        let mut options = if self.is_directed() {
            optionblk::default_digraph()
        } else {
            optionblk::default()
        };
        options.getcanon = TRUE;
        options.defaultptn = FALSE;
        options.digraph = if self.is_directed() { TRUE } else { FALSE };
        let mut stats = statsblk::default();
        let mut dg = DenseGraph::from(self);
        let mut orbits = vec![0; dg.n];
        let mut cg = empty_graph(dg.m, dg.n);
        unsafe {
            densenauty(
                dg.g.as_mut_ptr(),
                dg.nodes.lab.as_mut_ptr(),
                dg.nodes.ptn.as_mut_ptr(),
                orbits.as_mut_ptr(),
                &mut options,
                &mut stats,
                dg.m as c_int,
                dg.n as c_int,
                cg.as_mut_ptr(),
            );
        }
        match stats.errstatus {
            0 => Ok(dg.into()),
            MTOOBIG => Err(MTooBig),
            NTOOBIG => Err(NTooBig),
            _ => unreachable!(),
        }
    }
}

impl<N, E, Ty, Ix> IntoCanonNautyDense for Graph<N, E, Ty, Ix>
where
    Graph<N, E, Ty, Ix>: TryIntoCanonNautyDense,
    <Graph<N, E, Ty, Ix> as TryIntoCanonNautyDense>::Error: Debug,
{
    fn into_canon_nauty_dense(self) -> Self {
        self.try_into_canon_nauty_dense().unwrap()
    }
}

impl<N, E, Ix: IndexType> TryIntoCanonTraces for UnGraph<N, E, Ix>
where
    N: Ord,
    E: Hash + Ord,
{
    type Error = Infallible;

    fn try_into_canon_traces(self) -> Result<Self, Self::Error> {
        if self.node_count() == 0 {
            return Ok(self);
        }
        let mut options = TracesOptions {
            getcanon: TRUE,
            defaultptn: FALSE,
            digraph: FALSE,
            ..Default::default()
        };
        let mut stats = TracesStats::default();
        let mut sg = SparseGraph::from(self);
        let mut orbits = vec![0; sg.g.v.len()];
        let mut cg = sparsegraph::default();
        unsafe {
            Traces(
                &mut (&mut sg.g).into(),
                sg.nodes.lab.as_mut_ptr(),
                sg.nodes.ptn.as_mut_ptr(),
                orbits.as_mut_ptr(),
                &mut options,
                &mut stats,
                &mut cg,
            );
            SG_FREE(&mut cg);
        }
        debug_assert_eq!(stats.errstatus, 0);
        Ok(sg.into())
    }
}

impl<N, E, Ix> IntoCanonTraces for UnGraph<N, E, Ix>
where
    UnGraph<N, E, Ix>: TryIntoCanonTraces,
    <UnGraph<N, E, Ix> as TryIntoCanonTraces>::Error: Debug,
{
    fn into_canon_traces(self) -> Self {
        self.try_into_canon_traces().unwrap()
    }
}

/// A graph's canonical labelling together with the orbits of its automorphism
/// group, in the caller's vertex indices. Vertices in one orbit may be
/// labelled in any canonical order, so `orbits` gives the invariant grouping.
#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CanonLabelling {
    /// Each vertex's position in the canonical form, a permutation of `0..n`.
    pub labelling: Vec<usize>,
    /// The automorphism orbits: two vertices share a value exactly when a
    /// symmetry maps one onto the other.
    pub orbits: Vec<usize>,
}

// Map nauty's canonical labelling `lab` and `orbits`, in nauty's internal
// numbering, back to the caller's vertices using the `relabel` recorded when
// the graph was built (`relabel[caller] = nauty`).
fn caller_labelling(
    lab: &[std::os::raw::c_int],
    orbits: &[std::os::raw::c_int],
    relabel: &[usize],
) -> CanonLabelling {
    let inv_relabel = inv_perm(relabel);
    let canon_pos = inv_perm(lab);
    let num_real = relabel.len();

    // Rank the real vertices by canonical position, so the auxiliary
    // weight-vertices (which have no caller preimage) leave no gaps.
    let mut order = Vec::from_iter(0..num_real);
    order.sort_by_key(|&v| canon_pos[relabel[v]]);
    let mut labelling = vec![0; num_real];
    for (rank, &v) in order.iter().enumerate() {
        labelling[v] = rank;
    }

    // A real vertex's orbit representative is itself real, so it has a
    // caller preimage.
    let orbits = Vec::from_iter(
        (0..num_real).map(|v| inv_relabel[orbits[relabel[v]] as usize]),
    );
    CanonLabelling { labelling, orbits }
}

/// Use Traces to find the canonical labelling and orbits
pub trait TryIntoCanonLabellingTraces {
    type Error;

    fn try_into_canon_labelling_traces(
        self,
    ) -> Result<CanonLabelling, Self::Error>;
}

impl<N, E, Ix: IndexType> TryIntoCanonLabellingTraces for UnGraph<N, E, Ix>
where
    N: Ord,
    E: Hash + Ord,
{
    type Error = Infallible;

    fn try_into_canon_labelling_traces(
        self,
    ) -> Result<CanonLabelling, Self::Error> {
        if self.node_count() == 0 {
            return Ok(CanonLabelling::default());
        }
        let mut options = TracesOptions {
            getcanon: TRUE,
            defaultptn: FALSE,
            digraph: FALSE,
            ..Default::default()
        };
        let mut stats = TracesStats::default();
        let mut g = RawGraphData::from(self);
        // remember how the vertex labels were changed so we can undo it
        // for the labelling and orbits
        let relabel = std::mem::take(&mut g.relabel);
        let mut sg = SparseGraph::from(g);
        let mut orbits = vec![0; sg.g.v.len()];
        let mut cg = sparsegraph::default();
        unsafe {
            Traces(
                &mut (&mut sg.g).into(),
                sg.nodes.lab.as_mut_ptr(),
                sg.nodes.ptn.as_mut_ptr(),
                orbits.as_mut_ptr(),
                &mut options,
                &mut stats,
                &mut cg,
            );
            SG_FREE(&mut cg);
        }
        debug_assert_eq!(stats.errstatus, 0);
        Ok(caller_labelling(&sg.nodes.lab, &orbits, &relabel))
    }
}

#[cfg(test)]
mod tests {
    use super::super::cmp::IsIdentical;
    use super::*;
    use crate::autom::TryIntoAutomGroup;
    use petgraph::{
        Directed, Undirected,
        algo::isomorphism::is_isomorphic,
        graph::{Graph, UnGraph},
    };
    use rand::prelude::*;
    use std::collections::{BTreeMap, BTreeSet};
    use testing::{GraphIter, randomize_labels};

    use rand_xoshiro::Xoshiro256Plus;

    use log::debug;

    fn log_init() {
        let _ = env_logger::builder().is_test(true).try_init();
    }

    #[test]
    fn triangle() {
        log_init();

        use petgraph::visit::NodeIndexable;
        let mut g1 = UnGraph::<u8, ()>::from_edges([
            (0, 0),
            (1, 1),
            (0, 1),
            (0, 2),
            (1, 2),
            (1, 2),
        ]);
        *g1.node_weight_mut(g1.from_index(0)).unwrap() = 2;
        *g1.node_weight_mut(g1.from_index(1)).unwrap() = 2;
        let g1 = g1.into_canon();

        let mut g2 = UnGraph::<u8, ()>::from_edges([
            (0, 0),
            (1, 1),
            (0, 1),
            (0, 2),
            (0, 2),
            (1, 2),
        ]);
        *g2.node_weight_mut(g2.from_index(0)).unwrap() = 2;
        *g2.node_weight_mut(g2.from_index(1)).unwrap() = 2;
        let g2 = g2.into_canon();

        assert!(g1.is_identical(&g2));
    }

    #[test]
    fn random_canon_nauty_sparse_undirected() {
        log_init();

        let mut rng = Xoshiro256Plus::seed_from_u64(0);
        let graphs = GraphIter::<Undirected>::default();

        for g in graphs.take(1000) {
            debug!("Initial graph: {g:#?}");
            let gg = randomize_labels(g.clone(), &mut rng);
            debug!("Randomised graph: {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            let g = g.into_canon_nauty_sparse();
            debug!("Canonical graph (from initial): {g:#?}");
            assert!(is_isomorphic(&g, &gg));
            let gg = gg.into_canon_nauty_sparse();
            debug!("Canonical graph (from randomised): {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            assert!(g.is_identical(&gg));
        }
    }

    #[test]
    fn random_canon_nauty_sparse_directed() {
        log_init();

        let mut rng = Xoshiro256Plus::seed_from_u64(0);
        let graphs = GraphIter::<Directed>::default();

        for g in graphs.take(700) {
            debug!("Initial graph: {g:#?}");
            let gg = randomize_labels(g.clone(), &mut rng);
            debug!("Randomised graph: {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            let g = g.into_canon_nauty_sparse();
            debug!("Canonical graph (from initial): {g:#?}");
            assert!(is_isomorphic(&g, &gg));
            let gg = gg.into_canon_nauty_sparse();
            debug!("Canonical graph (from randomised): {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            assert!(g.is_identical(&gg));
        }
    }

    #[test]
    fn random_canon_nauty_dense_undirected() {
        log_init();

        let mut rng = Xoshiro256Plus::seed_from_u64(0);
        let graphs = GraphIter::<Undirected>::default();

        for g in graphs.take(1000) {
            debug!("Initial graph: {g:#?}");
            let gg = randomize_labels(g.clone(), &mut rng);
            debug!("Randomised graph: {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            let g = g.into_canon_nauty_dense();
            debug!("Canonical graph (from initial): {g:#?}");
            assert!(is_isomorphic(&g, &gg));
            let gg = gg.into_canon_nauty_dense();
            debug!("Canonical graph (from randomised): {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            assert!(g.is_identical(&gg));
        }
    }

    #[test]
    fn random_canon_nauty_dense_directed() {
        log_init();

        let mut rng = Xoshiro256Plus::seed_from_u64(0);
        let graphs = GraphIter::<Directed>::default();

        for g in graphs.take(700) {
            debug!("Initial graph: {g:#?}");
            let gg = randomize_labels(g.clone(), &mut rng);
            debug!("Randomised graph: {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            let g = g.into_canon_nauty_dense();
            debug!("Canonical graph (from initial): {g:#?}");
            assert!(is_isomorphic(&g, &gg));
            let gg = gg.into_canon_nauty_dense();
            debug!("Canonical graph (from randomised): {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            assert!(g.is_identical(&gg));
        }
    }

    #[test]
    fn random_canon_traces_undirected() {
        log_init();

        let mut rng = Xoshiro256Plus::seed_from_u64(0);
        let graphs = GraphIter::<Undirected>::default();

        for g in graphs.take(1000) {
            debug!("Initial graph: {g:#?}");
            let gg = randomize_labels(g.clone(), &mut rng);
            debug!("Randomised graph: {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            let g = g.into_canon_traces();
            debug!("Canonical graph (from initial): {g:#?}");
            assert!(is_isomorphic(&g, &gg));
            let gg = gg.into_canon_traces();
            debug!("Canonical graph (from randomised): {gg:#?}");
            assert!(is_isomorphic(&g, &gg));
            assert!(g.is_identical(&gg));
        }
    }

    #[test]
    fn asym() {
        log_init();

        let g = UnGraph::<(), ()>::from_edges([(0, 1), (1, 0)]);
        assert!(is_isomorphic(&g, &g.clone().into_canon()));
    }

    #[test]
    fn empty() {
        log_init();

        let g = Graph::<(), (), _>::new_undirected();
        assert!(g.is_identical(&g.clone().into_canon()));
    }

    fn orbit_partition(reps: &[usize]) -> BTreeSet<BTreeSet<usize>> {
        let mut classes: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for (vertex, &rep) in reps.iter().enumerate() {
            classes.entry(rep).or_default().insert(vertex);
        }
        classes.into_values().collect()
    }

    fn group_orbits(
        group: &[Vec<usize>],
        n: usize,
    ) -> BTreeSet<BTreeSet<usize>> {
        (0..n)
            .map(|vertex| group.iter().map(|perm| perm[vertex]).collect())
            .collect()
    }

    #[test]
    fn path_labelling() {
        log_init();

        // In a 3-path the two ends form one orbit and the centre another.
        let g = UnGraph::<(), ()>::from_edges([(0, 1), (1, 2)]);
        let cl = g.try_into_canon_labelling_traces().unwrap();
        let mut labels = cl.labelling.clone();
        labels.sort_unstable();
        assert_eq!(labels, [0, 1, 2]);
        assert_eq!(cl.orbits[0], cl.orbits[2]);
        assert_ne!(cl.orbits[0], cl.orbits[1]);
    }

    #[test]
    fn star_labelling() {
        log_init();

        // A star's centre is its own orbit; its four leaves share one.
        let g = UnGraph::<(), ()>::from_edges([(0, 1), (0, 2), (0, 3), (0, 4)]);
        let cl = g.try_into_canon_labelling_traces().unwrap();
        let mut labels = cl.labelling.clone();
        labels.sort_unstable();
        assert_eq!(labels, [0, 1, 2, 3, 4]);
        for leaf in 2..=4 {
            assert_eq!(cl.orbits[1], cl.orbits[leaf]);
        }
        assert_ne!(cl.orbits[0], cl.orbits[1]);
    }

    #[test]
    fn weighted_path_labelling() {
        log_init();

        // Distinct node weights leave no symmetry: every vertex is its own
        // orbit.
        use petgraph::visit::NodeIndexable;
        let mut g = UnGraph::<u8, ()>::from_edges([(0, 1), (1, 2)]);
        *g.node_weight_mut(g.from_index(0)).unwrap() = 1;
        *g.node_weight_mut(g.from_index(1)).unwrap() = 2;
        *g.node_weight_mut(g.from_index(2)).unwrap() = 3;
        let cl = g.try_into_canon_labelling_traces().unwrap();
        assert_eq!(BTreeSet::from_iter(cl.orbits).len(), 3);
    }

    #[test]
    fn random_labelling_traces_undirected() {
        log_init();

        // The labelling is a permutation, and the orbits agree with those the
        // automorphism group induces.
        for g in GraphIter::<Undirected>::default().take(1000) {
            let n = g.node_count();
            debug!("Graph: {g:#?}");
            let cl = g.clone().try_into_canon_labelling_traces().unwrap();
            let mut labels = cl.labelling.clone();
            labels.sort_unstable();
            assert_eq!(labels, Vec::from_iter(0..n));

            let group = g.clone().try_into_autom_group().unwrap();
            assert_eq!(orbit_partition(&cl.orbits), group_orbits(&group.0, n));
        }
    }
}
