# AssetSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Mounted** | **bool** | True when it is in the mounted directory, which wins over a stored asset of the same name. | 
**Name** | **string** | What templates and pages call it, its folders included. | 
**Size** | **int64** |  | 
**Type** | **string** | &#x60;image&#x60; or &#x60;stylesheet&#x60;. | 
**UploadedAt** | Pointer to **NullableString** | RFC 3339. Absent for mounted assets. | [optional] 

## Methods

### NewAssetSchema

`func NewAssetSchema(mounted bool, name string, size int64, type_ string, ) *AssetSchema`

NewAssetSchema instantiates a new AssetSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAssetSchemaWithDefaults

`func NewAssetSchemaWithDefaults() *AssetSchema`

NewAssetSchemaWithDefaults instantiates a new AssetSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMounted

`func (o *AssetSchema) GetMounted() bool`

GetMounted returns the Mounted field if non-nil, zero value otherwise.

### GetMountedOk

`func (o *AssetSchema) GetMountedOk() (*bool, bool)`

GetMountedOk returns a tuple with the Mounted field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMounted

`func (o *AssetSchema) SetMounted(v bool)`

SetMounted sets Mounted field to given value.


### GetName

`func (o *AssetSchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AssetSchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AssetSchema) SetName(v string)`

SetName sets Name field to given value.


### GetSize

`func (o *AssetSchema) GetSize() int64`

GetSize returns the Size field if non-nil, zero value otherwise.

### GetSizeOk

`func (o *AssetSchema) GetSizeOk() (*int64, bool)`

GetSizeOk returns a tuple with the Size field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSize

`func (o *AssetSchema) SetSize(v int64)`

SetSize sets Size field to given value.


### GetType

`func (o *AssetSchema) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *AssetSchema) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *AssetSchema) SetType(v string)`

SetType sets Type field to given value.


### GetUploadedAt

`func (o *AssetSchema) GetUploadedAt() string`

GetUploadedAt returns the UploadedAt field if non-nil, zero value otherwise.

### GetUploadedAtOk

`func (o *AssetSchema) GetUploadedAtOk() (*string, bool)`

GetUploadedAtOk returns a tuple with the UploadedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUploadedAt

`func (o *AssetSchema) SetUploadedAt(v string)`

SetUploadedAt sets UploadedAt field to given value.

### HasUploadedAt

`func (o *AssetSchema) HasUploadedAt() bool`

HasUploadedAt returns a boolean if a field has been set.

### SetUploadedAtNil

`func (o *AssetSchema) SetUploadedAtNil(b bool)`

 SetUploadedAtNil sets the value for UploadedAt to be an explicit nil

### UnsetUploadedAt
`func (o *AssetSchema) UnsetUploadedAt()`

UnsetUploadedAt ensures that no value is present for UploadedAt, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


