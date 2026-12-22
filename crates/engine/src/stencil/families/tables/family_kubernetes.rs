//! Icons for Kubernetes: one stencil, `kubernetes`, of 40 masters in the Network category, series
//! 539. Kubernetes is a registered trademark of The Linux Foundation; DiaCraft names it as an adjective in the stencil's title, which is never part
//! of a product's name.
//!
//! The rules are the spec's (the set's own SVG files of `kubernetes/community` at one pinned commit,
//! `assets/icons/kubernetes/`, Apache-2.0 with its notice in `NOTICE`, imported by `cargo xtask icons` into
//! [`crate::stencil::icon_data::kubernetes`]; never the set's logo; `control` draws the control plane's files), (the
//! members Body and Drawing are the picture's two paints).

mod build;

use diacraft_doc::Shape;

use crate::draw::actions::{Behaviour, Local};
use crate::iconset::FilledIcon;
use crate::stencil::family::Family;
use crate::stencil::icon_data::kubernetes as art;
use crate::stencil::meta::{ActionRow, Catalog, Points, Size, Sizes, UserRow, UserValue};
use crate::stencil::{MasterSpec, More, Outline, StencilSpec, Units, names, pt, tree};

/// The stencil's series: the one of its band, 539.
const SERIES: u16 = 539;
/// The stencil's id.
const STENCIL: &str = "kubernetes";

/// The sizes on drop (M5), in inches: most masters, and the three wider ones (cronjob, k-proxy, kubelet). The spec gives each size twice, as
/// 0.7082 × 0.6889 in (17.99 × 17.5 mm) and 0.7778 × 0.6889 in (19.76 × 17.5 mm): the inches are the finer figures, and they round to the millimetres,
/// where 19.76 mm would be 0.7780 in.
const SIZE_IN: (f64, f64) = (0.7082, 0.6889);
const WIDE_IN: (f64, f64) = (0.7778, 0.6889);

/// Every master is shown and wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The four connection points: the middles of the bottom, top, left and right sides, in that order, with no direction.
static POINTS: [crate::stencil::Point; 4] = [pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0)];

/// The placeholder outline of a picture, its box: the finisher writes the group in its place.
const PICTURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// The masters in DiaCraft's order: the control plane, the node components, the infrastructure, then the resources (workloads, networking,
/// configuration and storage, the cluster, access control).
pub(in crate::stencil) const ICONS: [Icon; 40] = [
    icon("kubernetes.api", "api", false, "kubernetes k8s apiserver kube-apiserver"),
    icon("kubernetes.c-c-m", "c-c-m", false, "kubernetes k8s cloud controller manager"),
    icon("kubernetes.c-m", "c-m", false, "kubernetes k8s controller manager kube-controller-manager"),
    icon("kubernetes.sched", "sched", false, "kubernetes k8s scheduler kube-scheduler"),
    icon("kubernetes.k-proxy", "k-proxy", true, "kubernetes k8s kube-proxy network proxy"),
    icon("kubernetes.kubelet", "kubelet", true, "kubernetes k8s kubelet node agent"),
    icon("kubernetes.etcd", "etcd", false, "kubernetes k8s etcd store"),
    icon("kubernetes.control-plane", "control-plane", false, "kubernetes k8s control plane master"),
    icon("kubernetes.control", "control", false, "kubernetes k8s control plane master"),
    icon("kubernetes.node", "node", false, "kubernetes k8s node worker machine"),
    icon("kubernetes.pod", "pod", false, "kubernetes k8s pod po"),
    icon("kubernetes.deploy", "deploy", false, "kubernetes k8s deployment"),
    icon("kubernetes.rs", "rs", false, "kubernetes k8s replicaset"),
    icon("kubernetes.sts", "sts", false, "kubernetes k8s statefulset"),
    icon("kubernetes.ds", "ds", false, "kubernetes k8s daemonset"),
    icon("kubernetes.job", "job", false, "kubernetes k8s job batch"),
    icon("kubernetes.cronjob", "cronjob", true, "kubernetes k8s cronjob scheduled"),
    icon("kubernetes.hpa", "hpa", false, "kubernetes k8s autoscaler horizontal"),
    icon("kubernetes.svc", "svc", false, "kubernetes k8s service"),
    icon("kubernetes.ep", "ep", false, "kubernetes k8s endpoints"),
    icon("kubernetes.ing", "ing", false, "kubernetes k8s ingress"),
    icon("kubernetes.netpol", "netpol", false, "kubernetes k8s network policy"),
    icon("kubernetes.cm", "cm", false, "kubernetes k8s configmap config"),
    icon("kubernetes.secret", "secret", false, "kubernetes k8s secret"),
    icon("kubernetes.vol", "vol", false, "kubernetes k8s volume"),
    icon("kubernetes.pv", "pv", false, "kubernetes k8s persistent volume"),
    icon("kubernetes.pvc", "pvc", false, "kubernetes k8s persistent volume claim"),
    icon("kubernetes.sc", "sc", false, "kubernetes k8s storage class"),
    icon("kubernetes.crd", "crd", false, "kubernetes k8s custom resource definition"),
    icon("kubernetes.ns", "ns", false, "kubernetes k8s namespace"),
    icon("kubernetes.quota", "quota", false, "kubernetes k8s resource quota"),
    icon("kubernetes.limits", "limits", false, "kubernetes k8s limit range"),
    icon("kubernetes.psp", "psp", false, "kubernetes k8s pod security policy"),
    icon("kubernetes.sa", "sa", false, "kubernetes k8s service account"),
    icon("kubernetes.role", "role", false, "kubernetes k8s role rbac"),
    icon("kubernetes.rb", "rb", false, "kubernetes k8s role binding rbac"),
    icon("kubernetes.c-role", "c-role", false, "kubernetes k8s cluster role rbac"),
    icon("kubernetes.crb", "crb", false, "kubernetes k8s cluster role binding rbac"),
    icon("kubernetes.user", "user", false, "kubernetes k8s user"),
    icon("kubernetes.group", "group", false, "kubernetes k8s group"),
];

