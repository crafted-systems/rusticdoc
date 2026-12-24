# AliasVersionSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**SetAt** | **string** | RFC 3339. | 
**TemplateId** | **string** |  | 
**Version** | **int32** |  | 

## Methods

### NewAliasVersionSchema

`func NewAliasVersionSchema(setAt string, templateId string, version int32, ) *AliasVersionSchema`

NewAliasVersionSchema instantiates a new AliasVersionSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAliasVersionSchemaWithDefaults

`func NewAliasVersionSchemaWithDefaults() *AliasVersionSchema`

NewAliasVersionSchemaWithDefaults instantiates a new AliasVersionSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetSetAt

`func (o *AliasVersionSchema) GetSetAt() string`

GetSetAt returns the SetAt field if non-nil, zero value otherwise.

### GetSetAtOk

`func (o *AliasVersionSchema) GetSetAtOk() (*string, bool)`

GetSetAtOk returns a tuple with the SetAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSetAt

`func (o *AliasVersionSchema) SetSetAt(v string)`

SetSetAt sets SetAt field to given value.


### GetTemplateId

`func (o *AliasVersionSchema) GetTemplateId() string`

GetTemplateId returns the TemplateId field if non-nil, zero value otherwise.

### GetTemplateIdOk

`func (o *AliasVersionSchema) GetTemplateIdOk() (*string, bool)`

GetTemplateIdOk returns a tuple with the TemplateId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateId

`func (o *AliasVersionSchema) SetTemplateId(v string)`

SetTemplateId sets TemplateId field to given value.


### GetVersion

`func (o *AliasVersionSchema) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AliasVersionSchema) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AliasVersionSchema) SetVersion(v int32)`

SetVersion sets Version field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


