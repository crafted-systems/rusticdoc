# Health

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Details** | **interface{}** | Per-module status: &#x60;libreoffice&#x60;, and &#x60;store&#x60; when one is configured. | 
**Engines** | [**EngineStatus**](EngineStatus.md) |  | 
**Status** | **string** | &#x60;up&#x60; when the service answers. | 
**UptimeSeconds** | **int64** |  | 

## Methods

### NewHealth

`func NewHealth(details interface{}, engines EngineStatus, status string, uptimeSeconds int64, ) *Health`

NewHealth instantiates a new Health object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewHealthWithDefaults

`func NewHealthWithDefaults() *Health`

NewHealthWithDefaults instantiates a new Health object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetDetails

`func (o *Health) GetDetails() interface{}`

GetDetails returns the Details field if non-nil, zero value otherwise.

### GetDetailsOk

`func (o *Health) GetDetailsOk() (*interface{}, bool)`

GetDetailsOk returns a tuple with the Details field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDetails

`func (o *Health) SetDetails(v interface{})`

SetDetails sets Details field to given value.


### SetDetailsNil

`func (o *Health) SetDetailsNil(b bool)`

 SetDetailsNil sets the value for Details to be an explicit nil

### UnsetDetails
`func (o *Health) UnsetDetails()`

UnsetDetails ensures that no value is present for Details, not even an explicit nil
### GetEngines

`func (o *Health) GetEngines() EngineStatus`

GetEngines returns the Engines field if non-nil, zero value otherwise.

### GetEnginesOk

`func (o *Health) GetEnginesOk() (*EngineStatus, bool)`

GetEnginesOk returns a tuple with the Engines field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEngines

`func (o *Health) SetEngines(v EngineStatus)`

SetEngines sets Engines field to given value.


### GetStatus

`func (o *Health) GetStatus() string`

GetStatus returns the Status field if non-nil, zero value otherwise.

### GetStatusOk

`func (o *Health) GetStatusOk() (*string, bool)`

GetStatusOk returns a tuple with the Status field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatus

`func (o *Health) SetStatus(v string)`

SetStatus sets Status field to given value.


### GetUptimeSeconds

`func (o *Health) GetUptimeSeconds() int64`

GetUptimeSeconds returns the UptimeSeconds field if non-nil, zero value otherwise.

### GetUptimeSecondsOk

`func (o *Health) GetUptimeSecondsOk() (*int64, bool)`

GetUptimeSecondsOk returns a tuple with the UptimeSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUptimeSeconds

`func (o *Health) SetUptimeSeconds(v int64)`

SetUptimeSeconds sets UptimeSeconds field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


