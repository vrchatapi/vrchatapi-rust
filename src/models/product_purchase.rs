use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProductPurchase {
    #[serde(rename = "buyerDisplayName")]
    pub buyer_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "buyerId")]
    pub buyer_id: String,
    #[serde(rename = "firstParty", skip_serializing_if = "Option::is_none")]
    pub first_party: Option<bool>,
    #[serde(rename = "isBuyer")]
    pub is_buyer: bool,
    #[serde(rename = "isGift")]
    pub is_gift: bool,
    #[serde(rename = "isReceiver")]
    pub is_receiver: bool,
    #[serde(rename = "isSeller")]
    pub is_seller: bool,
    #[serde(
        rename = "ledgerTransactionId",
        skip_serializing_if = "Option::is_none"
    )]
    pub ledger_transaction_id: Option<i32>,
    #[serde(rename = "listingCurrentlyAvailable")]
    pub listing_currently_available: bool,
    #[serde(rename = "listingDescription", skip_serializing_if = "Option::is_none")]
    pub listing_description: Option<String>,
    #[serde(rename = "listingDisplayName")]
    pub listing_display_name: String,
    #[serde(rename = "listingId")]
    pub listing_id: String,
    #[serde(rename = "listingImageId", deserialize_with = "Option::deserialize")]
    pub listing_image_id: Option<String>,
    #[serde(rename = "listingSubtitle", skip_serializing_if = "Option::is_none")]
    pub listing_subtitle: Option<String>,
    #[serde(rename = "listingType")]
    pub listing_type: models::ProductListingType,
    #[serde(rename = "products")]
    pub products: Vec<models::ProductPurchaseProduct>,
    #[serde(rename = "purchaseActive")]
    pub purchase_active: bool,
    #[serde(rename = "purchaseContext")]
    pub purchase_context: models::ProductPurchaseContext,
    #[serde(rename = "purchaseCurrentStatus")]
    pub purchase_current_status: String,
    #[serde(rename = "purchaseDate")]
    pub purchase_date: chrono::DateTime<chrono::FixedOffset>,
    #[serde(rename = "purchaseDuration", skip_serializing_if = "Option::is_none")]
    pub purchase_duration: Option<i32>,
    #[serde(
        rename = "purchaseDurationType",
        skip_serializing_if = "Option::is_none"
    )]
    pub purchase_duration_type: Option<String>,
    #[serde(rename = "purchaseEndDate", deserialize_with = "Option::deserialize")]
    pub purchase_end_date: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "purchaseFee", skip_serializing_if = "Option::is_none")]
    pub purchase_fee: Option<i32>,
    #[serde(rename = "purchaseId")]
    pub purchase_id: String,
    #[serde(rename = "purchaseLatest")]
    pub purchase_latest: bool,
    #[serde(
        rename = "purchaseOriginalEndDate",
        skip_serializing_if = "Option::is_none"
    )]
    pub purchase_original_end_date: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "purchasePrice")]
    pub purchase_price: i32,
    #[serde(rename = "purchaseQuantity")]
    pub purchase_quantity: i32,
    #[serde(rename = "purchaseStartDate", deserialize_with = "Option::deserialize")]
    pub purchase_start_date: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(
        rename = "purchaseToken",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub purchase_token: Option<Option<serde_json::Value>>,
    #[serde(rename = "purchaseType")]
    pub purchase_type: String,
    #[serde(rename = "purchaseUnitPrice")]
    pub purchase_unit_price: i32,
    #[serde(rename = "purchaseValue", skip_serializing_if = "Option::is_none")]
    pub purchase_value: Option<i32>,
    #[serde(rename = "receiverDisplayName")]
    pub receiver_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "receiverId")]
    pub receiver_id: String,
    #[serde(rename = "recurrable")]
    pub recurrable: bool,
    #[serde(
        rename = "refundLedgerTransactionId",
        skip_serializing_if = "Option::is_none"
    )]
    pub refund_ledger_transaction_id: Option<i32>,
    #[serde(rename = "refundReason", skip_serializing_if = "Option::is_none")]
    pub refund_reason: Option<String>,
    #[serde(rename = "refundReasonType", skip_serializing_if = "Option::is_none")]
    pub refund_reason_type: Option<String>,
    #[serde(rename = "refundStatus", skip_serializing_if = "Option::is_none")]
    pub refund_status: Option<String>,
    #[serde(rename = "refundTokens", skip_serializing_if = "Option::is_none")]
    pub refund_tokens: Option<i32>,
    #[serde(rename = "refundType", skip_serializing_if = "Option::is_none")]
    pub refund_type: Option<String>,
    #[serde(rename = "refundable")]
    pub refundable: bool,
    #[serde(rename = "refunded", skip_serializing_if = "Option::is_none")]
    pub refunded: Option<bool>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "refundedBy", skip_serializing_if = "Option::is_none")]
    pub refunded_by: Option<String>,
    #[serde(rename = "refundedOn", skip_serializing_if = "Option::is_none")]
    pub refunded_on: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "refundedStacks", skip_serializing_if = "Option::is_none")]
    pub refunded_stacks: Option<Vec<String>>,
    #[serde(rename = "sellerDisplayName")]
    pub seller_display_name: String,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "sellerId")]
    pub seller_id: String,
    #[serde(rename = "stackDuration", skip_serializing_if = "Option::is_none")]
    pub stack_duration: Option<i32>,
    #[serde(rename = "stackDurationType", skip_serializing_if = "Option::is_none")]
    pub stack_duration_type: Option<String>,
    #[serde(rename = "stackPrice", skip_serializing_if = "Option::is_none")]
    pub stack_price: Option<i32>,
    #[serde(rename = "stackQuantity", skip_serializing_if = "Option::is_none")]
    pub stack_quantity: Option<i32>,
    #[serde(
        rename = "stackQuantityConsumed",
        skip_serializing_if = "Option::is_none"
    )]
    pub stack_quantity_consumed: Option<i32>,
    #[serde(
        rename = "stackQuantityConsumedAtPurchase",
        skip_serializing_if = "Option::is_none"
    )]
    pub stack_quantity_consumed_at_purchase: Option<i32>,
    #[serde(
        rename = "stackQuantityUnconsumed",
        skip_serializing_if = "Option::is_none"
    )]
    pub stack_quantity_unconsumed: Option<i32>,
    #[serde(
        rename = "stackQuantityUnconsumedAtPurchase",
        skip_serializing_if = "Option::is_none"
    )]
    pub stack_quantity_unconsumed_at_purchase: Option<i32>,
    #[serde(
        rename = "stackQuantityVoided",
        skip_serializing_if = "Option::is_none"
    )]
    pub stack_quantity_voided: Option<i32>,
    #[serde(rename = "stackable")]
    pub stackable: bool,
    #[serde(rename = "voided", skip_serializing_if = "Option::is_none")]
    pub voided: Option<bool>,
    /// A users unique ID, usually in the form of `usr_c1644b5b-3ca4-45b4-97c6-a2a0de70d469`. Legacy players can have old IDs in the form of `8JoV9XEdpo`. The ID can never be changed.
    #[serde(rename = "voidedBy", skip_serializing_if = "Option::is_none")]
    pub voided_by: Option<String>,
    #[serde(rename = "voidedCompletely", skip_serializing_if = "Option::is_none")]
    pub voided_completely: Option<bool>,
    #[serde(rename = "voidedOn", skip_serializing_if = "Option::is_none")]
    pub voided_on: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(rename = "voidedStacks", skip_serializing_if = "Option::is_none")]
    pub voided_stacks: Option<Vec<String>>,
    #[serde(rename = "willRecur")]
    pub will_recur: bool,
}

