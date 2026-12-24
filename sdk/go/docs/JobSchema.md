# JobSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**CreatedAt** | **string** | RFC 3339, to the millisecond. | 
**Error** | Pointer to **map[string]interface{}** | Present once it failed: what the request would have answered, as &#x60;error&#x60;, &#x60;message&#x60; and &#x60;status&#x60;. | [optional] 
**ExpiresAt** | Pointer to **NullableString** | When the job and its result are removed. | [optional] 
**FinishedAt** | Pointer to **NullableString** |  | [optional] 
**Id** | **string** |  | 
**RequestId** | **string** | The &#x60;X-Request-Id&#x60; of the request that started it. | 
**Result** | Pointer to [**NullableJobResultSchema**](JobResultSchema.md) | Present once it is done; download it from &#x60;/v1/jobs/{id}/result&#x60;. | [optional] 
**RunsUntil** | **string** | A job that has not ended by then is reported as failed with &#x60;job_lost&#x60;: the container running it stopped. | 
**StartedAt** | Pointer to **NullableString** |  | [optional] 
**Status** | **string** | &#x60;queued&#x60;, &#x60;running&#x60;, &#x60;done&#x60; or &#x60;failed&#x60;. | 

## Methods

### NewJobSchema

`func NewJobSchema(createdAt string, id string, requestId string, runsUntil string, status string, ) *JobSchema`

NewJobSchema instantiates a new JobSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewJobSchemaWithDefaults

`func NewJobSchemaWithDefaults() *JobSchema`

NewJobSchemaWithDefaults instantiates a new JobSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetCreatedAt

`func (o *JobSchema) GetCreatedAt() string`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *JobSchema) GetCreatedAtOk() (*string, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *JobSchema) SetCreatedAt(v string)`

SetCreatedAt sets CreatedAt field to given value.


### GetError

`func (o *JobSchema) GetError() map[string]interface{}`

GetError returns the Error field if non-nil, zero value otherwise.

### GetErrorOk

`func (o *JobSchema) GetErrorOk() (*map[string]interface{}, bool)`

GetErrorOk returns a tuple with the Error field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetError

`func (o *JobSchema) SetError(v map[string]interface{})`

SetError sets Error field to given value.

### HasError

`func (o *JobSchema) HasError() bool`

HasError returns a boolean if a field has been set.

### SetErrorNil

`func (o *JobSchema) SetErrorNil(b bool)`

 SetErrorNil sets the value for Error to be an explicit nil

### UnsetError
`func (o *JobSchema) UnsetError()`

UnsetError ensures that no value is present for Error, not even an explicit nil
### GetExpiresAt

`func (o *JobSchema) GetExpiresAt() string`

GetExpiresAt returns the ExpiresAt field if non-nil, zero value otherwise.

### GetExpiresAtOk

`func (o *JobSchema) GetExpiresAtOk() (*string, bool)`

GetExpiresAtOk returns a tuple with the ExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresAt

`func (o *JobSchema) SetExpiresAt(v string)`

SetExpiresAt sets ExpiresAt field to given value.

### HasExpiresAt

`func (o *JobSchema) HasExpiresAt() bool`

HasExpiresAt returns a boolean if a field has been set.

### SetExpiresAtNil

`func (o *JobSchema) SetExpiresAtNil(b bool)`

 SetExpiresAtNil sets the value for ExpiresAt to be an explicit nil

### UnsetExpiresAt
`func (o *JobSchema) UnsetExpiresAt()`

UnsetExpiresAt ensures that no value is present for ExpiresAt, not even an explicit nil
### GetFinishedAt

`func (o *JobSchema) GetFinishedAt() string`

GetFinishedAt returns the FinishedAt field if non-nil, zero value otherwise.

### GetFinishedAtOk

`func (o *JobSchema) GetFinishedAtOk() (*string, bool)`

GetFinishedAtOk returns a tuple with the FinishedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFinishedAt

`func (o *JobSchema) SetFinishedAt(v string)`

SetFinishedAt sets FinishedAt field to given value.

### HasFinishedAt

`func (o *JobSchema) HasFinishedAt() bool`

HasFinishedAt returns a boolean if a field has been set.

### SetFinishedAtNil

`func (o *JobSchema) SetFinishedAtNil(b bool)`

 SetFinishedAtNil sets the value for FinishedAt to be an explicit nil

### UnsetFinishedAt
`func (o *JobSchema) UnsetFinishedAt()`

UnsetFinishedAt ensures that no value is present for FinishedAt, not even an explicit nil
### GetId

`func (o *JobSchema) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *JobSchema) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *JobSchema) SetId(v string)`

SetId sets Id field to given value.


### GetRequestId

`func (o *JobSchema) GetRequestId() string`

GetRequestId returns the RequestId field if non-nil, zero value otherwise.

### GetRequestIdOk

`func (o *JobSchema) GetRequestIdOk() (*string, bool)`

GetRequestIdOk returns a tuple with the RequestId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequestId

`func (o *JobSchema) SetRequestId(v string)`

SetRequestId sets RequestId field to given value.


### GetResult

`func (o *JobSchema) GetResult() JobResultSchema`

GetResult returns the Result field if non-nil, zero value otherwise.

### GetResultOk

`func (o *JobSchema) GetResultOk() (*JobResultSchema, bool)`

GetResultOk returns a tuple with the Result field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResult

`func (o *JobSchema) SetResult(v JobResultSchema)`

SetResult sets Result field to given value.

### HasResult

`func (o *JobSchema) HasResult() bool`

HasResult returns a boolean if a field has been set.

### SetResultNil

`func (o *JobSchema) SetResultNil(b bool)`

 SetResultNil sets the value for Result to be an explicit nil

### UnsetResult
`func (o *JobSchema) UnsetResult()`

UnsetResult ensures that no value is present for Result, not even an explicit nil
### GetRunsUntil

`func (o *JobSchema) GetRunsUntil() string`

GetRunsUntil returns the RunsUntil field if non-nil, zero value otherwise.

### GetRunsUntilOk

`func (o *JobSchema) GetRunsUntilOk() (*string, bool)`

GetRunsUntilOk returns a tuple with the RunsUntil field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRunsUntil

`func (o *JobSchema) SetRunsUntil(v string)`

SetRunsUntil sets RunsUntil field to given value.


### GetStartedAt

`func (o *JobSchema) GetStartedAt() string`

GetStartedAt returns the StartedAt field if non-nil, zero value otherwise.

### GetStartedAtOk

`func (o *JobSchema) GetStartedAtOk() (*string, bool)`

GetStartedAtOk returns a tuple with the StartedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStartedAt

`func (o *JobSchema) SetStartedAt(v string)`

SetStartedAt sets StartedAt field to given value.

### HasStartedAt

`func (o *JobSchema) HasStartedAt() bool`

HasStartedAt returns a boolean if a field has been set.

### SetStartedAtNil

`func (o *JobSchema) SetStartedAtNil(b bool)`

 SetStartedAtNil sets the value for StartedAt to be an explicit nil

### UnsetStartedAt
`func (o *JobSchema) UnsetStartedAt()`

UnsetStartedAt ensures that no value is present for StartedAt, not even an explicit nil
### GetStatus

`func (o *JobSchema) GetStatus() string`

GetStatus returns the Status field if non-nil, zero value otherwise.

### GetStatusOk

`func (o *JobSchema) GetStatusOk() (*string, bool)`

GetStatusOk returns a tuple with the Status field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatus

`func (o *JobSchema) SetStatus(v string)`

SetStatus sets Status field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


