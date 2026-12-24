# Version

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Engines** | **interface{}** | Paths of the engines in use, or null when absent. | 
**Version** | **string** |  | 

## Methods

### NewVersion

`func NewVersion(engines interface{}, version string, ) *Version`

NewVersion instantiates a new Version object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewVersionWithDefaults

`func NewVersionWithDefaults() *Version`

NewVersionWithDefaults instantiates a new Version object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetEngines

`func (o *Version) GetEngines() interface{}`

GetEngines returns the Engines field if non-nil, zero value otherwise.

### GetEnginesOk

`func (o *Version) GetEnginesOk() (*interface{}, bool)`

GetEnginesOk returns a tuple with the Engines field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEngines

`func (o *Version) SetEngines(v interface{})`

SetEngines sets Engines field to given value.


### SetEnginesNil

`func (o *Version) SetEnginesNil(b bool)`

 SetEnginesNil sets the value for Engines to be an explicit nil

### UnsetEngines
`func (o *Version) UnsetEngines()`

UnsetEngines ensures that no value is present for Engines, not even an explicit nil
### GetVersion

`func (o *Version) GetVersion() string`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *Version) GetVersionOk() (*string, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *Version) SetVersion(v string)`

SetVersion sets Version field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


