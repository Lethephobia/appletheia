use appletheia::read_model_attribute_key;

#[read_model_attribute_key]
pub enum OrganizationReadModelAttributeKey {
    Status,
    CreatedAt,
    Handle,
    DisplayName,
    Description,
    WebsiteUrl,
    Picture,
}
