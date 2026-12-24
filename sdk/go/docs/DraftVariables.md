# DraftVariables

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Example** | **map[string]interface{}** | Data of the right shape, with empty strings where values go. | 
**Format** | **string** |  | 
**Partials** | [**[]PartialUse**](PartialUse.md) | The other templates its tags name, as for a stored template. | 
**PartialsByVariable** | **bool** | A tag picks its partial from a variable, as in &#x60;{% include page %}&#x60;. | 
**Variables** | [**[]Variable**](Variable.md) | Every path the template reads, parents first, as for a stored template. | 

## Methods

### NewDraftVariables

`func NewDraftVariables(example map[string]interface{}, format string, partials []PartialUse, partialsByVariable bool, variables []Variable, ) *DraftVariables`

NewDraftVariables instantiates a new DraftVariables object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewDraftVariablesWithDefaults

`func NewDraftVariablesWithDefaults() *DraftVariables`

NewDraftVariablesWithDefaults instantiates a new DraftVariables object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetExample

`func (o *DraftVariables) GetExample() map[string]interface{}`

GetExample returns the Example field if non-nil, zero value otherwise.

### GetExampleOk

`func (o *DraftVariables) GetExampleOk() (*map[string]interface{}, bool)`

GetExampleOk returns a tuple with the Example field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExample

`func (o *DraftVariables) SetExample(v map[string]interface{})`

SetExample sets Example field to given value.


### GetFormat

`func (o *DraftVariables) GetFormat() string`

GetFormat returns the Format field if non-nil, zero value otherwise.

### GetFormatOk

`func (o *DraftVariables) GetFormatOk() (*string, bool)`

GetFormatOk returns a tuple with the Format field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFormat

`func (o *DraftVariables) SetFormat(v string)`

SetFormat sets Format field to given value.


### GetPartials

`func (o *DraftVariables) GetPartials() []PartialUse`

GetPartials returns the Partials field if non-nil, zero value otherwise.

### GetPartialsOk

`func (o *DraftVariables) GetPartialsOk() (*[]PartialUse, bool)`

GetPartialsOk returns a tuple with the Partials field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPartials

`func (o *DraftVariables) SetPartials(v []PartialUse)`

SetPartials sets Partials field to given value.


### GetPartialsByVariable

`func (o *DraftVariables) GetPartialsByVariable() bool`

GetPartialsByVariable returns the PartialsByVariable field if non-nil, zero value otherwise.

### GetPartialsByVariableOk

`func (o *DraftVariables) GetPartialsByVariableOk() (*bool, bool)`

GetPartialsByVariableOk returns a tuple with the PartialsByVariable field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPartialsByVariable

`func (o *DraftVariables) SetPartialsByVariable(v bool)`

SetPartialsByVariable sets PartialsByVariable field to given value.


### GetVariables

`func (o *DraftVariables) GetVariables() []Variable`

GetVariables returns the Variables field if non-nil, zero value otherwise.

### GetVariablesOk

`func (o *DraftVariables) GetVariablesOk() (*[]Variable, bool)`

GetVariablesOk returns a tuple with the Variables field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVariables

`func (o *DraftVariables) SetVariables(v []Variable)`

SetVariables sets Variables field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


