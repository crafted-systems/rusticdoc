# TemplateVariables

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Example** | **map[string]interface{}** | Data of the right shape, with empty strings where values go. | 
**Format** | **string** |  | 
**Partials** | [**[]PartialUse**](PartialUse.md) | The other templates its tags name, which a render looks up as &#x60;partials&#x60; parts or stored templates. Not those they name in turn. | 
**PartialsByVariable** | **bool** | A tag picks its partial from a variable, as in &#x60;{% include page %}&#x60;. | 
**TemplateId** | **string** | The template&#39;s id, also when it was asked for by alias. | 
**Variables** | [**[]Variable**](Variable.md) | Every path the template reads, parents first: &#x60;customer.name&#x60;, &#x60;items&#x60; (an array), &#x60;items[].price&#x60;. For a PDF form, its fields&#39; names and the tags in their values; tags in annotations are not listed. | 

## Methods

### NewTemplateVariables

`func NewTemplateVariables(example map[string]interface{}, format string, partials []PartialUse, partialsByVariable bool, templateId string, variables []Variable, ) *TemplateVariables`

NewTemplateVariables instantiates a new TemplateVariables object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewTemplateVariablesWithDefaults

`func NewTemplateVariablesWithDefaults() *TemplateVariables`

NewTemplateVariablesWithDefaults instantiates a new TemplateVariables object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetExample

`func (o *TemplateVariables) GetExample() map[string]interface{}`

GetExample returns the Example field if non-nil, zero value otherwise.

### GetExampleOk

`func (o *TemplateVariables) GetExampleOk() (*map[string]interface{}, bool)`

GetExampleOk returns a tuple with the Example field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExample

`func (o *TemplateVariables) SetExample(v map[string]interface{})`

SetExample sets Example field to given value.


### GetFormat

`func (o *TemplateVariables) GetFormat() string`

GetFormat returns the Format field if non-nil, zero value otherwise.

### GetFormatOk

`func (o *TemplateVariables) GetFormatOk() (*string, bool)`

GetFormatOk returns a tuple with the Format field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFormat

`func (o *TemplateVariables) SetFormat(v string)`

SetFormat sets Format field to given value.


### GetPartials

`func (o *TemplateVariables) GetPartials() []PartialUse`

GetPartials returns the Partials field if non-nil, zero value otherwise.

### GetPartialsOk

`func (o *TemplateVariables) GetPartialsOk() (*[]PartialUse, bool)`

GetPartialsOk returns a tuple with the Partials field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPartials

`func (o *TemplateVariables) SetPartials(v []PartialUse)`

SetPartials sets Partials field to given value.


### GetPartialsByVariable

`func (o *TemplateVariables) GetPartialsByVariable() bool`

GetPartialsByVariable returns the PartialsByVariable field if non-nil, zero value otherwise.

### GetPartialsByVariableOk

`func (o *TemplateVariables) GetPartialsByVariableOk() (*bool, bool)`

GetPartialsByVariableOk returns a tuple with the PartialsByVariable field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPartialsByVariable

`func (o *TemplateVariables) SetPartialsByVariable(v bool)`

SetPartialsByVariable sets PartialsByVariable field to given value.


### GetTemplateId

`func (o *TemplateVariables) GetTemplateId() string`

GetTemplateId returns the TemplateId field if non-nil, zero value otherwise.

### GetTemplateIdOk

`func (o *TemplateVariables) GetTemplateIdOk() (*string, bool)`

GetTemplateIdOk returns a tuple with the TemplateId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateId

`func (o *TemplateVariables) SetTemplateId(v string)`

SetTemplateId sets TemplateId field to given value.


### GetVariables

`func (o *TemplateVariables) GetVariables() []Variable`

GetVariables returns the Variables field if non-nil, zero value otherwise.

### GetVariablesOk

`func (o *TemplateVariables) GetVariablesOk() (*[]Variable, bool)`

GetVariablesOk returns a tuple with the Variables field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVariables

`func (o *TemplateVariables) SetVariables(v []Variable)`

SetVariables sets Variables field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


