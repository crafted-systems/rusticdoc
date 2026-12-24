# PartialUse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** | The name, as the tag writes it. | 
**Optional** | **bool** | Every tag naming it says &#x60;ignore missing&#x60;, so it may be missing. | 

## Methods

### NewPartialUse

`func NewPartialUse(name string, optional bool, ) *PartialUse`

NewPartialUse instantiates a new PartialUse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewPartialUseWithDefaults

`func NewPartialUseWithDefaults() *PartialUse`

NewPartialUseWithDefaults instantiates a new PartialUse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *PartialUse) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *PartialUse) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *PartialUse) SetName(v string)`

SetName sets Name field to given value.


### GetOptional

`func (o *PartialUse) GetOptional() bool`

GetOptional returns the Optional field if non-nil, zero value otherwise.

### GetOptionalOk

`func (o *PartialUse) GetOptionalOk() (*bool, bool)`

GetOptionalOk returns a tuple with the Optional field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOptional

`func (o *PartialUse) SetOptional(v bool)`

SetOptional sets Optional field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


