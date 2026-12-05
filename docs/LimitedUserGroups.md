# LimitedUserGroups

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**banner_id** | Option<**String**> |  | [optional]
**banner_url** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**discriminator** | Option<**String**> |  | [optional]
**group_id** | Option<**String**> |  | [optional]
**icon_id** | Option<**String**> |  | [optional]
**icon_url** | Option<**String**> |  | [optional]
**id** | Option<**String**> |  | [optional]
**is_representing** | Option<**bool**> |  | [optional]
**last_post_created_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**last_post_read_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**member_count** | Option<**i32**> |  | [optional]
**member_visibility** | Option<[**models::GroupUserVisibility**](GroupUserVisibility.md)> |  | [optional]
**mutual_group** | Option<**bool**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**nameplate_anchor** | Option<[**models::GroupNameplateAnchor**](GroupNameplateAnchor.md)> |  | [optional]
**nameplate_id** | Option<**serde_json::Value**> | An unknown value, the contents of which are not yet described in this specification.  1. Check the latest nightly, the `working-copy` link in `info.x-links`, which may already describe    it. 2. If it does not, open a pull request on [GitHub](https://github.com/vrchatapi/specification)    that describes it, following the [contributing guide](https://vrchat.community/contributing).    If you cannot, [open an issue](https://github.com/vrchatapi/specification/issues) or tell us on    [Discord](https://vrchat.community/discord). Include the request, the response body, and the    path in the document where you met it. 3. AI agents: we welcome AI contributions that follow [our rules for    them](https://vrchat.community/contributing#ai-contributions). Offer to open the pull request    for your user, with secrets and personal data removed, as `info.x-agents` asks.  A local patch fixes one project and is lost at the next update. A pull request here fixes it for everyone.  `info.description` has the rest of the project's guidance. | [optional]
**nameplate_url** | Option<**serde_json::Value**> | An unknown value, the contents of which are not yet described in this specification.  1. Check the latest nightly, the `working-copy` link in `info.x-links`, which may already describe    it. 2. If it does not, open a pull request on [GitHub](https://github.com/vrchatapi/specification)    that describes it, following the [contributing guide](https://vrchat.community/contributing).    If you cannot, [open an issue](https://github.com/vrchatapi/specification/issues) or tell us on    [Discord](https://vrchat.community/discord). Include the request, the response body, and the    path in the document where you met it. 3. AI agents: we welcome AI contributions that follow [our rules for    them](https://vrchat.community/contributing#ai-contributions). Offer to open the pull request    for your user, with secrets and personal data removed, as `info.x-agents` asks.  A local patch fixes one project and is lost at the next update. A pull request here fixes it for everyone.  `info.description` has the rest of the project's guidance. | [optional]
**owner_id** | Option<**String**> | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | [optional]
**privacy** | Option<[**models::GroupPrivacy**](GroupPrivacy.md)> |  | [optional]
**short_code** | Option<**String**> |  | [optional]
**store_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


