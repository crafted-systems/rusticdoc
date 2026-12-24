# JobResultSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ContentType** | **string** |  | 
**Name** | **string** |  | 
**Sha256** | **string** | Hex SHA-256 of the content. | 
**Size** | **int64** |  | 

## Methods

### NewJobResultSchema

`func NewJobResultSchema(contentType string, name string, sha256 string, size int64, ) *JobResultSchema`

NewJobResultSchema instantiates a new JobResultSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewJobResultSchemaWithDefaults

`func NewJobResultSchemaWithDefaults() *JobResultSchema`

NewJobResultSchemaWithDefaults instantiates a new JobResultSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetContentType

`func (o *JobResultSchema) GetContentType() string`

GetContentType returns the ContentType field if non-nil, zero value otherwise.

### GetContentTypeOk

`func (o *JobResultSchema) GetContentTypeOk() (*string, bool)`

GetContentTypeOk returns a tuple with the ContentType field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetContentType

`func (o *JobResultSchema) SetContentType(v string)`

SetContentType sets ContentType field to given value.


### GetName

`func (o *JobResultSchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *JobResultSchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *JobResultSchema) SetName(v string)`

SetName sets Name field to given value.


### GetSha256

`func (o *JobResultSchema) GetSha256() string`

GetSha256 returns the Sha256 field if non-nil, zero value otherwise.

### GetSha256Ok

`func (o *JobResultSchema) GetSha256Ok() (*string, bool)`

GetSha256Ok returns a tuple with the Sha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSha256

`func (o *JobResultSchema) SetSha256(v string)`

SetSha256 sets Sha256 field to given value.


### GetSize

`func (o *JobResultSchema) GetSize() int64`

GetSize returns the Size field if non-nil, zero value otherwise.

### GetSizeOk

`func (o *JobResultSchema) GetSizeOk() (*int64, bool)`

GetSizeOk returns a tuple with the Size field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSize

`func (o *JobResultSchema) SetSize(v int64)`

SetSize sets Size field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


