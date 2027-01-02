use appletheia::read_model_relationship_key;

#[read_model_relationship_key]
pub enum OrganizationJoinRequestReadModelRelationshipKey {
    Organization,
    Requester,
}
