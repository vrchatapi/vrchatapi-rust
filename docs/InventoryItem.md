# InventoryItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**acquisition** | Option<**String**> |  | [optional]
**attribution** | Option<[**models::GlobalInventoryItemAttribution**](GlobalInventoryItemAttribution.md)> |  | [optional]
**collections** | **Vec<String>** |  | 
**created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**default_attributes** | [**std::collections::HashMap<String, models::InventoryDefaultAttributesValue>**](InventoryDefaultAttributesValue.md) |  | 
**description** | **String** |  | 
**equip_slot** | Option<**String**> |  | [optional][default to ]
**equip_slots** | Option<**Vec<String>**> |  | [optional]
**expiry_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**flags** | **Vec<String>** |  | 
**holder_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**id** | **String** |  | 
**image_url** | **String** |  | 
**is_archived** | **bool** |  | 
**is_seen** | **bool** |  | 
**item_type** | **String** |  | [default to bundle]
**item_type_label** | **String** |  | 
**last_equipped** | Option<**std::collections::HashMap<String, serde_json::Value>**> |  | [optional]
**last_equipped_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**metadata** | [**models::InventoryMetadata**](InventoryMetadata.md) |  | 
**name** | **String** |  | 
**quantifiable** | **bool** |  | 
**tags** | **Vec<String>** |  | 
**template_id** | **String** |  | 
**template_created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**template_updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**user_attributes** | [**models::InventoryUserAttributes**](InventoryUserAttributes.md) |  | 
**validate_user_attributes** | **bool** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


