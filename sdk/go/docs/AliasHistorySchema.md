# AliasHistorySchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** |  | 
**SetAt** | **string** |  | 
**TemplateId** | **string** |  | 
**Version** | **int32** |  | 
**Versions** | [**[]AliasVersionSchema**](AliasVersionSchema.md) |  | 

## Methods

### NewAliasHistorySchema

`func NewAliasHistorySchema(name string, setAt string, templateId string, version int32, versions []AliasVersionSchema, ) *AliasHistorySchema`

NewAliasHistorySchema instantiates a new AliasHistorySchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAliasHistorySchemaWithDefaults

`func NewAliasHistorySchemaWithDefaults() *AliasHistorySchema`

NewAliasHistorySchemaWithDefaults instantiates a new AliasHistorySchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *AliasHistorySchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AliasHistorySchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AliasHistorySchema) SetName(v string)`

SetName sets Name field to given value.


### GetSetAt

`func (o *AliasHistorySchema) GetSetAt() string`

GetSetAt returns the SetAt field if non-nil, zero value otherwise.

### GetSetAtOk

`func (o *AliasHistorySchema) GetSetAtOk() (*string, bool)`

GetSetAtOk returns a tuple with the SetAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSetAt

`func (o *AliasHistorySchema) SetSetAt(v string)`

SetSetAt sets SetAt field to given value.


### GetTemplateId

`func (o *AliasHistorySchema) GetTemplateId() string`

GetTemplateId returns the TemplateId field if non-nil, zero value otherwise.

### GetTemplateIdOk

`func (o *AliasHistorySchema) GetTemplateIdOk() (*string, bool)`

GetTemplateIdOk returns a tuple with the TemplateId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateId

`func (o *AliasHistorySchema) SetTemplateId(v string)`

SetTemplateId sets TemplateId field to given value.


### GetVersion

`func (o *AliasHistorySchema) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AliasHistorySchema) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AliasHistorySchema) SetVersion(v int32)`

SetVersion sets Version field to given value.


### GetVersions

`func (o *AliasHistorySchema) GetVersions() []AliasVersionSchema`

GetVersions returns the Versions field if non-nil, zero value otherwise.

### GetVersionsOk

`func (o *AliasHistorySchema) GetVersionsOk() (*[]AliasVersionSchema, bool)`

GetVersionsOk returns a tuple with the Versions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersions

`func (o *AliasHistorySchema) SetVersions(v []AliasVersionSchema)`

SetVersions sets Versions field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


