# AssetsStored

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Assets** | [**[]AssetSchema**](AssetSchema.md) |  | 
**Skipped** | [**[]SkippedSchema**](SkippedSchema.md) | Files in the ZIP that were left out, and why. | 
**SyncIntervalSeconds** | **int64** | In use on this replica now, and on the others within this many seconds. | 

## Methods

### NewAssetsStored

`func NewAssetsStored(assets []AssetSchema, skipped []SkippedSchema, syncIntervalSeconds int64, ) *AssetsStored`

NewAssetsStored instantiates a new AssetsStored object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAssetsStoredWithDefaults

`func NewAssetsStoredWithDefaults() *AssetsStored`

NewAssetsStoredWithDefaults instantiates a new AssetsStored object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAssets

`func (o *AssetsStored) GetAssets() []AssetSchema`

GetAssets returns the Assets field if non-nil, zero value otherwise.

### GetAssetsOk

`func (o *AssetsStored) GetAssetsOk() (*[]AssetSchema, bool)`

GetAssetsOk returns a tuple with the Assets field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAssets

`func (o *AssetsStored) SetAssets(v []AssetSchema)`

SetAssets sets Assets field to given value.


### GetSkipped

`func (o *AssetsStored) GetSkipped() []SkippedSchema`

GetSkipped returns the Skipped field if non-nil, zero value otherwise.

### GetSkippedOk

`func (o *AssetsStored) GetSkippedOk() (*[]SkippedSchema, bool)`

GetSkippedOk returns a tuple with the Skipped field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSkipped

`func (o *AssetsStored) SetSkipped(v []SkippedSchema)`

SetSkipped sets Skipped field to given value.


### GetSyncIntervalSeconds

`func (o *AssetsStored) GetSyncIntervalSeconds() int64`

GetSyncIntervalSeconds returns the SyncIntervalSeconds field if non-nil, zero value otherwise.

### GetSyncIntervalSecondsOk

`func (o *AssetsStored) GetSyncIntervalSecondsOk() (*int64, bool)`

GetSyncIntervalSecondsOk returns a tuple with the SyncIntervalSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSyncIntervalSeconds

`func (o *AssetsStored) SetSyncIntervalSeconds(v int64)`

SetSyncIntervalSeconds sets SyncIntervalSeconds field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