impl ProductPurchase {
    pub fn new(
        buyer_display_name: String,
        buyer_id: String,
        is_buyer: bool,
        is_gift: bool,
        is_receiver: bool,
        is_seller: bool,
        listing_currently_available: bool,
        listing_display_name: String,
        listing_id: String,
        listing_image_id: Option<String>,
        listing_type: models::ProductListingType,
        products: Vec<models::ProductPurchaseProduct>,
        purchase_active: bool,
        purchase_context: models::ProductPurchaseContext,
        purchase_current_status: String,
        purchase_date: chrono::DateTime<chrono::FixedOffset>,
        purchase_end_date: Option<chrono::DateTime<chrono::FixedOffset>>,
        purchase_id: String,
        purchase_latest: bool,
        purchase_price: i32,
        purchase_quantity: i32,
        purchase_start_date: Option<chrono::DateTime<chrono::FixedOffset>>,
        purchase_type: String,
        purchase_unit_price: i32,
        receiver_display_name: String,
        receiver_id: String,
        recurrable: bool,
        refundable: bool,
        seller_display_name: String,
        seller_id: String,
        stackable: bool,
        will_recur: bool,
    ) -> ProductPurchase {
        ProductPurchase {
            buyer_display_name,
            buyer_id,
            first_party: None,
            is_buyer,
            is_gift,
            is_receiver,
            is_seller,
            ledger_transaction_id: None,
            listing_currently_available,
            listing_description: None,
            listing_display_name,
            listing_id,
            listing_image_id,
            listing_subtitle: None,
            listing_type,
            products,
            purchase_active,
            purchase_context,
            purchase_current_status,
            purchase_date,
            purchase_duration: None,
            purchase_duration_type: None,
            purchase_end_date,
            purchase_fee: None,
            purchase_id,
            purchase_latest,
            purchase_original_end_date: None,
            purchase_price,
            purchase_quantity,
            purchase_start_date,
            purchase_token: None,
            purchase_type,
            purchase_unit_price,
            purchase_value: None,
            receiver_display_name,
            receiver_id,
            recurrable,
            refund_ledger_transaction_id: None,
            refund_reason: None,
            refund_reason_type: None,
            refund_status: None,
            refund_tokens: None,
            refund_type: None,
            refundable,
            refunded: None,
            refunded_by: None,
            refunded_on: None,
            refunded_stacks: None,
            seller_display_name,
            seller_id,
            stack_duration: None,
            stack_duration_type: None,
            stack_price: None,
            stack_quantity: None,
            stack_quantity_consumed: None,
            stack_quantity_consumed_at_purchase: None,
            stack_quantity_unconsumed: None,
            stack_quantity_unconsumed_at_purchase: None,
            stack_quantity_voided: None,
            stackable,
            voided: None,
            voided_by: None,
            voided_completely: None,
            voided_on: None,
            voided_stacks: None,
            will_recur,
        }
    }
}
