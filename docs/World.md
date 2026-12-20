# World

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ai_disclosure** | **String** | The author's account of how AI was used in the world. Empty when the author gave none. | 
**author_icon_url** | Option<**String**> |  | [optional]
**author_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**author_name** | **String** |  | 
**capacity** | **i32** |  | 
**created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**default_content_settings** | Option<[**models::InstanceContentSettings**](InstanceContentSettings.md)> |  | [optional]
**description** | **String** |  | 
**disabled_prop_abilities** | Option<**Vec<String>**> |  | [optional]
**favorites** | Option<**i32**> |  | [optional][default to 0]
**featured** | **bool** |  | [default to false]
**heat** | **i32** |  | [default to 0]
**id** | **String** | WorldID be \"offline\" on User profiles if you are not friends with that user. | 
**image_url** | **String** |  | 
**instance_names** | Option<**std::collections::HashMap<String, String>**> | The display name of each instance, keyed by instance ID. | [optional]
**instances** | Option<[**Vec<Vec<serde_json::Value>>**](Vec.md)> | Will always be an empty list when unauthenticated. | [optional]
**is_hype_train_eligible** | Option<**bool**> |  | [optional]
**labs_publication_date** | **String** |  | 
**major_updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**name** | **String** |  | 
**namespace** | Option<**String**> |  | [optional]
**occupants** | Option<**i32**> | Will always be `0` when unauthenticated. | [optional][default to 0]
**organization** | **String** |  | [default to vrchat]
**pending_upload** | Option<**bool**> |  | [optional]
**popularity** | **i32** |  | [default to 0]
**preview_youtube_id** | Option<**String**> |  | [optional]
**private_occupants** | Option<**i32**> | Will always be `0` when unauthenticated. | [optional][default to 0]
**public_occupants** | Option<**i32**> | Will always be `0` when unauthenticated. | [optional][default to 0]
**publication_date** | **String** |  | 
**recommended_capacity** | **i32** |  | 
**release_status** | [**models::ReleaseStatus**](ReleaseStatus.md) |  | 
**slim_instances** | Option<[**Vec<models::WorldSlimInstance>**](WorldSlimInstance.md)> |  | [optional]
**store_id** | Option<**String**> |  | [optional]
**supported_platforms** | **Vec<String>** |  | 
**tags** | **Vec<String>** |  | 
**thumbnail_image_url** | **String** |  | 
**udon_products** | Option<**Vec<String>**> |  | [optional]
**unity_packages** | Option<[**Vec<models::UnityPackage>**](UnityPackage.md)> | Empty if unauthenticated. | [optional]
**updated_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**url_list** | Option<**Vec<String>**> |  | [optional]
**version** | **i32** |  | [default to 0]
**visits** | **i32** |  | [default to 0]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


