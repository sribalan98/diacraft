//! The search words of the C4 Model masters, by their ids.

/// The search words of the master with this id, space separated, or `""`. Plain words for what each is called in other places or is used for (the C4 model's own names for
/// its elements and its diagrams, and the words people use for a user, a system, a service and a queue).
pub(in crate::stencil) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "c4.person" => "actor user role persona customer stakeholder human",
        "c4.software-system" => "system application product software service",
        "c4.container" => "application app service web api runtime deployable",
        "c4.component" => "module class package part library",
        "c4.database-container" => "database db data store sql schema storage",
        "c4.queue-container" => "queue topic message broker bus stream",
        "c4.boundary" => "boundary scope system enterprise group border frame region",
        "c4.deployment-node" => "deployment node server host machine environment cluster",
        "c4.infrastructure-node" => "infrastructure dns load balancer gateway proxy appliance",
        "c4.title" => "title heading diagram caption name",
        "c4.key" => "key legend explanation",
        "c4.relationship" => "relationship line dependency interaction uses connector flow",
        _ => "",
    }
}
