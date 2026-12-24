# Validation

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Diagnostics** | **[]map[string]interface{}** | Every problem found: &#x60;severity&#x60;, &#x60;message&#x60;, and a &#x60;location&#x60; with &#x60;part&#x60;, &#x60;place&#x60; and &#x60;snippet&#x60; where known. | 
**Engine** | **string** | The engine that would handle it: &#x60;office&#x60;, &#x60;text&#x60; or &#x60;none&#x60;. | 
**Error** | Pointer to **NullableString** | The first error, when &#x60;ok&#x60; is false. | [optional] 
**FontSubstitutes** | [**[]FontSubstituteSchema**](FontSubstituteSchema.md) | Every font the template names that the service has not loaded, and what draws it instead: a stand-in from the image&#39;s or the operator&#39;s rules, or LibreOffice&#39;s own fallback. A font in the request&#39;s &#x60;fontLibrary&#x60; counts as loaded, so it is in neither list. | 
**Format** | **string** |  | 
**MissingFonts** | **[]string** | Fonts the template names that the service has neither loaded nor mapped to a substitute with the same metrics. Text set in them renders in a fallback font, which moves line and page breaks. Each also appears in &#x60;diagnostics&#x60; as a warning. | 
**Ok** | **bool** | True when the template renders with the sample data. | 
**TemplateHash** | **string** | SHA-256 of the template, the cache key. | 

## Methods

### NewValidation

`func NewValidation(diagnostics []map[string]interface{}, engine string, fontSubstitutes []FontSubstituteSchema, format string, missingFonts []string, ok bool, templateHash string, ) *Validation`

NewValidation instantiates a new Validation object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewValidationWithDefaults

`func NewValidationWithDefaults() *Validation`

NewValidationWithDefaults instantiates a new Validation object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetDiagnostics

`func (o *Validation) GetDiagnostics() []map[string]interface{}`

GetDiagnostics returns the Diagnostics field if non-nil, zero value otherwise.

### GetDiagnosticsOk

`func (o *Validation) GetDiagnosticsOk() (*[]map[string]interface{}, bool)`

GetDiagnosticsOk returns a tuple with the Diagnostics field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDiagnostics

`func (o *Validation) SetDiagnostics(v []map[string]interface{})`

SetDiagnostics sets Diagnostics field to given value.


### GetEngine

`func (o *Validation) GetEngine() string`

GetEngine returns the Engine field if non-nil, zero value otherwise.

### GetEngineOk

`func (o *Validation) GetEngineOk() (*string, bool)`

GetEngineOk returns a tuple with the Engine field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEngine

`func (o *Validation) SetEngine(v string)`

SetEngine sets Engine field to given value.


### GetError

`func (o *Validation) GetError() string`

GetError returns the Error field if non-nil, zero value otherwise.

### GetErrorOk

`func (o *Validation) GetErrorOk() (*string, bool)`

GetErrorOk returns a tuple with the Error field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetError

`func (o *Validation) SetError(v string)`

SetError sets Error field to given value.

### HasError

`func (o *Validation) HasError() bool`

HasError returns a boolean if a field has been set.

### SetErrorNil

`func (o *Validation) SetErrorNil(b bool)`

 SetErrorNil sets the value for Error to be an explicit nil

### UnsetError
`func (o *Validation) UnsetError()`

UnsetError ensures that no value is present for Error, not even an explicit nil
### GetFontSubstitutes

`func (o *Validation) GetFontSubstitutes() []FontSubstituteSchema`

GetFontSubstitutes returns the FontSubstitutes field if non-nil, zero value otherwise.

### GetFontSubstitutesOk

`func (o *Validation) GetFontSubstitutesOk() (*[]FontSubstituteSchema, bool)`

GetFontSubstitutesOk returns a tuple with the FontSubstitutes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFontSubstitutes

`func (o *Validation) SetFontSubstitutes(v []FontSubstituteSchema)`

SetFontSubstitutes sets FontSubstitutes field to given value.


### GetFormat

`func (o *Validation) GetFormat() string`

GetFormat returns the Format field if non-nil, zero value otherwise.

### GetFormatOk

`func (o *Validation) GetFormatOk() (*string, bool)`

GetFormatOk returns a tuple with the Format field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFormat

`func (o *Validation) SetFormat(v string)`

SetFormat sets Format field to given value.


### GetMissingFonts

`func (o *Validation) GetMissingFonts() []string`

GetMissingFonts returns the MissingFonts field if non-nil, zero value otherwise.

### GetMissingFontsOk

`func (o *Validation) GetMissingFontsOk() (*[]string, bool)`

GetMissingFontsOk returns a tuple with the MissingFonts field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMissingFonts

`func (o *Validation) SetMissingFonts(v []string)`

SetMissingFonts sets MissingFonts field to given value.


### GetOk

`func (o *Validation) GetOk() bool`

GetOk returns the Ok field if non-nil, zero value otherwise.

### GetOkOk

`func (o *Validation) GetOkOk() (*bool, bool)`

GetOkOk returns a tuple with the Ok field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOk

`func (o *Validation) SetOk(v bool)`

SetOk sets Ok field to given value.


### GetTemplateHash

`func (o *Validation) GetTemplateHash() string`

GetTemplateHash returns the TemplateHash field if non-nil, zero value otherwise.

### GetTemplateHashOk

`func (o *Validation) GetTemplateHashOk() (*string, bool)`

GetTemplateHashOk returns a tuple with the TemplateHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateHash

`func (o *Validation) SetTemplateHash(v string)`

SetTemplateHash sets TemplateHash field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


