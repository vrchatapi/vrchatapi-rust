# UpdateCalendarEventRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_type** | Option<[**models::CalendarEventAccess**](CalendarEventAccess.md)> |  | [optional]
**category** | Option<**String**> |  | [optional]
**close_instance_after_end_minutes** | Option<**i32**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**ends_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> | Time the vent starts at | [optional]
**featured** | Option<**bool**> |  | [optional]
**guest_early_join_minutes** | Option<**i32**> |  | [optional]
**host_early_join_minutes** | Option<**i32**> |  | [optional]
**image_id** | Option<**String**> |  | [optional]
**is_draft** | Option<**bool**> |  | [optional]
**languages** | Option<**Vec<String>**> |  | [optional]
**parent_id** | Option<**String**> |  | [optional]
**platforms** | Option<**Vec<String>**> |  | [optional]
**recurrence** | Option<[**models::CalendarEventRecurrence**](CalendarEventRecurrence.md)> |  | [optional]
**role_ids** | Option<**Vec<String>**> |  | [optional]
**send_creation_notification** | Option<**bool**> | Send notification to group members. | [optional][default to false]
**starts_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> | Time the vent starts at | [optional]
**tags** | Option<**Vec<String>**> |  | [optional]
**title** | Option<**String**> | Event title | [optional]
**uses_instance_overflow** | Option<**bool**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


