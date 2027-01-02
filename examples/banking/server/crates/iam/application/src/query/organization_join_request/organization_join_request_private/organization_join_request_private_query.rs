use appletheia::query;
use banking_iam_domain::OrganizationJoinRequestId;

#[query(name = "organization_join_request_private")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrganizationJoinRequestPrivateQuery {
    pub organization_join_request_id: OrganizationJoinRequestId,
}
