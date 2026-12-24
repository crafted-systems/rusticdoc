# AliasSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** |  | 
**SetAt** | **string** | RFC 3339: when it was pointed at this template. | 
**TemplateId** | **string** |  | 
**Version** | **int32** | 1 for the first template it named, counted since it was last deleted. Render an earlier one as &#x60;name@version&#x60;. | 

## Methods

### NewAliasSchema

`func NewAliasSchema(name string, setAt string, templateId string, version int32, ) *AliasSchema`

NewAliasSchema instantiates a new AliasSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAliasSchemaWithDefaults

`func NewAliasSchemaWithDefaults() *AliasSchema`

NewAliasSchemaWithDefaults instantiates a new AliasSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *AliasSchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AliasSchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AliasSchema) SetName(v string)`

SetName sets Name field to given value.


### GetSetAt

`func (o *AliasSchema) GetSetAt() string`

GetSetAt returns the SetAt field if non-nil, zero value otherwise.

### GetSetAtOk

`func (o *AliasSchema) GetSetAtOk() (*string, bool)`

GetSetAtOk returns a tuple with the SetAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSetAt

`func (o *AliasSchema) SetSetAt(v string)`

SetSetAt sets SetAt field to given value.


### GetTemplateId

`func (o *AliasSchema) GetTemplateId() string`

GetTemplateId returns the TemplateId field if non-nil, zero value otherwise.

### GetTemplateIdOk

`func (o *AliasSchema) GetTemplateIdOk() (*string, bool)`

GetTemplateIdOk returns a tuple with the TemplateId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateId

`func (o *AliasSchema) SetTemplateId(v string)`

SetTemplateId sets TemplateId field to given value.


### GetVersion

`func (o *AliasSchema) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AliasSchema) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AliasSchema) SetVersion(v int32)`

SetVersion sets Version field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