/// The icon each master of [`ICONS`] draws, in the same order (`control` draws the control plane's).
pub(in crate::stencil) static ART: [&FilledIcon; 40] = [
    &art::API,
    &art::C_C_M,
    &art::C_M,
    &art::SCHED,
    &art::K_PROXY,
    &art::KUBELET,
    &art::ETCD,
    &art::CONTROL_PLANE,
    &art::CONTROL_PLANE,
    &art::NODE,
    &art::POD,
    &art::DEPLOY,
    &art::RS,
    &art::STS,
    &art::DS,
    &art::JOB,
    &art::CRONJOB,
    &art::HPA,
    &art::SVC,
    &art::EP,
    &art::ING,
    &art::NETPOL,
    &art::CM,
    &art::SECRET,
    &art::VOL,
    &art::PV,
    &art::PVC,
    &art::SC,
    &art::CRD,
    &art::NS,
    &art::QUOTA,
    &art::LIMITS,
    &art::PSP,
    &art::SA,
    &art::ROLE,
    &art::RB,
    &art::C_ROLE,
    &art::CRB,
    &art::USER,
    &art::GROUP,
];

/// The master names (the set's short names).
static MASTER_NAMES: [(&str, &str); 40] = {
    let mut out = [("", ""); 40];
    let mut n = 0;
    while n < 40 {
        out[n] = (ICONS[n].id, ICONS[n].name);
        n += 1;
    }
    out
};

/// The stencil's title (the mark as an adjective, "<product> for <mark>").
static STENCIL_NAMES: [(&str, &str); 1] = [(STENCIL, "Icons for Kubernetes")];

/// The 40 descriptors, in DiaCraft's order.
static MASTERS: [MasterSpec; 40] = [
    master(0),
    master(1),
    master(2),
    master(3),
    master(4),
    master(5),
    master(6),
    master(7),
    master(8),
    master(9),
    master(10),
    master(11),
    master(12),
    master(13),
    master(14),
    master(15),
    master(16),
    master(17),
    master(18),
    master(19),
    master(20),
    master(21),
    master(22),
    master(23),
    master(24),
    master(25),
    master(26),
    master(27),
    master(28),
    master(29),
    master(30),
    master(31),
    master(32),
    master(33),
    master(34),
    master(35),
    master(36),
    master(37),
    master(38),
    master(39),
];

/// The one item of the menu: Labelled/Unlabelled turns `User.Unlabelled` over. Its `Checked` is a formula the finisher writes
/// (`NOT(User.Unlabelled)`), which the item's effect leaves as it is.
static ACTIONS: [ActionRow; 1] = [ActionRow::new("Labelled", "Labelled/Unlabelled").does(Behaviour::Toggle { cell: Local::User("Unlabelled") })];

