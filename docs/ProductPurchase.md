# ProductPurchase

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**buyer_display_name** | **String** |  | 
**buyer_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**first_party** | Option<**bool**> |  | [optional]
**is_buyer** | **bool** |  | 
**is_gift** | **bool** |  | 
**is_receiver** | **bool** |  | 
**is_seller** | **bool** |  | 
**ledger_transaction_id** | Option<**i32**> |  | [optional]
**listing_currently_available** | **bool** |  | 
**listing_description** | Option<**String**> |  | [optional]
**listing_display_name** | **String** |  | 
**listing_id** | **String** |  | 
**listing_image_id** | Option<**String**> |  | 
**listing_subtitle** | Option<**String**> |  | [optional]
**listing_type** | [**models::ProductListingType**](ProductListingType.md) |  | 
**products** | [**Vec<models::ProductPurchaseProduct>**](ProductPurchaseProduct.md) |  | 
**purchase_active** | **bool** |  | 
**purchase_context** | [**models::ProductPurchaseContext**](ProductPurchaseContext.md) |  | 
**purchase_current_status** | **String** |  | 
**purchase_date** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**purchase_duration** | Option<**i32**> |  | [optional]
**purchase_duration_type** | Option<**String**> |  | [optional]
**purchase_end_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | 
**purchase_fee** | Option<**i32**> |  | [optional]
**purchase_id** | **String** |  | 
**purchase_latest** | **bool** |  | 
**purchase_original_end_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**purchase_price** | **i32** |  | 
**purchase_quantity** | **i32** |  | 
**purchase_start_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | 
**purchase_token** | Option<**serde_json::Value**> |  | [optional]
**purchase_type** | **String** |  | 
**purchase_unit_price** | **i32** |  | 
**purchase_value** | Option<**i32**> |  | [optional]
**receiver_display_name** | **String** |  | 
**receiver_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**recurrable** | **bool** |  | 
**refund_ledger_transaction_id** | Option<**i32**> |  | [optional]
**refund_reason** | Option<**String**> |  | [optional]
**refund_reason_type** | Option<**String**> |  | [optional]
**refund_status** | Option<**String**> |  | [optional]
**refund_tokens** | Option<**i32**> |  | [optional]
**refund_type** | Option<**String**> |  | [optional]
**refundable** | **bool** |  | 
**refunded** | Option<**bool**> |  | [optional]
**refunded_by** | Option<**String**> | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | [optional]
**refunded_on** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**refunded_stacks** | Option<**Vec<String>**> |  | [optional]
**seller_display_name** | **String** |  | 
**seller_id** | **String** | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | 
**stack_duration** | Option<**i32**> |  | [optional]
**stack_duration_type** | Option<**String**> |  | [optional]
**stack_price** | Option<**i32**> |  | [optional]
**stack_quantity** | Option<**i32**> |  | [optional]
**stack_quantity_consumed** | Option<**i32**> |  | [optional]
**stack_quantity_consumed_at_purchase** | Option<**i32**> |  | [optional]
**stack_quantity_unconsumed** | Option<**i32**> |  | [optional]
**stack_quantity_unconsumed_at_purchase** | Option<**i32**> |  | [optional]
**stack_quantity_voided** | Option<**i32**> |  | [optional]
**stackable** | **bool** |  | 
**voided** | Option<**bool**> |  | [optional]
**voided_by** | Option<**String**> | A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed. | [optional]
**voided_completely** | Option<**bool**> |  | [optional]
**voided_on** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**voided_stacks** | Option<**Vec<String>**> |  | [optional]
**will_recur** | **bool** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


