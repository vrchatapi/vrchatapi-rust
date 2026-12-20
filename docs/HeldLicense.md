# HeldLicense

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**for_action** | [**models::LicenseAction**](LicenseAction.md) |  | 
**for_id** | **String** | The ID of what the license is for, of the type given by `forType`. | 
**for_name** | **String** |  | 
**for_type** | [**models::LicenseType**](LicenseType.md) |  | 
**created** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**id** | **String** |  | 
**is_active** | **bool** |  | 
**is_current** | **bool** |  | 
**license_holder_display_name** | **String** |  | 
**license_holder_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**license_holder_type** | **String** |  | 
**notes** | **Vec<serde_json::Value>** |  | 
**owner_display_name** | **String** |  | 
**owner_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**product_id** | **String** |  | 
**product_type** | [**models::ProductType**](ProductType.md) |  | 
**tags** | **Vec<String>** |  | 
**until_date** | **chrono::DateTime<chrono::FixedOffset>** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


