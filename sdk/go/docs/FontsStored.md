# FontsStored

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Fonts** | [**[]StoredFontSchema**](StoredFontSchema.md) |  | 
**Skipped** | [**[]SkippedSchema**](SkippedSchema.md) | Files in the ZIP that were left out, and why. | 
**SyncIntervalSeconds** | **int64** | In use on this replica now, and on the others within this many seconds. | 

## Methods

### NewFontsStored

`func NewFontsStored(fonts []StoredFontSchema, skipped []SkippedSchema, syncIntervalSeconds int64, ) *FontsStored`

NewFontsStored instantiates a new FontsStored object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewFontsStoredWithDefaults

`func NewFontsStoredWithDefaults() *FontsStored`

NewFontsStoredWithDefaults instantiates a new FontsStored object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetFonts

`func (o *FontsStored) GetFonts() []StoredFontSchema`

GetFonts returns the Fonts field if non-nil, zero value otherwise.

### GetFontsOk

`func (o *FontsStored) GetFontsOk() (*[]StoredFontSchema, bool)`

GetFontsOk returns a tuple with the Fonts field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFonts

`func (o *FontsStored) SetFonts(v []StoredFontSchema)`

SetFonts sets Fonts field to given value.


### GetSkipped

`func (o *FontsStored) GetSkipped() []SkippedSchema`

GetSkipped returns the Skipped field if non-nil, zero value otherwise.

### GetSkippedOk

`func (o *FontsStored) GetSkippedOk() (*[]SkippedSchema, bool)`

GetSkippedOk returns a tuple with the Skipped field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSkipped

`func (o *FontsStored) SetSkipped(v []SkippedSchema)`

SetSkipped sets Skipped field to given value.


### GetSyncIntervalSeconds

`func (o *FontsStored) GetSyncIntervalSeconds() int64`

GetSyncIntervalSeconds returns the SyncIntervalSeconds field if non-nil, zero value otherwise.

### GetSyncIntervalSecondsOk

`func (o *FontsStored) GetSyncIntervalSecondsOk() (*int64, bool)`

GetSyncIntervalSecondsOk returns a tuple with the SyncIntervalSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSyncIntervalSeconds

`func (o *FontsStored) SetSyncIntervalSeconds(v int64)`

SetSyncIntervalSeconds sets SyncIntervalSeconds field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


