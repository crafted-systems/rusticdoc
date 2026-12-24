# Reloaded

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Changed** | **bool** | False when neither the fonts nor the rules directory changed, so no worker restarted. | 
**Faces** | **int32** |  | 
**Families** | **int32** |  | 
**IgnoredRules** | **[]string** | Files in &#x60;RUSTICDOC_FONT_RULES_DIR&#x60; that fontconfig skips, because only names that start with a digit and end in &#x60;.conf&#x60; are read. | 

## Methods

### NewReloaded

`func NewReloaded(changed bool, faces int32, families int32, ignoredRules []string, ) *Reloaded`

NewReloaded instantiates a new Reloaded object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewReloadedWithDefaults

`func NewReloadedWithDefaults() *Reloaded`

NewReloadedWithDefaults instantiates a new Reloaded object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetChanged

`func (o *Reloaded) GetChanged() bool`

GetChanged returns the Changed field if non-nil, zero value otherwise.

### GetChangedOk

`func (o *Reloaded) GetChangedOk() (*bool, bool)`

GetChangedOk returns a tuple with the Changed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetChanged

`func (o *Reloaded) SetChanged(v bool)`

SetChanged sets Changed field to given value.


### GetFaces

`func (o *Reloaded) GetFaces() int32`

GetFaces returns the Faces field if non-nil, zero value otherwise.

### GetFacesOk

`func (o *Reloaded) GetFacesOk() (*int32, bool)`

GetFacesOk returns a tuple with the Faces field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFaces

`func (o *Reloaded) SetFaces(v int32)`

SetFaces sets Faces field to given value.


### GetFamilies

`func (o *Reloaded) GetFamilies() int32`

GetFamilies returns the Families field if non-nil, zero value otherwise.

### GetFamiliesOk

`func (o *Reloaded) GetFamiliesOk() (*int32, bool)`

GetFamiliesOk returns a tuple with the Families field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFamilies

`func (o *Reloaded) SetFamilies(v int32)`

SetFamilies sets Families field to given value.


### GetIgnoredRules

`func (o *Reloaded) GetIgnoredRules() []string`

GetIgnoredRules returns the IgnoredRules field if non-nil, zero value otherwise.

### GetIgnoredRulesOk

`func (o *Reloaded) GetIgnoredRulesOk() (*[]string, bool)`

GetIgnoredRulesOk returns a tuple with the IgnoredRules field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIgnoredRules

`func (o *Reloaded) SetIgnoredRules(v []string)`

SetIgnoredRules sets IgnoredRules field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


