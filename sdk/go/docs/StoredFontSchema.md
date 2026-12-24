# StoredFontSchema

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Faces** | [**[]FaceSchema**](FaceSchema.md) |  | 
**File** | **string** |  | 
**Id** | **string** | The hex SHA-256 of the file, so storing it twice changes nothing. | 
**Size** | **int64** |  | 
**UploadedAt** | **string** | RFC 3339. | 

## Methods

### NewStoredFontSchema

`func NewStoredFontSchema(faces []FaceSchema, file string, id string, size int64, uploadedAt string, ) *StoredFontSchema`

NewStoredFontSchema instantiates a new StoredFontSchema object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewStoredFontSchemaWithDefaults

`func NewStoredFontSchemaWithDefaults() *StoredFontSchema`

NewStoredFontSchemaWithDefaults instantiates a new StoredFontSchema object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetFaces

`func (o *StoredFontSchema) GetFaces() []FaceSchema`

GetFaces returns the Faces field if non-nil, zero value otherwise.

### GetFacesOk

`func (o *StoredFontSchema) GetFacesOk() (*[]FaceSchema, bool)`

GetFacesOk returns a tuple with the Faces field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFaces

`func (o *StoredFontSchema) SetFaces(v []FaceSchema)`

SetFaces sets Faces field to given value.


### GetFile

`func (o *StoredFontSchema) GetFile() string`

GetFile returns the File field if non-nil, zero value otherwise.

### GetFileOk

`func (o *StoredFontSchema) GetFileOk() (*string, bool)`

GetFileOk returns a tuple with the File field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFile

`func (o *StoredFontSchema) SetFile(v string)`

SetFile sets File field to given value.


### GetId

`func (o *StoredFontSchema) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *StoredFontSchema) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *StoredFontSchema) SetId(v string)`

SetId sets Id field to given value.


### GetSize

`func (o *StoredFontSchema) GetSize() int64`

GetSize returns the Size field if non-nil, zero value otherwise.

### GetSizeOk

`func (o *StoredFontSchema) GetSizeOk() (*int64, bool)`

GetSizeOk returns a tuple with the Size field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSize

`func (o *StoredFontSchema) SetSize(v int64)`

SetSize sets Size field to given value.


### GetUploadedAt

`func (o *StoredFontSchema) GetUploadedAt() string`

GetUploadedAt returns the UploadedAt field if non-nil, zero value otherwise.

### GetUploadedAtOk

`func (o *StoredFontSchema) GetUploadedAtOk() (*string, bool)`

GetUploadedAtOk returns a tuple with the UploadedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUploadedAt

`func (o *StoredFontSchema) SetUploadedAt(v string)`

SetUploadedAt sets UploadedAt field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


