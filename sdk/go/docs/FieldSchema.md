# FieldSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Kind** | **string** | &#x60;text&#x60;, &#x60;checkbox&#x60;, &#x60;radio&#x60;, &#x60;choice&#x60;, &#x60;signature&#x60; or &#x60;button&#x60;. | 
**Name** | **string** | Fully qualified name, such as &#x60;customer.name&#x60;. | 
**Options** | **[]string** |  | 
**Page** | **int32** | 1-based page of the first widget. | 
**Value** | Pointer to **NullableString** |  | [optional] 

## Methods

### NewFieldSchema

`func NewFieldSchema(kind string, name string, options []string, page int32, ) *FieldSchema`

NewFieldSchema instantiates a new FieldSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewFieldSchemaWithDefaults

`func NewFieldSchemaWithDefaults() *FieldSchema`

NewFieldSchemaWithDefaults instantiates a new FieldSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetKind

`func (o *FieldSchema) GetKind() string`

GetKind returns the Kind field if non-nil, zero value otherwise.

### GetKindOk

`func (o *FieldSchema) GetKindOk() (*string, bool)`

GetKindOk returns a tuple with the Kind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKind

`func (o *FieldSchema) SetKind(v string)`

SetKind sets Kind field to given value.


### GetName

`func (o *FieldSchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *FieldSchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *FieldSchema) SetName(v string)`

SetName sets Name field to given value.


### GetOptions

`func (o *FieldSchema) GetOptions() []string`

GetOptions returns the Options field if non-nil, zero value otherwise.

### GetOptionsOk

`func (o *FieldSchema) GetOptionsOk() (*[]string, bool)`

GetOptionsOk returns a tuple with the Options field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOptions

`func (o *FieldSchema) SetOptions(v []string)`

SetOptions sets Options field to given value.


### GetPage

`func (o *FieldSchema) GetPage() int32`

GetPage returns the Page field if non-nil, zero value otherwise.

### GetPageOk

`func (o *FieldSchema) GetPageOk() (*int32, bool)`

GetPageOk returns a tuple with the Page field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPage

`func (o *FieldSchema) SetPage(v int32)`

SetPage sets Page field to given value.


### GetValue

`func (o *FieldSchema) GetValue() string`

GetValue returns the Value field if non-nil, zero value otherwise.

### GetValueOk

`func (o *FieldSchema) GetValueOk() (*string, bool)`

GetValueOk returns a tuple with the Value field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetValue

`func (o *FieldSchema) SetValue(v string)`

SetValue sets Value field to given value.

### HasValue

`func (o *FieldSchema) HasValue() bool`

HasValue returns a boolean if a field has been set.

### SetValueNil

`func (o *FieldSchema) SetValueNil(b bool)`

 SetValueNil sets the value for Value to be an explicit nil

### UnsetValue
`func (o *FieldSchema) UnsetValue()`

UnsetValue ensures that no value is present for Value, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


