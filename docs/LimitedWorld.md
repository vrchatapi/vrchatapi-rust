# LimitedWorld

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**author_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**author_name** | **String** |  | 
**capacity** | **i32** |  | 
**created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**default_content_settings** | Option<[**models::InstanceContentSettings**](InstanceContentSettings.md)> |  | [optional]
**disabled_prop_abilities** | Option<**Vec<String>**> |  | [optional]
**favorites** | **i32** |  | [default to 0]
**heat** | **i32** |  | [default to 0]
**id** | **String** | WorldID be \"offline\" on User profiles if you are not friends with that user. | 
**image_url** | **String** |  | 
**is_hype_train_eligible** | Option<**bool**> |  | [optional]
**labs_publication_date** | **String** |  | 
**major_updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**name** | **String** |  | 
**occupants** | **i32** |  | [default to 0]
**organization** | **String** |  | [default to vrchat]
**pending_upload** | Option<**bool**> |  | [optional]
**popularity** | **i32** |  | [default to 0]
**preview_youtube_id** | Option<**String**> |  | [optional]
**publication_date** | **String** |  | 
**recommended_capacity** | Option<**i32**> |  | [optional]
**release_status** | [**models::ReleaseStatus**](ReleaseStatus.md) |  | 
**store_id** | Option<**String**> |  | [optional]
**supported_platforms** | **Vec<String>** |  | 
**tags** | **Vec<String>** |  | 
**thumbnail_image_url** | **String** |  | 
**udon_products** | Option<**Vec<String>**> |  | [optional]
**unity_packages** | [**Vec<models::LimitedUnityPackage>**](LimitedUnityPackage.md) |  | 
**updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**visits** | Option<**i32**> |  | [optional][default to 0]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


