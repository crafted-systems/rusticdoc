# FontSubstituteSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**DrawnWith** | Pointer to **NullableString** | The family that draws it. Absent when that isn&#39;t known. | [optional] 
**Family** | **string** | The family the template names. | 
**MetricCompatible** | **bool** | True when the stand-in keeps the font&#39;s widths, and so its line breaks. | 
**Source** | **string** | &#x60;image&#x60; or &#x60;operator&#x60; for a stand-in in those rules, &#x60;fallback&#x60; when no rule names one. | 

## Methods

### NewFontSubstituteSchema

`func NewFontSubstituteSchema(family string, metricCompatible bool, source string, ) *FontSubstituteSchema`

NewFontSubstituteSchema instantiates a new FontSubstituteSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewFontSubstituteSchemaWithDefaults

`func NewFontSubstituteSchemaWithDefaults() *FontSubstituteSchema`

NewFontSubstituteSchemaWithDefaults instantiates a new FontSubstituteSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetDrawnWith

`func (o *FontSubstituteSchema) GetDrawnWith() string`

GetDrawnWith returns the DrawnWith field if non-nil, zero value otherwise.

### GetDrawnWithOk

`func (o *FontSubstituteSchema) GetDrawnWithOk() (*string, bool)`

GetDrawnWithOk returns a tuple with the DrawnWith field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDrawnWith

`func (o *FontSubstituteSchema) SetDrawnWith(v string)`

SetDrawnWith sets DrawnWith field to given value.

### HasDrawnWith

`func (o *FontSubstituteSchema) HasDrawnWith() bool`

HasDrawnWith returns a boolean if a field has been set.

### SetDrawnWithNil

`func (o *FontSubstituteSchema) SetDrawnWithNil(b bool)`

 SetDrawnWithNil sets the value for DrawnWith to be an explicit nil

### UnsetDrawnWith
`func (o *FontSubstituteSchema) UnsetDrawnWith()`

UnsetDrawnWith ensures that no value is present for DrawnWith, not even an explicit nil
### GetFamily

`func (o *FontSubstituteSchema) GetFamily() string`

GetFamily returns the Family field if non-nil, zero value otherwise.

### GetFamilyOk

`func (o *FontSubstituteSchema) GetFamilyOk() (*string, bool)`

GetFamilyOk returns a tuple with the Family field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFamily

`func (o *FontSubstituteSchema) SetFamily(v string)`

SetFamily sets Family field to given value.


### GetMetricCompatible

`func (o *FontSubstituteSchema) GetMetricCompatible() bool`

GetMetricCompatible returns the MetricCompatible field if non-nil, zero value otherwise.

### GetMetricCompatibleOk

`func (o *FontSubstituteSchema) GetMetricCompatibleOk() (*bool, bool)`

GetMetricCompatibleOk returns a tuple with the MetricCompatible field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMetricCompatible

`func (o *FontSubstituteSchema) SetMetricCompatible(v bool)`

SetMetricCompatible sets MetricCompatible field to given value.


### GetSource

`func (o *FontSubstituteSchema) GetSource() string`

GetSource returns the Source field if non-nil, zero value otherwise.

### GetSourceOk

`func (o *FontSubstituteSchema) GetSourceOk() (*string, bool)`

GetSourceOk returns a tuple with the Source field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSource

`func (o *FontSubstituteSchema) SetSource(v string)`

SetSource sets Source field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