/// The `User` rows on the dropped shape: the form, labelled on drop, and the reference's lock on points of a person's own.
static USER: [UserRow; 2] = [
    UserRow { name: "Unlabelled", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvDisableCustomConnectionPoints", value: UserValue::Formula("TRUE") },
];

/// What no source says of these masters.
static UNKNOWN: [&str; 3] = [
    "the US size (no US file was observed; the metric size drops in both units)",
    "what a double-click and a link do",
    "whether the reference's control icon is the control plane's picture (the set has no file of that name)",
];

static CATALOG_SIZE: Catalog = catalog(SIZE_IN);
static CATALOG_WIDE: Catalog = catalog(WIDE_IN);

/// The catalogue's entries, by identity.
#[expect(clippy::cast_possible_truncation, reason = "a place in the list of 40 fits u16")]
static CATALOG: [((u16, u16), &Catalog); 40] = {
    let mut out: [((u16, u16), &Catalog); 40] = [((0, 0), &CATALOG_SIZE); 40];
    let mut n = 0;
    while n < 40 {
        out[n] = ((SERIES, n as u16 + 1), if ICONS[n].wide { &CATALOG_WIDE } else { &CATALOG_SIZE });
        n += 1;
    }
    out
};

/// The Quick Shapes: the four the reference shows above its divider, in its order.
static QUICK: [&str; 4] = ["kubernetes.api", "kubernetes.c-c-m", "kubernetes.c-m", "kubernetes.c-role"];

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed(STENCIL, names::in_table(&STENCIL_NAMES, STENCIL), &tree::NETWORK, &MASTERS).quick(&QUICK)];

static SERIES_LIST: [(&str, u16); 1] = [(STENCIL, SERIES)];

/// The registration of the family: its stencil follows the earlier ones in More Shapes, in the Network category.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &MASTER_NAMES,
    series: &SERIES_LIST,
    catalog: &CATALOG,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// One master: its id, name (the set's short name, which is the reference's), whether it is one of the wider three (cronjob, k-proxy and
/// kubelet), and its search words (M1).
pub(in crate::stencil) struct Icon {
    pub id: &'static str,
    pub name: &'static str,
    pub wide: bool,
    pub words: &'static str,
}

const fn icon(id: &'static str, name: &'static str, wide: bool, words: &'static str) -> Icon {
    Icon { id, name, wide, words }
}

/// The descriptor of the master at `place` (0 up) of [`ICONS`].
#[expect(clippy::cast_possible_truncation, reason = "a place in ICONS fits u16")]
const fn master(place: usize) -> MasterSpec {
    let (width, height) = if ICONS[place].wide { WIDE_IN } else { SIZE_IN };
    MasterSpec {
        identity: (SERIES, place as u16 + 1),
        id: ICONS[place].id,
        name: names::in_table(&MASTER_NAMES, ICONS[place].id),
        width,
        height,
        outline: PICTURE,
        points: &POINTS,
        more: &PLAIN,
    }
}

/// What the catalogue knows of a master of `size` inches.
const fn catalog(size: (f64, f64)) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(Size { width: size.0, height: size.1 }) },
        actions: &ACTIONS,
        user: &USER,
        points: Points::Observed(4),
        unknown: &UNKNOWN,
        ..Catalog::NONE
    }
}

/// The place in [`ICONS`] of the master of this family at `spec`'s identity, `None` for any other master.
fn place_of(spec: &MasterSpec) -> Option<usize> {
    let (series, at) = spec.identity;
    if series != SERIES {
        return None;
    }
    let place = usize::from(at.checked_sub(1)?);
    ICONS.get(place).filter(|i| i.id == spec.id).map(|_| place)
}

/// The finisher: the group of a master of this family. Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(place) = place_of(spec)
        && let (Some(icon), Some(art)) = (ICONS.get(place), ART.get(place))
    {
        build::finish(icon, art, spec.size_in(units), shape);
    }
}

/// The search words of a master of this family (M1), by its id.
fn keywords(id: &str) -> &'static str {
    ICONS.iter().find(|i| i.id == id).map_or("", |i| i.words)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_kubernetes/tests.rs"]
mod tests;
