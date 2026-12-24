# Variable

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Path** | **string** | Dotted, with &#x60;[]&#x60; for each item of an array: &#x60;items[].price&#x60;. &#x60;items[]&#x60; itself says what each item is. | 
**Type** | [**VariableKind**](VariableKind.md) |  | 

## Methods

### NewVariable

`func NewVariable(path string, type_ VariableKind, ) *Variable`

NewVariable instantiates a new Variable object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewVariableWithDefaults

`func NewVariableWithDefaults() *Variable`

NewVariableWithDefaults instantiates a new Variable object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetPath

`func (o *Variable) GetPath() string`

GetPath returns the Path field if non-nil, zero value otherwise.

### GetPathOk

`func (o *Variable) GetPathOk() (*string, bool)`

GetPathOk returns a tuple with the Path field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPath

`func (o *Variable) SetPath(v string)`

SetPath sets Path field to given value.


### GetType

`func (o *Variable) GetType() VariableKind`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *Variable) GetTypeOk() (*VariableKind, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *Variable) SetType(v VariableKind)`

SetType sets Type field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


