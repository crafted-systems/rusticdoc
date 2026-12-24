# TemplateSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**CreatedAt** | **string** | RFC 3339. | 
**Format** | **string** |  | 
**Id** | **string** | Pass as &#x60;templateId&#x60; to &#x60;/v1/render&#x60;, &#x60;/v1/render/batch&#x60; or &#x60;/v1/templates/validate&#x60;, or point an alias at it with &#x60;PUT /v1/aliases/{name}&#x60;. | 
**Name** | **string** |  | 
**Sha256** | **string** | Hex SHA-256 of the content. | 
**Size** | **int64** |  | 

## Methods

### NewTemplateSchema

`func NewTemplateSchema(createdAt string, format string, id string, name string, sha256 string, size int64, ) *TemplateSchema`

NewTemplateSchema instantiates a new TemplateSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewTemplateSchemaWithDefaults

`func NewTemplateSchemaWithDefaults() *TemplateSchema`

NewTemplateSchemaWithDefaults instantiates a new TemplateSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetCreatedAt

`func (o *TemplateSchema) GetCreatedAt() string`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *TemplateSchema) GetCreatedAtOk() (*string, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *TemplateSchema) SetCreatedAt(v string)`

SetCreatedAt sets CreatedAt field to given value.


### GetFormat

`func (o *TemplateSchema) GetFormat() string`

GetFormat returns the Format field if non-nil, zero value otherwise.

### GetFormatOk

`func (o *TemplateSchema) GetFormatOk() (*string, bool)`

GetFormatOk returns a tuple with the Format field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFormat

`func (o *TemplateSchema) SetFormat(v string)`

SetFormat sets Format field to given value.


### GetId

`func (o *TemplateSchema) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *TemplateSchema) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *TemplateSchema) SetId(v string)`

SetId sets Id field to given value.


### GetName

`func (o *TemplateSchema) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *TemplateSchema) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *TemplateSchema) SetName(v string)`

SetName sets Name field to given value.


### GetSha256

`func (o *TemplateSchema) GetSha256() string`

GetSha256 returns the Sha256 field if non-nil, zero value otherwise.

### GetSha256Ok

`func (o *TemplateSchema) GetSha256Ok() (*string, bool)`

GetSha256Ok returns a tuple with the Sha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSha256

`func (o *TemplateSchema) SetSha256(v string)`

SetSha256 sets Sha256 field to given value.


### GetSize

`func (o *TemplateSchema) GetSize() int64`

GetSize returns the Size field if non-nil, zero value otherwise.

### GetSizeOk

`func (o *TemplateSchema) GetSizeOk() (*int64, bool)`

GetSizeOk returns a tuple with the Size field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSize

`func (o *TemplateSchema) SetSize(v int64)`

SetSize sets Size field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


